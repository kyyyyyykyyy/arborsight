use arborsight_core::{ArborResult, DetectedTree, EmptySpot, GeoPoint, HealthStatus};
use geo_tiler::GeoTransform;
use serde_json::{json, Value};
use spatial_analytics::OutbreakHotspot;
use std::fs;
use std::path::Path;
use tracing::info;

fn status_to_hex_color(status: HealthStatus) -> &'static str {
    match status {
        HealthStatus::Healthy => "#22c55e",
        HealthStatus::EarlyStress => "#eab308",
        HealthStatus::PestOrFungus => "#f97316",
        HealthStatus::DeadStanding => "#ef4444",
    }
}

fn status_to_label(status: HealthStatus) -> &'static str {
    match status {
        HealthStatus::Healthy => "Healthy",
        HealthStatus::EarlyStress => "EarlyStress",
        HealthStatus::PestOrFungus => "PestOrFungus",
        HealthStatus::DeadStanding => "DeadStanding",
    }
}

fn maybe_obfuscate(pt: GeoPoint, transform: Option<&GeoTransform>, obfuscate: bool) -> GeoPoint {
    if obfuscate {
        if let Some(tf) = transform {
            return GeoPoint { lon: pt.lon + 0.1375, lat: pt.lat - 0.0842 };
        }
    }
    pt
}

/// Mengekspor seluruh entitas spasial (pohon, titik sisip, dan episentrum wabah) ke file GeoJSON.
pub fn export_plantation_geojson<P: AsRef<Path>>(
    out_path: P,
    trees: &[DetectedTree],
    empty_spots: &[EmptySpot],
    hotspots: &[OutbreakHotspot],
    transform: Option<&GeoTransform>,
    obfuscate_coordinates: bool,
) -> ArborResult<()> {
    let mut features: Vec<Value> = Vec::with_capacity(
        trees.len() + empty_spots.len() + hotspots.len(),
    );

    // 1. Layer Pohon Terdeteksi
    for tree in trees {
        let loc = maybe_obfuscate(tree.location, transform, obfuscate_coordinates);
        features.push(json!({
            "type": "Feature",
            "geometry": {
                "type": "Point",
                "coordinates": [loc.lon, loc.lat]
            },
            "properties": {
                "layer": "detected_tree",
                "tree_id": tree.tree_id.to_string(),
                "block_id": tree.block_id,
                "status": status_to_label(tree.status),
                "marker_color": status_to_hex_color(tree.status),
                "confidence": (tree.confidence * 1000.0).round() / 1000.0,
                "spectral_index": (tree.spectral_index * 1000.0).round() / 1000.0,
                "crown_radius_m": tree.crown_radius_meters,
                "detected_at": tree.detected_at.to_rfc3339()
            }
        }));
    }

    // 2. Layer Titik Kosong (Rekomendasi Penyisipan Bibit)
    for spot in empty_spots {
        let loc = maybe_obfuscate(spot.location, transform, obfuscate_coordinates);
        features.push(json!({
            "type": "Feature",
            "geometry": {
                "type": "Point",
                "coordinates": [loc.lon, loc.lat]
            },
            "properties": {
                "layer": "empty_planting_spot",
                "spot_id": spot.spot_id.to_string(),
                "block_id": spot.block_id,
                "marker_color": "#38bdf8",
                "nearest_tree_m": (spot.distance_to_nearest_tree_m * 100.0).round() / 100.0,
                "action": "Sisip Bibit Baru"
            }
        }));
    }

    // 3. Layer Episentrum Wabah Hama/Jamur
    for hs in hotspots {
        let loc = maybe_obfuscate(hs.center, transform, obfuscate_coordinates);
        features.push(json!({
            "type": "Feature",
            "geometry": {
                "type": "Point",
                "coordinates": [loc.lon, loc.lat]
            },
            "properties": {
                "layer": "outbreak_hotspot",
                "hotspot_id": hs.hotspot_id,
                "affected_trees": hs.affected_tree_count,
                "severity": hs.severity_label,
                "marker_color": "#a855f7"
            }
        }));
    }

    let collection = json!({
        "type": "FeatureCollection",
        "metadata": {
            "generator": "ArborSight-GeoAI",
            "obfuscated": obfuscate_coordinates,
            "total_trees": trees.len(),
            "total_empty_spots": empty_spots.len(),
            "total_hotspots": hotspots.len()
        },
        "features": features
    });

    if let Some(parent) = out_path.as_ref().parent() {
        fs::create_dir_all(parent)?;
    }
    let pretty = serde_json::to_string_pretty(&collection).map_err(|e| arborsight_core::ArborError::SerializationError(e.to_string()))?;
    fs::write(out_path.as_ref(), pretty)?;

    info!(
        "File GeoJSON ({} fitur) berhasil diekspor ke {:?}",
        features.len(),
        out_path.as_ref()
    );
    Ok(())
}
