use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Koordinat geografis presisi tinggi (WGS84 atau proyeksi UTM lokal).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GeoPoint {
    pub lon: f64,
    pub lat: f64,
}

/// Kotak pembatas (Bounding Box) dalam satuan piksel citra.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PixelBBox {
    pub x_min: f32,
    pub y_min: f32,
    pub x_max: f32,
    pub y_max: f32,
}

impl PixelBBox {
    pub fn center(&self) -> (f32, f32) {
        ((self.x_min + self.x_max) * 0.5, (self.y_min + self.y_max) * 0.5)
    }

    pub fn radius(&self) -> f32 {
        let w = (self.x_max - self.x_min).max(0.0);
        let h = (self.y_max - self.y_min).max(0.0);
        (w + h) * 0.25
    }
}

/// Metadata potongan (tile) peta ortomosaik agar tidak perlu memuat seluruh citra ke RAM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TileMetadata {
    pub tile_id: u32,
    pub offset_x: u32,
    pub offset_y: u32,
    pub width: u32,
    pub height: u32,
}

/// Status kesehatan operasional tanaman berdasarkan fusi visual & indeks vegetasi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HealthStatus {
    Healthy,
    EarlyStress,
    PestOrFungus,
    DeadStanding,
}

impl HealthStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            HealthStatus::Healthy => "Healthy",
            HealthStatus::EarlyStress => "Early_Stress",
            HealthStatus::PestOrFungus => "Pest_Or_Fungus",
            HealthStatus::DeadStanding => "Dead_Standing",
        }
    }
}

/// Hasil deteksi dan analisis kesehatan untuk satu individu pohon.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedTree {
    pub tree_id: Uuid,
    pub block_id: String,
    pub location: GeoPoint,
    pub crown_radius_meters: f32,
    pub confidence: f32,
    pub spectral_index: f32,
    pub status: HealthStatus,
    pub detected_at: DateTime<Utc>,
}

/// Titik koordinat kosong di dalam pola tanam yang membutuhkan penyisipan bibit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmptySpot {
    pub spot_id: Uuid,
    pub block_id: String,
    pub location: GeoPoint,
    pub distance_to_nearest_tree_m: f32,
}

/// Ringkasan analisis agronomi tingkat blok kebun.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockSummary {
    pub block_id: String,
    pub area_hectares: f64,
    pub total_live_trees: usize,
    pub actual_sph: f64,
    pub target_sph: f64,
    pub healthy_count: usize,
    pub early_stress_count: usize,
    pub pest_or_fungus_count: usize,
    pub dead_standing_count: usize,
    pub recommended_replanting_count: usize,
}
