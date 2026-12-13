use arborsight_core::{ArborResult, BlockSummary, DetectedTree, EmptySpot, HealthStatus};
use serde_json::json;
use spatial_analytics::OutbreakHotspot;
use std::fs;
use std::path::Path;
use tracing::info;

/// Merender peta web interaktif dengan citra satelit (Esri + CartoDB) & skala radius dinamis.
pub fn export_interactive_web_map<P: AsRef<Path>>(
    out_path: P,
    summary: &BlockSummary,
    trees: &[DetectedTree],
    empty_spots: &[EmptySpot],
    hotspots: &[OutbreakHotspot],
) -> ArborResult<()> {
    let mut tree_items = Vec::with_capacity(trees.len());
    for t in trees {
        let (status_key, status_label, color, action) = match t.status {
            HealthStatus::Healthy => ("healthy", "Sehat (Healthy)", "#22c55e", "Pemeliharaan Rutin"),
            HealthStatus::EarlyStress => ("stress", "Stres Awal", "#eab308", "Cek Kelembaban & Pemupukan"),
            HealthStatus::PestOrFungus => ("pest", "Hama / Jamur", "#f97316", "Isolasi & Aplikasi Fungisida/Insektisida"),
            HealthStatus::DeadStanding => ("dead", "Mati Tegak", "#ef4444", "Sanitasi/Tumbang & Sisip Bibit"),
        };
        tree_items.push(json!({
            "lat": t.location.lat,
            "lon": t.location.lon,
            "status": status_key,
            "label": status_label,
            "color": color,
            "spectral": (t.spectral_index * 1000.0).round() / 1000.0,
            "conf": (t.confidence * 100.0).round(),
            "action": action
        }));
    }

    let mut spot_items = Vec::with_capacity(empty_spots.len());
    for s in empty_spots {
        spot_items.push(json!({
            "lat": s.location.lat,
            "lon": s.location.lon,
            "dist": (s.distance_to_nearest_tree_m * 100.0).round() / 100.0
        }));
    }

    let mut hotspot_items = Vec::with_capacity(hotspots.len());
    for h in hotspots {
        hotspot_items.push(json!({
            "id": h.hotspot_id,
            "lat": h.center.lat,
            "lon": h.center.lon,
            "count": h.affected_tree_count,
            "severity": h.severity_label
        }));
    }

    let payload_json = serde_json::to_string(&json!({
        "trees": tree_items,
        "spots": spot_items,
        "hotspots": hotspot_items
    }))
    .unwrap_or_else(|_| "{}".to_string());

    let html = format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>ArborSight-GeoAI — Peta Satelit Blok {block_id}</title>
<link rel="stylesheet" href="https://unpkg.com/leaflet@1.9.4/dist/leaflet.css" crossorigin=""/>
<script src="https://unpkg.com/leaflet@1.9.4/dist/leaflet.js" crossorigin=""></script>
<style>
  * {{ box-sizing: border-box; }}
  body {{ font-family: system-ui, -apple-system, sans-serif; background: #0f172a; color: #f8fafc; margin: 0; padding: 16px; }}
  .container {{ max-width: 1180px; margin: auto; }}
  .header {{ display: flex; justify-content: space-between; align-items: center; margin-bottom: 14px; flex-wrap: wrap; gap: 8px; }}
  h1 {{ margin: 0; font-size: 20px; color: #38bdf8; }}
  .kpi-grid {{ display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; margin-bottom: 14px; }}
  .kpi {{ background: #1e293b; padding: 12px 16px; border-radius: 10px; border: 1px solid #334155; }}
  .kpi-title {{ font-size: 11px; color: #94a3b8; text-transform: uppercase; letter-spacing: 0.5px; }}
  .kpi-val {{ font-size: 22px; font-weight: 700; margin-top: 4px; }}
  .map-card {{ background: #1e293b; padding: 14px; border-radius: 12px; border: 1px solid #334155; }}
  .toolbar {{ display: flex; flex-wrap: wrap; gap: 12px; font-size: 13px; margin-bottom: 12px; color: #cbd5e1; align-items: center; }}
  .filter-item {{ display: inline-flex; align-items: center; gap: 6px; cursor: pointer; background: #0f172a; padding: 5px 10px; border-radius: 6px; border: 1px solid #334155; user-select: none; }}
  .dot {{ display: inline-block; width: 10px; height: 10px; border-radius: 50%; }}
  #map {{ width: 100%; height: 600px; border-radius: 8px; background: #090d16; z-index: 1; }}
  .leaflet-popup-content-wrapper {{ background: #1e293b; color: #f8fafc; border: 1px solid #475569; border-radius: 8px; }}
  .leaflet-popup-tip {{ background: #1e293b; }}
</style>
</head>
<body>
<div class="container">
  <div class="header">
    <h1>ArborSight-GeoAI — Peta Sensus Satelit Blok {block_id}</h1>
    <span style="font-size:13px;color:#94a3b8;">Luas Area: <strong>{area:.2} Ha</strong></span>
  </div>
  <div class="kpi-grid">
    <div class="kpi">
      <div class="kpi-title">Total Pohon Hidup</div>
      <div class="kpi-val" style="color:#22c55e;">{live_trees} <span style="font-size:13px;color:#94a3b8;">pokok</span></div>
    </div>
    <div class="kpi">
      <div class="kpi-title">SPH Aktual / Target</div>
      <div class="kpi-val">{actual_sph:.1} <span style="font-size:14px;color:#94a3b8;">/ {target_sph:.0}</span></div>
    </div>
    <div class="kpi">
      <div class="kpi-title">Stres & Wabah</div>
      <div class="kpi-val" style="color:#f97316;">{sick_trees} <span style="font-size:13px;color:#94a3b8;">pokok</span></div>
    </div>
    <div class="kpi">
      <div class="kpi-title">Rekomendasi Sisip Bibit</div>
      <div class="kpi-val" style="color:#38bdf8;">{replant} <span style="font-size:13px;color:#94a3b8;">titik</span></div>
    </div>
  </div>
  <div class="map-card">
    <div class="toolbar">
      <label class="filter-item"><input type="checkbox" checked onchange="toggleLayer('healthy', this.checked)"><span class="dot" style="background:#22c55e;"></span>Sehat ({healthy})</label>
      <label class="filter-item"><input type="checkbox" checked onchange="toggleLayer('stress', this.checked)"><span class="dot" style="background:#eab308;"></span>Stres Awal ({stress})</label>
      <label class="filter-item"><input type="checkbox" checked onchange="toggleLayer('pest', this.checked)"><span class="dot" style="background:#f97316;"></span>Hama / Jamur ({pest})</label>
      <label class="filter-item"><input type="checkbox" checked onchange="toggleLayer('dead', this.checked)"><span class="dot" style="background:#ef4444;"></span>Mati Tegak ({dead})</label>
      <label class="filter-item"><input type="checkbox" checked onchange="toggleLayer('spots', this.checked)"><span class="dot" style="border:2px solid #38bdf8;"></span>Titik Sisip ({empty})</label>
      <label class="filter-item"><input type="checkbox" checked onchange="toggleLayer('hotspots', this.checked)"><span class="dot" style="background:#a855f7;"></span>Episentrum Wabah ({hotspots_len})</label>
    </div>
    <div id="map"></div>
  </div>
</div>

<script>
const DATA = {payload_json};

function radiusForZoom(z) {{
  if (z >= 19) return 6.0;
  if (z === 18) return 4.2;
  if (z === 17) return 2.8;
  return 1.8;
}}

function initMap() {{
  if (typeof L === 'undefined') {{
    document.getElementById('map').innerHTML = '<div style="padding:24px;color:#94a3b8;">Mode Offline: Tidak dapat memuat tile satelit dari internet.</div>';
    return;
  }}

  const map = L.map('map', {{ maxZoom: 20 }});
  window.arborMap = map;

  const satellite = L.tileLayer('https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{{z}}/{{y}}/{{x}}', {{
    attribution: 'Tiles &copy; Esri World Imagery',
    maxNativeZoom: 19,
    maxZoom: 20
  }}).addTo(map);

  const voyager = L.tileLayer('https://server.arcgisonline.com/ArcGIS/rest/services/World_Street_Map/MapServer/tile/{{z}}/{{y}}/{{x}}', {{
    attribution: '&copy; OpenStreetMap &copy; CARTO',
    subdomains: 'abcd',
    maxNativeZoom: 19,
    maxZoom: 20
  }});

  L.control.layers({{
    "Citra Satelit (Esri)": satellite,
    "Peta Jalan & Wilayah (Esri)": voyager
  }}).addTo(map);
  L.control.scale({{ imperial: false }}).addTo(map);

  window.layerGroups = {{
    healthy: L.layerGroup().addTo(map),
    stress: L.layerGroup().addTo(map),
    pest: L.layerGroup().addTo(map),
    dead: L.layerGroup().addTo(map),
    spots: L.layerGroup().addTo(map),
    hotspots: L.layerGroup().addTo(map)
  }};

  const allMarkers = [];
  const bounds = [];

  DATA.spots.forEach(s => {{
    bounds.push([s.lat, s.lon]);
    const m = L.circleMarker([s.lat, s.lon], {{
      radius: 4.0,
      color: '#38bdf8',
      weight: 1.8,
      dashArray: '3,3',
      fillOpacity: 0.15
    }}).bindPopup(
      `<strong>Titik Kosong (Sisip Bibit)</strong><br>GPS: ${{s.lat.toFixed(6)}}, ${{s.lon.toFixed(6)}}<br>Jarak pohon terdekat: ${{s.dist}} m<br>Aksi: <em>Buat Lubang Tanam & Sisip</em>`
    ).addTo(window.layerGroups.spots);
    allMarkers.push(m);
  }});

  DATA.trees.forEach(t => {{
    bounds.push([t.lat, t.lon]);
    const m = L.circleMarker([t.lat, t.lon], {{
      radius: 4.5,
      fillColor: t.color,
      color: '#0f172a',
      weight: 0.8,
      fillOpacity: 0.92
    }}).bindPopup(
      `<strong>${{t.label}}</strong><br>GPS: ${{t.lat.toFixed(6)}}, ${{t.lon.toFixed(6)}}<br>Indeks Spektral: ${{t.spectral}}<br>Confidence: ${{t.conf}}%<br>Tindakan: <em>${{t.action}}</em>`
    ).addTo(window.layerGroups[t.status]);
    allMarkers.push(m);
  }});

  DATA.hotspots.forEach(h => {{
    L.circle([h.lat, h.lon], {{
      radius: 22,
      color: '#c084fc',
      weight: 2,
      dashArray: '5,4',
      fillColor: '#a855f7',
      fillOpacity: 0.22
    }}).bindPopup(
      `<strong>Episentrum Wabah #${{h.id}}</strong><br>Tingkat: ${{h.severity}}<br>Pohon Terdampak: ${{h.count}} pokok`
    ).addTo(window.layerGroups.hotspots);
  }});

  if (bounds.length > 0) {{
    map.fitBounds(bounds, {{ padding: [25, 25], maxZoom: 18 }});
  }} else {{
    map.setView([2.9675, 99.1865], 18);
  }}

  const updateSizes = () => {{
    const r = radiusForZoom(map.getZoom());
    allMarkers.forEach(m => m.setRadius(r));
  }};
  updateSizes();
  map.on('zoomend', updateSizes);
}}

function toggleLayer(name, visible) {{
  if (!window.layerGroups || !window.layerGroups[name]) return;
  if (visible) {{
    window.layerGroups[name].addTo(window.arborMap);
  }} else {{
    window.layerGroups[name].remove();
  }}
}}

initMap();
</script>
</body>
</html>"##,
        block_id = summary.block_id,
        area = summary.area_hectares,
        live_trees = summary.total_live_trees,
        actual_sph = summary.actual_sph,
        target_sph = summary.target_sph,
        sick_trees = summary.early_stress_count + summary.pest_or_fungus_count,
        replant = summary.recommended_replanting_count,
        healthy = summary.healthy_count,
        stress = summary.early_stress_count,
        pest = summary.pest_or_fungus_count,
        dead = summary.dead_standing_count,
        empty = empty_spots.len(),
        hotspots_len = hotspots.len(),
        payload_json = payload_json
    );

    if let Some(parent) = out_path.as_ref().parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(out_path.as_ref(), html)?;
    info!("Peta satelit interaktif berhasil dibuat di {:?}", out_path.as_ref());
    Ok(())
}
