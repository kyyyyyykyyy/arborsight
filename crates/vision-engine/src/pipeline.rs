use crate::backend::InferenceBackend;
use crate::models::centernet::{CenterNetConfig, CenterNetCrownDetector};
use crate::models::convnext_fusion::{ConvNeXtFusionConfig, ConvNeXtSpectralClassifier};
use crate::weights::load_module_safetensors;
use arborsight_core::config::{ModelConfig, SpectralConfig};
use arborsight_core::{ArborResult, DetectedTree, GeoPoint, HealthStatus, PixelBBox, TileMetadata};
use burn::tensor::{Tensor, TensorData};
use chrono::Utc;
use image::imageops::FilterType;
use image::{DynamicImage, RgbImage};
use spectral_math::{analyze_rgb_canopy, classify_by_spectral_threshold};
use std::path::Path;
use tracing::info;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct RawCrownDetection {
    pub global_bbox: PixelBBox,
    pub confidence: f32,
    pub spectral_index: f32,
    pub status: HealthStatus,
}

pub struct ArborVisionPipeline {
    detector: CenterNetCrownDetector<InferenceBackend>,
    classifier: ConvNeXtSpectralClassifier<InferenceBackend>,
    has_trained_detector: bool,
    has_trained_classifier: bool,
    device: <InferenceBackend as burn::tensor::backend::Backend>::Device,
}

impl ArborVisionPipeline {
    pub fn new(
        detector_weights: Option<&Path>,
        classifier_weights: Option<&Path>,
        device: <InferenceBackend as burn::tensor::backend::Backend>::Device,
    ) -> ArborResult<Self> {
        let mut detector = CenterNetConfig::new().init(&device);
        let mut has_trained_detector = false;
        if let Some(path) = detector_weights.filter(|p| p.exists()) {
            detector = load_module_safetensors(detector, path, &device)?;
            has_trained_detector = true;
        }

        let mut classifier = ConvNeXtFusionConfig::new().init(&device);
        let mut has_trained_classifier = false;
        if let Some(path) = classifier_weights.filter(|p| p.exists()) {
            classifier = load_module_safetensors(classifier, path, &device)?;
            has_trained_classifier = true;
        }

        Ok(Self {
            detector,
            classifier,
            has_trained_detector,
            has_trained_classifier,
            device,
        })
    }

    /// Detektor cadangan berbasis indeks vegetasi (ExG / VARI) saat bobot CenterNet belum dilatih.
    fn detect_canopy_peaks_fallback(rgb_bytes: &[u8], tile_size: u32) -> Vec<(PixelBBox, f32)> {
        let s = tile_size as usize;
        let mut veg_map = vec![0.0f32; s * s];
        for i in 0..(s * s) {
            let r = rgb_bytes[i * 3] as f32 / 255.0;
            let g = rgb_bytes[i * 3 + 1] as f32 / 255.0;
            let b = rgb_bytes[i * 3 + 2] as f32 / 255.0;
            // Menangkap tajuk hijau sehat maupun tajuk menguning (stres), sambil menyaring tanah kecokelatan
            let exg = (2.0 * g - r - b).max(0.0);
            let yellow_canopy = ((g - b) * 0.7).max(0.0);
            veg_map[i] = exg.max(yellow_canopy);
        }

        let radius = 20usize;
        let step = 8usize;
        let mut peaks = Vec::new();

        let mut y = radius;
        while y + radius < s {
            let mut x = radius;
            while x + radius < s {
                let mut sum = 0.0f32;
                let mut count = 0.0f32;
                for dy in (y - 12..=y + 12).step_by(3) {
                    for dx in (x - 12..=x + 12).step_by(3) {
                        sum += veg_map[dy * s + dx];
                        count += 1.0;
                    }
                }
                let mean_score = sum / count.max(1.0);
                if mean_score > 0.16 {
                    let conf = (mean_score * 2.2).clamp(0.65, 0.98);
                    peaks.push((
                        PixelBBox {
                            x_min: (x as f32 - 22.0).max(0.0),
                            y_min: (y as f32 - 22.0).max(0.0),
                            x_max: (x as f32 + 22.0).min(tile_size as f32),
                            y_max: (y as f32 + 22.0).min(tile_size as f32),
                        },
                        conf,
                    ));
                }
                x += step;
            }
            y += step;
        }
        peaks
    }

