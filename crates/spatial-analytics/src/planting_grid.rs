use arborsight_core::config::EstateConfig;
use arborsight_core::{BlockSummary, DetectedTree, EmptySpot, GeoPoint, HealthStatus};
use geo_tiler::GeoTransform;
use rstar::{PointDistance, RTree, RTreeObject, AABB};
use tracing::info;
use uuid::Uuid;

/// Titik pohon dalam koordinat piksel lokal untuk indeks pencarian R-Tree berkecepatan tinggi.
#[derive(Debug, Clone, Copy)]
struct IndexedTreePoint {
    x: f64,
    y: f64,
}

impl RTreeObject for IndexedTreePoint {
    type Envelope = AABB<[f64; 2]>;

    fn envelope(&self) -> Self::Envelope {
        AABB::from_point([self.x, self.y])
    }
}

impl PointDistance for IndexedTreePoint {
    fn distance_2(&self, point: &[f64; 2]) -> f64 {
        let dx = self.x - point[0];
        let dy = self.y - point[1];
        dx * dx + dy * dy
    }
}

/// Mendeteksi titik kosong (Empty Spots) pada pola tanam Mata Lima (segitiga sama sisi) atau Kotak,
/// sekaligus menghitung ringkasan statistik agronomi per blok kebun.
pub fn analyze_block_planting(
    block_id: &str,
    map_width_px: u32,
    map_height_px: u32,
    transform: &GeoTransform,
    estate_cfg: &EstateConfig,
    detected_trees: &[DetectedTree],
) -> (BlockSummary, Vec<EmptySpot>) {
    // 1. Bangun R-Tree dari pohon hidup (kecuali DeadStanding)
    let mut indexed_points = Vec::with_capacity(detected_trees.len());
    let mut healthy_count = 0usize;
    let mut early_stress_count = 0usize;
    let mut pest_or_fungus_count = 0usize;
    let mut dead_standing_count = 0usize;

    for tree in detected_trees {
        match tree.status {
            HealthStatus::Healthy => healthy_count += 1,
            HealthStatus::EarlyStress => early_stress_count += 1,
            HealthStatus::PestOrFungus => pest_or_fungus_count += 1,
            HealthStatus::DeadStanding => dead_standing_count += 1,
        }

        if tree.status != HealthStatus::DeadStanding {
            if let Ok((px, py)) = transform.geo_to_pixel(tree.location) {
                indexed_points.push(IndexedTreePoint { x: px, y: py });
            }
        }
    }

    let rtree = RTree::bulk_load(indexed_points);

    // 2. Hitung jarak tanam dalam satuan piksel berdasarkan resolusi peta
    let m_per_px = transform.meters_per_pixel.max(1e-4);
    let spacing_px = estate_cfg.planting_spacing_meters / m_per_px;

    let is_triangular = estate_cfg
        .planting_pattern
        .to_lowercase()
        .contains("triangle")
        || estate_cfg.planting_pattern.to_lowercase().contains("mata_lima");

    // Jarak antar baris pada segitiga sama sisi (Mata Lima) = spacing * sqrt(3)/2
    let row_step_px = if is_triangular {
        spacing_px * 0.866_025_4
    } else {
        spacing_px
    };

    // Toleransi: titik dianggap terisi jika ada pohon dalam jarak < 45% jarak tanam
    let occupancy_radius_px = spacing_px * 0.45;
    let occupancy_radius_sq = occupancy_radius_px * occupancy_radius_px;

    let mut empty_spots = Vec::new();
    let margin_px = spacing_px * 0.5;

    let mut row_idx = 0usize;
    let mut y = margin_px;
    while y < (map_height_px as f64 - margin_px) {
        // Pada pola Mata Lima, baris ganjil digeser setengah jarak tanam ke kanan
        let x_offset = if is_triangular && (row_idx % 2 == 1) {
            spacing_px * 0.5
        } else {
            0.0
        };

        let mut x = margin_px + x_offset;
        while x < (map_width_px as f64 - margin_px) {
            if let Some(nearest) = rtree.nearest_neighbor(&[x, y]) {
                let dist_sq = nearest.distance_2(&[x, y]);
                if dist_sq > occupancy_radius_sq {
                    let dist_m = (dist_sq.sqrt() * m_per_px) as f32;
                    let geo_loc = transform.pixel_to_geo(x, y);
                    empty_spots.push(EmptySpot {
                        spot_id: Uuid::new_v4(),
                        block_id: block_id.to_string(),
                        location: geo_loc,
                        distance_to_nearest_tree_m: dist_m,
                    });
                }
            }
            x += spacing_px;
        }

        y += row_step_px;
        row_idx += 1;
    }

    // 3. Hitung luas blok (hektar) dan SPH (Stand Per Hectare) aktual
    let width_m = (map_width_px as f64) * m_per_px;
    let height_m = (map_height_px as f64) * m_per_px;
    let area_hectares = ((width_m * height_m) / 10_000.0).max(0.01);

    let total_live_trees = healthy_count + early_stress_count + pest_or_fungus_count;
    let actual_sph = (total_live_trees as f64) / area_hectares;

    let summary = BlockSummary {
        block_id: block_id.to_string(),
        area_hectares,
        total_live_trees,
        actual_sph,
        target_sph: estate_cfg.target_sph,
        healthy_count,
        early_stress_count,
        pest_or_fungus_count,
        dead_standing_count,
        recommended_replanting_count: empty_spots.len() + dead_standing_count,
    };

    info!(
        "Analisis blok '{}': {} pohon hidup (SPH aktual: {:.1} vs target {:.1}) | {} titik sisip ditemukan",
        block_id,
        total_live_trees,
        actual_sph,
        estate_cfg.target_sph,
        empty_spots.len()
    );

    (summary, empty_spots)
}
