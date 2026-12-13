use arborsight_core::{ArborError, ArborResult, BlockSummary, DetectedTree, EmptySpot, HealthStatus};
use csv::Writer;
use std::fs;
use std::path::Path;
use tracing::info;

/// Mengekspor daftar tugas lapangan (pohon bermasalah & titik sisip bibit) ke file CSV.
pub fn export_field_tasks_csv<P: AsRef<Path>>(
    out_path: P,
    trees: &[DetectedTree],
    empty_spots: &[EmptySpot],
) -> ArborResult<()> {
    if let Some(parent) = out_path.as_ref().parent() {
        fs::create_dir_all(parent)?;
    }

    let mut wtr = Writer::from_path(out_path.as_ref())
        .map_err(|e| ArborError::SerializationError(format!("Gagal membuat CSV: {}", e)))?;

    wtr.write_record([
        "task_type",
        "id",
        "block_id",
        "longitude",
        "latitude",
        "status_or_detail",
        "spectral_index",
        "confidence",
        "recommended_action",
    ])
    .map_err(|e| ArborError::SerializationError(format!("Gagal menulis header CSV: {}", e)))?;

    // 1. Catat seluruh pohon terdeteksi beserta rekomendasi tindakan
    for tree in trees {
        let (status_str, action) = match tree.status {
            HealthStatus::Healthy => ("Healthy", "Pemeliharaan Rutin"),
            HealthStatus::EarlyStress => ("EarlyStress", "Cek Kelembaban & Pemupukan"),
            HealthStatus::PestOrFungus => ("PestOrFungus", "Isolasi & Aplikasi Fungisida/Insektisida"),
            HealthStatus::DeadStanding => ("DeadStanding", "Sanitasi/Tumbang & Sisip Bibit"),
        };

        wtr.write_record([
            "TREE_CENSUS",
            &tree.tree_id.to_string(),
            &tree.block_id,
            &format!("{:.7}", tree.location.lon),
            &format!("{:.7}", tree.location.lat),
            status_str,
            &format!("{:.4}", tree.spectral_index),
            &format!("{:.3}", tree.confidence),
            action,
        ])
        .map_err(|e| ArborError::SerializationError(format!("Gagal menulis baris pohon CSV: {}", e)))?;
    }

    // 2. Catat seluruh titik tanam kosong untuk penyisipan bibit
    for spot in empty_spots {
        wtr.write_record([
            "REPLANTING_SPOT",
            &spot.spot_id.to_string(),
            &spot.block_id,
            &format!("{:.7}", spot.location.lon),
            &format!("{:.7}", spot.location.lat),
            &format!("Jarak pohon terdekat: {:.2} m", spot.distance_to_nearest_tree_m),
            "-",
            "-",
            "Buat Lubang Tanam & Sisip Bibit",
        ])
        .map_err(|e| ArborError::SerializationError(format!("Gagal menulis baris sisip CSV: {}", e)))?;
    }

    wtr.flush()?;
    info!("Laporan tugas lapangan CSV berhasil disimpan ke {:?}", out_path.as_ref());
    Ok(())
}

/// Menyimpan ringkasan statistik agronomi blok dalam format JSON terstruktur.
pub fn export_block_summary_json<P: AsRef<Path>>(
    out_path: P,
    summary: &BlockSummary,
) -> ArborResult<()> {
    if let Some(parent) = out_path.as_ref().parent() {
        fs::create_dir_all(parent)?;
    }

    let json_text = serde_json::to_string_pretty(summary).map_err(|e| ArborError::SerializationError(e.to_string()))?;
    fs::write(out_path.as_ref(), json_text)?;
    info!("Ringkasan agronomi blok berhasil disimpan ke {:?}", out_path.as_ref());
    Ok(())
}
