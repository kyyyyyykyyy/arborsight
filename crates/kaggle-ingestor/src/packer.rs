use crate::sanitizer::{sanitize_archive_path, validate_image_bytes};
use arborsight_core::{ArborError, ArborResult};
use arrow::array::{BinaryBuilder, StringBuilder, UInt32Builder};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use chrono::{DateTime, Utc};
use image::imageops::FilterType;
use image::ImageFormat;
use parquet::arrow::ArrowWriter;
use parquet::basic::Compression;
use parquet::file::properties::WriterProperties;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tracing::{info, warn};
use zip::ZipArchive;

/// Manifest keamanan yang mencatat asal dataset, hash SHA-256, dan statistik kelas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetManifest {
    pub dataset_slug: String,
    pub source_zip_sha256: String,
    pub packed_parquet_sha256: String,
    pub total_valid_images: usize,
    pub skipped_entries: usize,
    pub target_resolution: u32,
    pub classes: Vec<String>,
    pub created_at: DateTime<Utc>,
}

/// Mengemas arsip ZIP Kaggle secara streaming menjadi satu file Apache Parquet hemat ruang & RAM.
pub fn pack_zip_to_parquet<P: AsRef<Path>>(
    zip_path: P,
    output_dir: P,
    dataset_slug: &str,
    source_zip_sha256: &str,
    target_resolution: u32,
) -> ArborResult<(PathBuf, DatasetManifest)> {
    let zip_file = File::open(zip_path.as_ref())?;
    let mut archive = ZipArchive::new(zip_file)
        .map_err(|e| ArborError::KaggleApiError(format!("Arsip ZIP korup atau tidak valid: {}", e)))?;

    fs::create_dir_all(output_dir.as_ref())?;
    let safe_name = dataset_slug.replace('/', "_");
    let parquet_path = output_dir.as_ref().join(format!("{}.parquet", safe_name));
    let manifest_path = output_dir.as_ref().join(format!("{}_manifest.json", safe_name));

    let schema = Arc::new(Schema::new(vec![
        Field::new("filename", DataType::Utf8, false),
        Field::new("label", DataType::Utf8, false),
        Field::new("width", DataType::UInt32, false),
        Field::new("height", DataType::UInt32, false),
        Field::new("image_png", DataType::Binary, false),
    ]));

    let props = WriterProperties::builder()
        .set_compression(Compression::ZSTD(Default::default()))
        .build();

    let out_file = File::create(&parquet_path)?;
    let mut writer = ArrowWriter::try_new(out_file, schema.clone(), Some(props))
        .map_err(|e| ArborError::SerializationError(format!("Gagal membuat Parquet writer: {}", e)))?;

    let mut filename_builder = StringBuilder::new();
    let mut label_builder = StringBuilder::new();
    let mut width_builder = UInt32Builder::new();
    let mut height_builder = UInt32Builder::new();
    let mut binary_builder = BinaryBuilder::new();

    let mut total_valid = 0usize;
    let mut skipped_entries = 0usize;
    let mut batch_count = 0usize;
    let mut classes_set = std::collections::BTreeSet::new();

    // Proses satu per satu entry di dalam ZIP agar RAM tetap di bawah 100 MB
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| ArborError::KaggleApiError(format!("Gagal membaca entry ZIP #{}: {}", i, e)))?;

        if entry.is_dir() {
            continue;
        }

        let entry_name = entry.name().to_string();
        // Validasi anti Zip-Slip
        let sanitized_path = match sanitize_archive_path(output_dir.as_ref(), &entry_name) {
            Ok(p) => p,
            Err(e) => {
                warn!("Melewati entry tidak aman: {}", e);
                skipped_entries += 1;
                continue;
            }
        };

        // Filter hanya file gambar umum
        let ext = sanitized_path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        if !matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "bmp") {
            continue;
        }

        let mut raw_bytes = Vec::with_capacity(entry.size().min(10 * 1024 * 1024) as usize);
        if entry.read_to_end(&mut raw_bytes).is_err() {
            skipped_entries += 1;
            continue;
        }

        // Validasi header & batas dimensi maksimal (anti Decompression Bomb)
        if let Err(e) = validate_image_bytes(&raw_bytes, &entry_name) {
            warn!("Gambar dilewati ({}): {}", entry_name, e);
            skipped_entries += 1;
            continue;
        }

        // Decode & resize ke resolusi target agar siap langsung masuk ke model Burn
        let dyn_img = match image::load_from_memory(&raw_bytes) {
            Ok(img) => img.resize_exact(target_resolution, target_resolution, FilterType::Triangle),
            Err(_) => {
                skipped_entries += 1;
                continue;
            }
        };

        let mut encoded_png = Cursor::new(Vec::new());
        if dyn_img.write_to(&mut encoded_png, ImageFormat::Png).is_err() {
            skipped_entries += 1;
            continue;
        }

        // Ekstrak label dari nama folder induk (misal: "train/Healthy/img01.jpg" -> "Healthy")
        let label = sanitized_path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("unlabeled")
            .to_string();

        classes_set.insert(label.clone());
        filename_builder.append_value(&entry_name);
        label_builder.append_value(&label);
        width_builder.append_value(target_resolution);
        height_builder.append_value(target_resolution);
        binary_builder.append_value(encoded_png.into_inner());

        total_valid += 1;
        batch_count += 1;

        // Flush ke disk setiap 128 gambar agar memori buffer langsung dikosongkan
        if batch_count >= 128 {
            let batch = RecordBatch::try_new(
                schema.clone(),
                vec![
                    Arc::new(filename_builder.finish()),
                    Arc::new(label_builder.finish()),
                    Arc::new(width_builder.finish()),
                    Arc::new(height_builder.finish()),
                    Arc::new(binary_builder.finish()),
                ],
            )
            .map_err(|e| ArborError::SerializationError(format!("RecordBatch error: {}", e)))?;

            writer
                .write(&batch)
                .map_err(|e| ArborError::SerializationError(format!("Parquet write error: {}", e)))?;
            batch_count = 0;
        }
    }

    // Tulis sisa batch terakhir jika masih ada
    if batch_count > 0 {
        let batch = RecordBatch::try_new(
            schema.clone(),
            vec![
                Arc::new(filename_builder.finish()),
                Arc::new(label_builder.finish()),
                Arc::new(width_builder.finish()),
                Arc::new(height_builder.finish()),
                Arc::new(binary_builder.finish()),
            ],
        )
        .map_err(|e| ArborError::SerializationError(format!("RecordBatch error: {}", e)))?;

        writer
            .write(&batch)
            .map_err(|e| ArborError::SerializationError(format!("Parquet write error: {}", e)))?;
    }

    writer
        .close()
        .map_err(|e| ArborError::SerializationError(format!("Gagal menutup Parquet: {}", e)))?;

    // Hitung SHA-256 hasil akhir file Parquet
    let parquet_bytes = fs::read(&parquet_path)?;
    let packed_sha256 = hex::encode(Sha256::digest(&parquet_bytes));

    let manifest = DatasetManifest {
        dataset_slug: dataset_slug.to_string(),
        source_zip_sha256: source_zip_sha256.to_string(),
        packed_parquet_sha256: packed_sha256,
        total_valid_images: total_valid,
        skipped_entries,
        target_resolution,
        classes: classes_set.into_iter().collect(),
        created_at: Utc::now(),
    };

    let manifest_json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| ArborError::SerializationError(e.to_string()))?;
    fs::write(&manifest_path, manifest_json)?;

    info!(
        "Berhasil mengemas {} gambar valid ({} dilewati) ke {:?}",
        total_valid, skipped_entries, parquet_path
    );

    Ok((parquet_path, manifest))
}
