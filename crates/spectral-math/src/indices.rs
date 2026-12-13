use arborsight_core::config::SpectralConfig;
use arborsight_core::HealthStatus;
use ndarray::Array1;
use serde::{Deserialize, Serialize};

/// Ringkasan statistik spektral pada area satu tajuk pohon untuk fitur multimodal.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CanopySpectralStats {
    pub mean_index: f32,
    pub std_index: f32,
    pub greenness_ratio: f32,
    pub stress_pixel_fraction: f32,
}

impl CanopySpectralStats {
    /// Mengonversi statistik spektral menjadi vektor 4-dimensi siap input ke Spectral Gate DL.
    pub fn to_feature_vector(&self) -> Array1<f32> {
        Array1::from_vec(vec![
            self.mean_index,
            self.std_index,
            self.greenness_ratio,
            self.stress_pixel_fraction,
        ])
    }
}

/// Menghitung VARI (Visible Atmospherically Resistant Index) untuk kamera RGB.
/// Rumus: (Green - Red) / (Green + Red - Blue + epsilon), rentang efektif [-1.0, 1.0].
#[inline]
pub fn compute_vari_pixel(r: u8, g: u8, b: u8) -> f32 {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;

    let denom = gf + rf - bf;
    if denom.abs() < 1e-5 {
        return 0.0;
    }
    ((gf - rf) / denom).clamp(-1.0, 1.0)
}

/// Menghitung ExG (Excess Green Index) yang tahan terhadap bayangan awan pada citra drone RGB.
/// Rumus: 2*G - R - B (ternormalisasi ke [-1.0, 1.0]).
#[inline]
pub fn compute_exg_pixel(r: u8, g: u8, b: u8) -> f32 {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    ((2.0 * gf - rf - bf) * 0.5).clamp(-1.0, 1.0)
}

/// Menghitung NDVI (Normalized Difference Vegetation Index) untuk sensor Multispektral (Red + NIR).
#[inline]
pub fn compute_ndvi_pixel(red: f32, nir: f32) -> f32 {
    let denom = nir + red;
    if denom.abs() < 1e-5 {
        return 0.0;
    }
    ((nir - red) / denom).clamp(-1.0, 1.0)
}

/// Menghitung NDRE (Normalized Difference Red-Edge) untuk deteksi dini penyakit akar/daun.
#[inline]
pub fn compute_ndre_pixel(red_edge: f32, nir: f32) -> f32 {
    let denom = nir + red_edge;
    if denom.abs() < 1e-5 {
        return 0.0;
    }
    ((nir - red_edge) / denom).clamp(-1.0, 1.0)
}

/// Mengekstrak statistik spektral dari potongan gambar tajuk pohon (buffer RGB).
pub fn analyze_rgb_canopy(rgb_bytes: &[u8], cfg: &SpectralConfig) -> CanopySpectralStats {
    let pixel_count = rgb_bytes.len() / 3;
    if pixel_count == 0 {
        return CanopySpectralStats {
            mean_index: 0.0,
            std_index: 0.0,
            greenness_ratio: 0.0,
            stress_pixel_fraction: 1.0,
        };
    }

    let mut indices = Vec::with_capacity(pixel_count);
    let mut green_pixels = 0usize;
    let mut stressed_pixels = 0usize;

    for chunk in rgb_bytes.chunks_exact(3) {
        let r = chunk[0];
        let g = chunk[1];
        let b = chunk[2];

        // Gabungkan VARI & ExG agar stabil di berbagai pencahayaan
        let vari = compute_vari_pixel(r, g, b);
        let exg = compute_exg_pixel(r, g, b);
        let combined = (0.6 * vari + 0.4 * exg).clamp(-1.0, 1.0);

        if combined >= cfg.healthy_min_index {
            green_pixels += 1;
        }
        if combined < cfg.early_stress_min_index {
            stressed_pixels += 1;
        }
        indices.push(combined);
    }

    let n = indices.len() as f32;
    let mean = indices.iter().sum::<f32>() / n;
    let variance = indices
        .iter()
        .map(|&v| {
            let diff = v - mean;
            diff * diff
        })
        .sum::<f32>()
        / n;

    CanopySpectralStats {
        mean_index: mean,
        std_index: variance.sqrt(),
        greenness_ratio: green_pixels as f32 / n,
        stress_pixel_fraction: stressed_pixels as f32 / n,
    }
}

/// Menentukan klasifikasi dasar berbasis ambang batas spektral (baseline agronomi).
pub fn classify_by_spectral_threshold(
    stats: &CanopySpectralStats,
    cfg: &SpectralConfig,
) -> HealthStatus {
    if stats.mean_index >= cfg.healthy_min_index && stats.stress_pixel_fraction < 0.25 {
        HealthStatus::Healthy
    } else if stats.mean_index >= cfg.early_stress_min_index {
        HealthStatus::EarlyStress
    } else if stats.mean_index > 0.02 {
        HealthStatus::PestOrFungus
    } else {
        HealthStatus::DeadStanding
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_healthy_green_canopy() {
        let cfg = SpectralConfig {
            healthy_min_index: 0.25,
            early_stress_min_index: 0.10,
            critical_max_index: 0.09,
        };
        // Simulasi tajuk hijau segar (R=35, G=165, B=40)
        let rgb = vec![35, 165, 40].repeat(64);
        let stats = analyze_rgb_canopy(&rgb, &cfg);
        assert!(stats.mean_index > 0.30);
        assert_eq!(classify_by_spectral_threshold(&stats, &cfg), HealthStatus::Healthy);
    }
}
