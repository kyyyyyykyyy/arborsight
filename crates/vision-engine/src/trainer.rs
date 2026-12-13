use crate::backend::TrainingBackend;
use crate::models::convnext_fusion::{ConvNeXtFusionConfig, ConvNeXtSpectralClassifier};
use crate::weights::save_module_safetensors;
use arborsight_core::config::SpectralConfig;
use arborsight_core::{ArborError, ArborResult};
use arrow::array::{BinaryArray, StringArray};
use burn::module::AutodiffModule;
use burn::nn::loss::CrossEntropyLossConfig;
use burn::optim::{AdamWConfig, GradientsParams, Optimizer};
use burn::tensor::backend::Backend;
use burn::tensor::{Int, Tensor, TensorData};
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use rand::seq::SliceRandom;
use rand::{thread_rng, Rng};
use serde::{Deserialize, Serialize};
use spectral_math::analyze_rgb_canopy;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use tracing::{info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpochMetric {
    pub epoch: usize,
    pub train_loss: f32,
    pub test_loss: f32,
    pub test_accuracy: f32,
    pub generalization_gap: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingReport {
    pub total_samples_used: usize,
    pub train_samples_count: usize,
    pub test_samples_count: usize,
    pub best_epoch: usize,
    pub best_test_loss: f32,
    pub best_test_accuracy: f32,
    pub final_gap: f32,
    pub is_well_generalized: bool,
    pub best_weights_path: PathBuf,
    pub chart_html_path: PathBuf,
    pub history: Vec<EpochMetric>,
}

struct PreparedSample {
    rgb_hwc_u8: Vec<u8>,
    spectral: [f32; 4],
    label_idx: i64,
}

fn map_label_to_class(label: &str) -> i64 {
    let lower = label.to_lowercase();
    if lower.contains("healthy") || lower.contains("sehat") {
        0
    } else if lower.contains("dead")
        || lower.contains("mati")
        || lower.contains("kering")
        || lower.contains("late_blight")
        || lower.contains("black_rot")
        || lower.contains("esca")
    {
        3
    } else if lower.contains("stress")
        || lower.contains("early")
        || lower.contains("yellow")
        || lower.contains("kuning")
        || lower.contains("scorch")
        || lower.contains("greening")
    {
        1
    } else {
        2
    }
}

fn load_samples_from_parquet<P: AsRef<Path>>(
    parquet_path: P,
    crop_res: usize,
    spectral_cfg: &SpectralConfig,
    max_samples: usize,
) -> ArborResult<Vec<PreparedSample>> {
    let file = File::open(parquet_path.as_ref())?;
    let builder = ParquetRecordBatchReaderBuilder::try_new(file)
        .map_err(|e| ArborError::SerializationError(format!("Gagal membaca Parquet: {}", e)))?;

    let reader = builder
        .with_batch_size(128)
        .build()
        .map_err(|e| ArborError::SerializationError(format!("Gagal membuat reader Parquet: {}", e)))?;

    let mut samples = Vec::with_capacity(max_samples.min(15_000));

    for batch_res in reader {
        let batch = batch_res
            .map_err(|e| ArborError::SerializationError(format!("Batch Parquet korup: {}", e)))?;

        let labels = batch
            .column_by_name("label")
            .and_then(|c| c.as_any().downcast_ref::<StringArray>())
            .ok_or_else(|| ArborError::SerializationError("Kolom 'label' tidak ditemukan".into()))?;

        let images = batch
            .column_by_name("image_png")
            .and_then(|c| c.as_any().downcast_ref::<BinaryArray>())
            .ok_or_else(|| ArborError::SerializationError("Kolom 'image_png' tidak ditemukan".into()))?;

        for row in (0..batch.num_rows()).step_by(4) {
            if samples.len() >= max_samples {
                return Ok(samples);
            }

            let label_str = labels.value(row);
            let png_bytes = images.value(row);

            let Ok(dyn_img) = image::load_from_memory(png_bytes) else {
                continue;
            };
            let resized = dyn_img
                .resize_exact(
                    crop_res as u32,
                    crop_res as u32,
                    image::imageops::FilterType::Triangle,
                )
                .to_rgb8();

            let raw_rgb = resized.into_raw();
            let stats = analyze_rgb_canopy(&raw_rgb, spectral_cfg);

            samples.push(PreparedSample {
                rgb_hwc_u8: raw_rgb,
                spectral: [
                    stats.mean_index,
                    stats.std_index,
                    stats.greenness_ratio,
                    stats.stress_pixel_fraction,
                ],
                label_idx: map_label_to_class(label_str),
            });
        }
    }

    Ok(samples)
}

fn stratified_train_test_split(
    samples: Vec<PreparedSample>,
    train_ratio: f32,
) -> (Vec<PreparedSample>, Vec<PreparedSample>) {
    let mut buckets: [Vec<PreparedSample>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for s in samples {
        let idx = (s.label_idx.clamp(0, 3)) as usize;
        buckets[idx].push(s);
    }

    let mut rng = thread_rng();
    let mut train_set = Vec::new();
    let mut test_set = Vec::new();

    for bucket in &mut buckets {
        bucket.shuffle(&mut rng);
        let split_at = ((bucket.len() as f32) * train_ratio).round() as usize;
        let test_part = bucket.split_off(split_at.min(bucket.len()));
        train_set.append(bucket);
        test_set.extend(test_part);
    }

    train_set.shuffle(&mut rng);
    test_set.shuffle(&mut rng);
    (train_set, test_set)
}

fn build_batch_tensors(
    chunk: &[PreparedSample],
    crop_res: usize,
    augment: bool,
) -> (Vec<f32>, Vec<f32>, Vec<i64>) {
    let b = chunk.len();
    let hw = crop_res * crop_res;
    let mut img_flat = vec![0.0f32; b * 3 * hw];
    let mut spec_flat = Vec::with_capacity(b * 4);
    let mut target_flat = Vec::with_capacity(b);
    let mut rng = thread_rng();

    for (bi, s) in chunk.iter().enumerate() {
        let h_flip = augment && rng.gen_bool(0.5);
        let v_flip = augment && rng.gen_bool(0.5);
        let brightness_scale = if augment {
            rng.gen_range(0.90f32..1.10f32)
        } else {
            1.0f32
        };

        let base_offset = bi * 3 * hw;
        for y in 0..crop_res {
            let src_y = if v_flip { crop_res - 1 - y } else { y };
            for x in 0..crop_res {
                let src_x = if h_flip { crop_res - 1 - x } else { x };
                let src_idx = (src_y * crop_res + src_x) * 3;
                let dst_idx = y * crop_res + x;

                let r = ((s.rgb_hwc_u8[src_idx] as f32 / 255.0) * brightness_scale).clamp(0.0, 1.0);
                let g =
                    ((s.rgb_hwc_u8[src_idx + 1] as f32 / 255.0) * brightness_scale).clamp(0.0, 1.0);
                let bl =
                    ((s.rgb_hwc_u8[src_idx + 2] as f32 / 255.0) * brightness_scale).clamp(0.0, 1.0);

                img_flat[base_offset + dst_idx] = (r - 0.485) / 0.229;
                img_flat[base_offset + hw + dst_idx] = (g - 0.456) / 0.224;
                img_flat[base_offset + 2 * hw + dst_idx] = (bl - 0.406) / 0.225;
            }
        }

        spec_flat.extend_from_slice(&s.spectral);
        target_flat.push(s.label_idx);
    }

    (img_flat, spec_flat, target_flat)
}

#[allow(clippy::too_many_arguments)]
pub fn train_multimodal_classifier<P: AsRef<Path>>(
    parquet_path: P,
    output_dir: P,
    spectral_cfg: &SpectralConfig,
    max_samples: usize,
    epochs: usize,
    batch_size: usize,
    learning_rate: f64,
    max_gap_threshold: f32,
    device: &<TrainingBackend as Backend>::Device,
) -> ArborResult<TrainingReport> {
    fs::create_dir_all(output_dir.as_ref())?;
    let crop_res = 128usize;

    info!(
        "Memuat hingga {} sampel dari dataset Parquet untuk pelatihan lokal...",
        max_samples
    );
    let all_samples = load_samples_from_parquet(parquet_path, crop_res, spectral_cfg, max_samples)?;
    let total_samples_used = all_samples.len();

    if total_samples_used < 20 {
        return Err(ArborError::ModelError(
            "Jumlah sampel dataset terlalu sedikit (minimal 20 gambar) untuk split 80/20".into(),
        ));
    }

    let (mut train_samples, test_samples) = stratified_train_test_split(all_samples, 0.80);
    let train_count = train_samples.len();
    let test_count = test_samples.len();

    info!(
        "Split Stratified 80/20 Selesai: {} Data Train (80%) | {} Data Test (20%)",
        train_count, test_count
    );

    let mut model: ConvNeXtSpectralClassifier<TrainingBackend> =
        ConvNeXtFusionConfig::new().init(device);
    let mut optimizer = AdamWConfig::new().with_weight_decay(1e-2).init();
    let criterion = CrossEntropyLossConfig::new().init(device);

    let mut history = Vec::with_capacity(epochs);
    let mut best_test_loss = f32::MAX;
    let mut best_test_acc = 0.0f32;
    let mut best_epoch = 1usize;
    let mut consecutive_wide_gap = 0usize;
    let mut rng = thread_rng();

    let best_weights_path = output_dir.as_ref().join("convnext_spectral_best.safetensors");
    let chart_html_path = output_dir.as_ref().join("training_curves.html");

    for epoch in 1..=epochs {
        train_samples.shuffle(&mut rng);

        let mut train_loss_sum = 0.0f32;
        let mut train_batches = 0usize;

        for chunk in train_samples.chunks(batch_size) {
            let b = chunk.len();
            let (img_flat, spec_flat, target_flat) = build_batch_tensors(chunk, crop_res, true);

            let x_img = Tensor::<TrainingBackend, 4>::from_data(
                TensorData::new(img_flat, [b, 3, crop_res, crop_res]),
                device,
            );
            let x_spec = Tensor::<TrainingBackend, 2>::from_data(
                TensorData::new(spec_flat, [b, 4]),
                device,
            );
            let y_true = Tensor::<TrainingBackend, 1, Int>::from_data(
                TensorData::new(target_flat, [b]),
                device,
            );

            let logits = model.forward(x_img, x_spec);
            let loss = criterion.forward(logits, y_true);

            let loss_val = loss.clone().into_data().as_slice::<f32>().unwrap_or(&[0.0])[0];
            train_loss_sum += loss_val;
            train_batches += 1;

            let grads = loss.backward();
            let grads_params = GradientsParams::from_grads(grads, &model);
            let progress = (epoch.saturating_sub(1) as f64) / (epochs.max(1) as f64);
            let cosine_lr = learning_rate * 0.05 + 0.5 * (learning_rate * 0.95) * (1.0 + (std::f64::consts::PI * progress).cos());
            model = optimizer.step(cosine_lr, model, grads_params);
        }

        let avg_train_loss = train_loss_sum / (train_batches.max(1) as f32);

        let valid_model = model.valid();
        let test_criterion = CrossEntropyLossConfig::new().init(device);
        let mut test_loss_sum = 0.0f32;
        let mut test_batches = 0usize;
        let mut correct = 0usize;

        for chunk in test_samples.chunks(batch_size) {
            let b = chunk.len();
            let (img_flat, spec_flat, target_flat) = build_batch_tensors(chunk, crop_res, false);

            let x_img = Tensor::from_data(
                TensorData::new(img_flat, [b, 3, crop_res, crop_res]),
                device,
            );
            let x_spec = Tensor::from_data(TensorData::new(spec_flat, [b, 4]), device);
            let y_true =
                Tensor::<_, 1, Int>::from_data(TensorData::new(target_flat.clone(), [b]), device);

            let logits = valid_model.forward(x_img, x_spec);
            let t_loss = test_criterion.forward(logits.clone(), y_true);
            test_loss_sum += t_loss.into_data().as_slice::<f32>().unwrap_or(&[0.0])[0];
            test_batches += 1;

            let logit_data = logits.into_data();
            let slice = logit_data.as_slice::<f32>().unwrap_or(&[]);
            for i in 0..b {
                let mut best_c = 0i64;
                let mut best_v = f32::NEG_INFINITY;
                for c in 0..4 {
                    let v = slice[i * 4 + c];
                    if v > best_v {
                        best_v = v;
                        best_c = c as i64;
                    }
                }
                if best_c == target_flat[i] {
                    correct += 1;
                }
            }
        }

        let avg_test_loss = test_loss_sum / (test_batches.max(1) as f32);
        let test_acc = (correct as f32) / (test_count.max(1) as f32);
        let gap = (avg_test_loss - avg_train_loss).abs();

        info!(
            "Epoch {:02}/{} | Train Loss: {:.4} | Test Loss: {:.4} | Test Acc: {:.2}% | Gap: {:.4}",
            epoch,
            epochs,
            avg_train_loss,
            avg_test_loss,
            test_acc * 100.0,
            gap
        );

        history.push(EpochMetric {
            epoch,
            train_loss: avg_train_loss,
            test_loss: avg_test_loss,
            test_accuracy: test_acc,
            generalization_gap: gap,
        });

        if avg_test_loss < best_test_loss && gap <= max_gap_threshold {
            best_test_loss = avg_test_loss;
            best_test_acc = test_acc;
            best_epoch = epoch;
            save_module_safetensors(&valid_model, &best_weights_path, "convnext_spectral")?;
        }

        if gap > max_gap_threshold {
            consecutive_wide_gap += 1;
            warn!(
                "Peringatan Gap Overfitting ({:.4} > batas {:.4}) pada epoch {}",
                gap, max_gap_threshold, epoch
            );
            if consecutive_wide_gap >= 3 {
                warn!("Early stopping dipicu untuk menjaga generalisasi model terbaik!");
                break;
            }
        } else {
            consecutive_wide_gap = 0;
        }
    }

    if !best_weights_path.exists() {
        save_module_safetensors(&model.valid(), &best_weights_path, "convnext_spectral")?;
    }

    let final_gap = history.last().map(|m| m.generalization_gap).unwrap_or(0.0);
    let is_well_generalized = final_gap <= max_gap_threshold;

    render_training_curve_html(
        &history,
        total_samples_used,
        train_count,
        test_count,
        best_epoch,
        max_gap_threshold,
        is_well_generalized,
        &chart_html_path,
    )?;

    Ok(TrainingReport {
        total_samples_used,
        train_samples_count: train_count,
        test_samples_count: test_count,
        best_epoch,
        best_test_loss,
        best_test_accuracy: best_test_acc,
        final_gap,
        is_well_generalized,
        best_weights_path,
        chart_html_path,
        history,
    })
}

#[allow(clippy::too_many_arguments)]
fn render_training_curve_html<P: AsRef<Path>>(
    history: &[EpochMetric],
    total_samples: usize,
    train_count: usize,
    test_count: usize,
    best_epoch: usize,
    max_gap_threshold: f32,
    is_well_generalized: bool,
    out_path: P,
) -> ArborResult<()> {
    let width = 820.0f32;
    let height = 360.0f32;
    let pad = 50.0f32;
    let plot_w = width - pad * 2.0;
    let plot_h = height - pad * 2.0;

    let max_loss = history
        .iter()
        .flat_map(|m| [m.train_loss, m.test_loss])
        .fold(0.5f32, f32::max)
        * 1.1;

    let n = history.len().max(1);
    let step_x = if n > 1 { plot_w / ((n - 1) as f32) } else { plot_w };

    let mut train_pts = String::new();
    let mut test_pts = String::new();
    let mut acc_pts = String::new();

    for (i, m) in history.iter().enumerate() {
        let x = pad + (i as f32) * step_x;
        let y_train = pad + plot_h * (1.0 - (m.train_loss / max_loss).clamp(0.0, 1.0));
        let y_test = pad + plot_h * (1.0 - (m.test_loss / max_loss).clamp(0.0, 1.0));
        let y_acc = pad + plot_h * (1.0 - m.test_accuracy.clamp(0.0, 1.0));

        train_pts.push_str(&format!("{:.1},{:.1} ", x, y_train));
        test_pts.push_str(&format!("{:.1},{:.1} ", x, y_test));
        acc_pts.push_str(&format!("{:.1},{:.1} ", x, y_acc));
    }

    let status_badge = if is_well_generalized {
        format!(
            "<span style='color:#16a34a;font-weight:bold;'>OPTIMAL / ANTI-OVERFIT (Gap Rapat &le; {:.3})</span>",
            max_gap_threshold
        )
    } else {
        format!(
            "<span style='color:#dc2626;font-weight:bold;'>PERINGATAN OVERFIT (Gap &gt; {:.3})</span>",
            max_gap_threshold
        )
    };

    let html = format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8">
<title>ArborSight-GeoAI — Kurva Evaluasi Training vs Test</title>
<style>
  body {{ font-family: system-ui, -apple-system, sans-serif; background: #0f172a; color: #f8fafc; padding: 24px; }}
  .card {{ max-width: 880px; margin: auto; background: #1e293b; border-radius: 12px; padding: 24px; box-shadow: 0 10px 25px rgba(0,0,0,0.4); }}
  h1 {{ margin-top: 0; font-size: 20px; color: #38bdf8; }}
  .meta {{ margin-bottom: 16px; font-size: 14px; color: #cbd5e1; line-height: 1.6; }}
  .legend {{ display: flex; gap: 20px; font-size: 13px; margin-bottom: 12px; }}
  .dot {{ display: inline-block; width: 12px; height: 12px; border-radius: 50%; margin-right: 6px; }}
</style>
</head>
<body>
<div class="card">
  <h1>ArborSight-GeoAI — Kurva Konvergensi Train (80%) vs Test (20%)</h1>
  <div class="meta">
    Total Dataset: <strong>{total_samples} sampel</strong> (Train: <strong>{train_count}</strong> | Test: <strong>{test_count}</strong>)<br>
    Best Checkpoint: <strong>Epoch #{best_epoch}</strong> | Status Generalisasi: {status_badge}
  </div>
  <div class="legend">
    <div><span class="dot" style="background:#38bdf8;"></span>Train Loss (80% Data + Augmentasi)</div>
    <div><span class="dot" style="background:#f97316;"></span>Test Loss (20% Data Ujian Murni)</div>
    <div><span class="dot" style="background:#22c55e;"></span>Test Accuracy (0% - 100%)</div>
  </div>
  <svg width="{width}" height="{height}" viewBox="0 0 {width} {height}" style="background:#0f172a;border-radius:8px;">
    <line x1="{pad}" y1="{pad}" x2="{pad}" y2="{y_bottom}" stroke="#475569" stroke-width="1.5"/>
    <line x1="{pad}" y1="{y_bottom}" x2="{x_right}" y2="{y_bottom}" stroke="#475569" stroke-width="1.5"/>
    <polyline fill="none" stroke="#38bdf8" stroke-width="3" points="{train_pts}"/>
    <polyline fill="none" stroke="#f97316" stroke-width="3" points="{test_pts}"/>
    <polyline fill="none" stroke="#22c55e" stroke-width="2.5" stroke-dasharray="6,4" points="{acc_pts}"/>
  </svg>
</div>
</body>
</html>"##,
        total_samples = total_samples,
        train_count = train_count,
        test_count = test_count,
        best_epoch = best_epoch,
        status_badge = status_badge,
        width = width,
        height = height,
        pad = pad,
        y_bottom = pad + plot_h,
        x_right = pad + plot_w,
        train_pts = train_pts.trim(),
        test_pts = test_pts.trim(),
        acc_pts = acc_pts.trim(),
    );

    fs::write(out_path.as_ref(), html)?;
    info!("Grafik evaluasi training vs test berhasil dibuat di {:?}", out_path.as_ref());
    Ok(())
}


