use arborsight_core::{DetectedTree, GeoPoint, HealthStatus};
use linfa::prelude::*;
use linfa_clustering::KMeans;
use ndarray::Array2;
use serde::{Deserialize, Serialize};
use tracing::info;

/// Titik pusat (episentrum) klaster penyebaran hama, penyakit, atau kematian tanaman.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutbreakHotspot {
    pub hotspot_id: usize,
    pub center: GeoPoint,
    pub affected_tree_count: usize,
    pub severity_label: String,
}

/// Mengelompokkan pohon terdampak wabah menjadi titik episentrum menggunakan K-Means (Linfa).
pub fn detect_outbreak_hotspots(
    detected_trees: &[DetectedTree],
    max_clusters: usize,
) -> Vec<OutbreakHotspot> {
    let affected: Vec<&DetectedTree> = detected_trees
        .iter()
        .filter(|t| matches!(t.status, HealthStatus::PestOrFungus | HealthStatus::DeadStanding))
        .collect();

    let n = affected.len();
    if n == 0 {
        return Vec::new();
    }

    // Jika hanya ada 1 atau 2 pohon terdampak, langsung kembalikan rata-rata koordinatnya
    if n <= 2 || max_clusters <= 1 {
        let sum_lon: f64 = affected.iter().map(|t| t.location.lon).sum();
        let sum_lat: f64 = affected.iter().map(|t| t.location.lat).sum();
        return vec![OutbreakHotspot {
            hotspot_id: 1,
            center: GeoPoint {
                lon: sum_lon / (n as f64),
                lat: sum_lat / (n as f64),
            },
            affected_tree_count: n,
            severity_label: classify_severity(n),
        }];
    }

    let k = max_clusters.min(n);
    let mut flat_coords = Vec::with_capacity(n * 2);
    for tree in &affected {
        flat_coords.push(tree.location.lon);
        flat_coords.push(tree.location.lat);
    }

    let Ok(matrix) = Array2::from_shape_vec((n, 2), flat_coords) else {
        return Vec::new();
    };

    let dataset = DatasetBase::from(matrix);
    let Ok(model) = KMeans::params(k)
        .max_n_iterations(100)
        .tolerance(1e-5)
        .fit(&dataset)
    else {
        return Vec::new();
    };

    let assignments = model.predict(&dataset);
    let centroids = model.centroids();

    let mut counts = vec![0usize; k];
    for &cluster_idx in assignments.iter() {
        if cluster_idx < k {
            counts[cluster_idx] += 1;
        }
    }

    let mut hotspots = Vec::new();
    for c in 0..k {
        if counts[c] == 0 {
            continue;
        }
        hotspots.push(OutbreakHotspot {
            hotspot_id: c + 1,
            center: GeoPoint {
                lon: centroids[[c, 0]],
                lat: centroids[[c, 1]],
            },
            affected_tree_count: counts[c],
            severity_label: classify_severity(counts[c]),
        });
    }

    // Urutkan dari episentrum dengan pohon terdampak paling banyak
    hotspots.sort_by(|a, b| b.affected_tree_count.cmp(&a.affected_tree_count));
    for (idx, h) in hotspots.iter_mut().enumerate() {
        h.hotspot_id = idx + 1;
    }

    info!(
        "Klasterisasi wabah selesai: {} episentrum ditemukan dari {} pohon sakit/mati",
        hotspots.len(),
        n
    );

    hotspots
}

fn classify_severity(count: usize) -> String {
    if count >= 15 {
        "Tinggi (Episentrum Aktif)".to_string()
    } else if count >= 5 {
        "Sedang (Perlu Isolasi)".to_string()
    } else {
        "Rendah (Sporadis)".to_string()
    }
}
