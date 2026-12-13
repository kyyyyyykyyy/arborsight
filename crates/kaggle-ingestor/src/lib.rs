pub mod client;
pub mod packer;
pub mod sanitizer;

pub use client::KaggleClient;
pub use packer::{pack_zip_to_parquet, DatasetManifest};
pub use sanitizer::{compute_file_sha256, sanitize_archive_path, validate_image_bytes};

use arborsight_core::{ArborResult, RuntimeSecrets};
use std::path::{Path, PathBuf};

/// Alur lengkap penarikan dataset Kaggle yang aman:
/// 1. Unduh arsip ZIP secara streaming ke `raw_dir`.
/// 2. Validasi keamanan (Anti Zip-Slip, batas resolusi, SHA-256) & kemas ke Parquet di `processed_dir`.
pub async fn ingest_kaggle_dataset<P: AsRef<Path>>(
    dataset_slug: &str,
    raw_dir: P,
    processed_dir: P,
    target_resolution: u32,
    secrets: RuntimeSecrets,
) -> ArborResult<(PathBuf, DatasetManifest)> {
    let client = KaggleClient::new(secrets)?;
    let (zip_path, zip_sha256) = client.download_dataset(dataset_slug, raw_dir.as_ref()).await?;

    let (parquet_path, manifest) = pack_zip_to_parquet(
        zip_path.as_path(),
        processed_dir.as_ref(),
        dataset_slug,
        &zip_sha256,
        target_resolution,
    )?;

    Ok((parquet_path, manifest))
}