    pub fn process_tile(
        &self,
        meta: &TileMetadata,
        rgb_bytes: &[u8],
        tile_size: u32,
        model_cfg: &ModelConfig,
        spectral_cfg: &SpectralConfig,
    ) -> ArborResult<Vec<RawCrownDetection>> {
        let detections = if self.has_trained_detector {
            let size = tile_size as usize;
            let hw = size * size;
            let mut chw = vec![0.0f32; 3 * hw];

            for i in 0..hw {
                chw[i] = rgb_bytes[i * 3] as f32 / 255.0;
                chw[hw + i] = rgb_bytes[i * 3 + 1] as f32 / 255.0;
                chw[2 * hw + i] = rgb_bytes[i * 3 + 2] as f32 / 255.0;
            }

            let input_tensor = Tensor::<InferenceBackend, 4>::from_data(
                TensorData::new(chw, [1, 3, size, size]),
                &self.device,
            );

            let output = self.detector.forward(input_tensor);
            let peaks = CenterNetCrownDetector::decode_peaks(
                &output,
                model_cfg.confidence_threshold,
                4.0,
            );
            peaks.into_iter().next().unwrap_or_default()
        } else {
            Self::detect_canopy_peaks_fallback(rgb_bytes, tile_size)
        };

        if detections.is_empty() {
            return Ok(Vec::new());
        }

        let Some(tile_img) = RgbImage::from_raw(tile_size, tile_size, rgb_bytes.to_vec()) else {
            return Ok(Vec::new());
        };
        let dyn_tile = DynamicImage::ImageRgb8(tile_img);
        let crop_res = model_cfg.crop_resolution;

        let mut results = Vec::with_capacity(detections.len());

        for (local_bbox, conf) in detections {
            let x = (local_bbox.x_min.max(0.0) as u32).min(tile_size.saturating_sub(1));
            let y = (local_bbox.y_min.max(0.0) as u32).min(tile_size.saturating_sub(1));
            let w = ((local_bbox.x_max - local_bbox.x_min).max(4.0) as u32)
                .min(tile_size.saturating_sub(x));
            let h = ((local_bbox.y_max - local_bbox.y_min).max(4.0) as u32)
                .min(tile_size.saturating_sub(y));

            let crop_rgb = dyn_tile
                .crop_imm(x, y, w.max(1), h.max(1))
                .resize_exact(crop_res, crop_res, FilterType::Triangle)
                .to_rgb8();

            let stats = analyze_rgb_canopy(crop_rgb.as_raw(), spectral_cfg);

            let status = if self.has_trained_classifier {
                let c_size = crop_res as usize;
                let c_hw = c_size * c_size;
                let raw = crop_rgb.as_raw();
                let mut c_chw = vec![0.0f32; 3 * c_hw];
                for idx in 0..c_hw {
                    let r = raw[idx * 3] as f32 / 255.0;
                    let g = raw[idx * 3 + 1] as f32 / 255.0;
                    let b = raw[idx * 3 + 2] as f32 / 255.0;
                    c_chw[idx] = (r - 0.485) / 0.229;
                    c_chw[c_hw + idx] = (g - 0.456) / 0.224;
                    c_chw[2 * c_hw + idx] = (b - 0.406) / 0.225;
                }

                let crop_tensor = Tensor::<InferenceBackend, 4>::from_data(
                    TensorData::new(c_chw, [1, 3, c_size, c_size]),
                    &self.device,
                );
                let spec_tensor = Tensor::<InferenceBackend, 2>::from_data(
                    TensorData::new(
                        vec![
                            stats.mean_index,
                            stats.std_index,
                            stats.greenness_ratio,
                            stats.stress_pixel_fraction,
                        ],
                        [1, 4],
                    ),
                    &self.device,
                );

                self.classifier
                    .predict_status(crop_tensor, spec_tensor)
                    .into_iter()
                    .next()
                    .map(|(s, _)| s)
                    .unwrap_or_else(|| classify_by_spectral_threshold(&stats, spectral_cfg))
            } else {
                classify_by_spectral_threshold(&stats, spectral_cfg)
            };

            let global_bbox = PixelBBox {
                x_min: local_bbox.x_min + meta.offset_x as f32,
                y_min: local_bbox.y_min + meta.offset_y as f32,
                x_max: local_bbox.x_max + meta.offset_x as f32,
                y_max: local_bbox.y_max + meta.offset_y as f32,
            };

            results.push(RawCrownDetection {
                global_bbox,
                confidence: conf,
                spectral_index: stats.mean_index,
                status,
            });
        }

        Ok(results)
    }

    pub fn deduplicate_detections(
        mut detections: Vec<RawCrownDetection>,
        min_distance_pixels: f32,
    ) -> Vec<RawCrownDetection> {
        detections.sort_by(|a, b| {
            b.confidence
                .partial_cmp(&a.confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let min_dist_sq = min_distance_pixels * min_distance_pixels;
        let mut kept: Vec<RawCrownDetection> = Vec::with_capacity(detections.len());

        for candidate in detections {
            let (cx, cy) = candidate.global_bbox.center();
            let is_duplicate = kept.iter().any(|existing| {
                let (ex, ey) = existing.global_bbox.center();
                let dx = cx - ex;
                let dy = cy - ey;
                (dx * dx + dy * dy) < min_dist_sq
            });

            if !is_duplicate {
                kept.push(candidate);
            }
        }

        info!(
            "Deduplikasi overlap selesai: {} individu pohon unik terverifikasi",
            kept.len()
        );
        kept
    }

    pub fn build_detected_tree(
        block_id: &str,
        location: GeoPoint,
        crown_radius_meters: f32,
        det: &RawCrownDetection,
    ) -> DetectedTree {
        DetectedTree {
            tree_id: Uuid::new_v4(),
            block_id: block_id.to_string(),
            location,
            crown_radius_meters,
            confidence: det.confidence,
            spectral_index: det.spectral_index,
            status: det.status,
            detected_at: Utc::now(),
        }
    }
}

