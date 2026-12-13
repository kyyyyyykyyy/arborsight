use arborsight_core::config::AppConfig;
use arborsight_core::{ArborError, ArborResult, DetectedTree, HealthStatus, RuntimeSecrets};
use chrono::Utc;
use clap::{Parser, Subcommand};
use geo_exporter::{
    export_block_summary_json, export_field_tasks_csv, export_interactive_web_map,
    export_plantation_geojson,
};
use geo_tiler::{GeoTransform, OrthoMapSource};
use kaggle_ingestor::{ingest_kaggle_dataset, pack_zip_to_parquet};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use spatial_analytics::{analyze_block_planting, detect_outbreak_hotspots};
use std::path::PathBuf;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;
use uuid::Uuid;
use vision_engine::{
    select_compute_device, train_multimodal_classifier, ArborVisionPipeline,
};

#[derive(Parser)]
#[command(
    name = "arborsight",
    version,
    about = "ArborSight-GeoAI: Mesin Penginderaan Jauh & Kecerdasan Buatan Spasial Perkebunan (Pure Rust)"
)]
struct Cli {
    /// Jalur ke file konfigurasi arborsight.toml
    #[arg(short, long, default_value = "arborsight.toml")]
    config: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Mengunduh dataset dari Kaggle (atau mengemas arsip ZIP lokal) ke format Apache Parquet siap latih
    Ingest {
        /// Slug dataset Kaggle (contoh: owner/nama-dataset)
        #[arg(short, long)]
        dataset: Option<String>,

        /// Jalur opsional jika sudah memiliki file .zip dataset secara lokal
        #[arg(short, long)]
        zip: Option<PathBuf>,

        /// Direktori penyimpanan arsip mentah
        #[arg(long, default_value = "data/raw")]
        raw_dir: PathBuf,

        /// Direktori penyimpanan dataset Parquet terproses
        #[arg(long, default_value = "data/processed")]
        processed_dir: PathBuf,

        /// Resolusi target crop gambar (piksel)
        #[arg(long, default_value_t = 128)]
        resolution: u32,
    },

    /// Melatih model klasifikasi kesehatan multimodal (ConvNeXt-Nano + Spectral Gate) dari dataset Parquet
    Train {
        /// Jalur file dataset Apache Parquet (.parquet)
        #[arg(short, long)]
        dataset: PathBuf,

        /// Direktori output untuk bobot Safetensors dan grafik kurva evaluasi HTML
        #[arg(short, long, default_value = "outputs/training")]
        output_dir: PathBuf,

        /// Jumlah maksimal sampel dataset yang dimuat (dibagi 80% Train / 20% Test)
        #[arg(long, default_value_t = 15_000)]
        max_samples: usize,

        /// Jumlah epoch pelatihan
        #[arg(short, long, default_value_t = 15)]
        epochs: usize,

        /// Ukuran batch (disesuaikan agar ramah VRAM GPU RTX)
        #[arg(short, long, default_value_t = 32)]
        batch_size: usize,

        /// Learning rate optimizer AdamW
        #[arg(short, long, default_value_t = 0.001)]
        lr: f64,
    },

    /// Menganalisis citra orthomosaic drone (GeoTIFF/PNG/JPG) secara streaming per tile
    Analyze {
        /// Jalur citra peta orthomosaic
        #[arg(short, long)]
        image: PathBuf,

        /// Identitas blok kebun (contoh: BLOK-A01)
        #[arg(short, long, default_value = "BLOK-A01")]
        block_id: String,

        /// Direktori output untuk GeoJSON, CSV mandor, ringkasan JSON, dan peta web HTML
        #[arg(short, long, default_value = "outputs/analysis")]
        output_dir: PathBuf,

        /// Jalur opsional bobot CenterNet (.safetensors)
        #[arg(long)]
        detector_weights: Option<PathBuf>,

        /// Jalur opsional bobot ConvNeXt-Spectral (.safetensors)
        #[arg(long)]
        classifier_weights: Option<PathBuf>,

        /// Samarkan koordinat HGU asli pada GeoJSON ekspor
        #[arg(long, default_value_t = false)]
        obfuscate: bool,
    },

    /// Menjalankan simulasi end-to-end blok kebun sawit (Mata Lima + Wabah + Peta Web)
    Demo {
        /// Direktori output hasil simulasi
        #[arg(short, long, default_value = "outputs/demo_blok_a01")]
        output_dir: PathBuf,
    },
}

fn main() -> ArborResult<()> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .with_target(false)
        .finish();
    let _ = tracing::subscriber::set_global_default(subscriber);

    let cli = Cli::parse();
    let cfg = if cli.config.exists() {
        AppConfig::from_file(&cli.config)?
    } else {
        AppConfig::default()
    };
    let secrets = RuntimeSecrets::load_from_env();

    match cli.command {
        Commands::Ingest {
            dataset,
            zip,
            raw_dir,
            processed_dir,
            resolution,
        } => {
            let (parquet_path, manifest) = if let Some(zip_path) = zip {
                let slug = dataset.unwrap_or_else(|| "local-dataset".to_string());
                info!("Mengemas arsip lokal {:?} ke format Parquet...", zip_path);
                pack_zip_to_parquet(
                    &zip_path,
                    &processed_dir,
                    &slug,
                    "local-zip",
                    resolution,
                )?
            } else if let Some(slug) = dataset {
                info!("Menarik dataset '{}' dari Kaggle API...", slug);
                let rt = tokio::runtime::Runtime::new().map_err(ArborError::IoError)?;
                rt.block_on(ingest_kaggle_dataset(
                    &slug,
                    &raw_dir,
                    &processed_dir,
                    resolution,
                    secrets,
                ))?
            } else {
                return Err(ArborError::ConfigError(
                    "Sertakan --dataset <owner/slug> atau --zip <jalur_file.zip>".into(),
                ));
            };

            info!("==========================================");
            info!("INGESTI DATASET PARQUET SELESAI!");
            info!("File Parquet : {:?}", parquet_path);
            info!("Manifest     : {:?}", manifest);
            info!("==========================================");
        }

        Commands::Train {
            dataset,
            output_dir,
            max_samples,
            epochs,
            batch_size,
            lr,
        } => {
            let device = select_compute_device(&secrets);
            let report = train_multimodal_classifier(
                &dataset,
                &output_dir,
                &cfg.spectral,
                max_samples,
                epochs,
                batch_size,
                lr,
                cfg.model.max_generalization_gap,
                &device,
            )?;

            info!("==========================================");
            info!("PELATIHAN & PENGUJIAN 80/20 SELESAI!");
            info!(
                "Total Data        : {} ({} Train | {} Test)",
                report.total_samples_used, report.train_samples_count, report.test_samples_count
            );
            info!("Best Epoch        : #{}", report.best_epoch);
            info!("Best Test Loss    : {:.4}", report.best_test_loss);
            info!("Best Test Accuracy: {:.2}%", report.best_test_accuracy * 100.0);
            info!("Final Gen. Gap    : {:.4}", report.final_gap);
            info!("Bobot Safetensors : {:?}", report.best_weights_path);
            info!("Grafik Evaluasi   : {:?}", report.chart_html_path);
            info!("==========================================");
        }

        Commands::Analyze {
            image,
            block_id,
            output_dir,
            detector_weights,
            classifier_weights,
            obfuscate,
        } => {
            let device = select_compute_device(&secrets);
            let pipeline = ArborVisionPipeline::new(
                detector_weights.as_deref(),
                classifier_weights.as_deref(),
                device,
            )?;

            let map_source = OrthoMapSource::open(&image, 0.10, secrets.max_ram_mb)?;

            let planned_tiles =
                map_source.plan_tiles(cfg.tiling.tile_size, cfg.tiling.overlap_ratio);
            info!(
                "Memulai pemrosesan streaming {} tile untuk blok '{}'...",
                planned_tiles.len(),
                block_id
            );

            let mut raw_detections = Vec::new();
            for meta in planned_tiles {
                let tile = map_source.extract_tile(&meta, cfg.tiling.tile_size);
                let mut dets = pipeline.process_tile(
                    &tile.meta,
                    &tile.rgb_bytes,
                    cfg.tiling.tile_size,
                    &cfg.model,
                    &cfg.spectral,
                )?;
                raw_detections.append(&mut dets);
            }

            let min_dist_px = (cfg.estate.planting_spacing_meters
                / map_source.transform.meters_per_pixel) as f32
                * 0.45;
            let unique_dets =
                ArborVisionPipeline::deduplicate_detections(raw_detections, min_dist_px.max(12.0));

            let mut detected_trees = Vec::with_capacity(unique_dets.len());
            for det in &unique_dets {
                let (cx, cy) = det.global_bbox.center();
                let geo_loc = map_source.transform.pixel_to_geo(cx as f64, cy as f64);
                let bbox_w = (det.global_bbox.x_max - det.global_bbox.x_min).max(1.0);
                let radius_m =
                    ((bbox_w * 0.5) as f64 * map_source.transform.meters_per_pixel) as f32;

                detected_trees.push(ArborVisionPipeline::build_detected_tree(
                    &block_id,
                    geo_loc,
                    radius_m.max(1.5),
                    det,
                ));
            }

            run_spatial_and_export(
                &block_id,
                map_source.width,
                map_source.height,
                &map_source.transform,
                &cfg,
                &detected_trees,
                &output_dir,
                obfuscate,
            )?;
        }

        Commands::Demo { output_dir } => {
            info!("Menjalankan simulasi lengkap ArborSight-GeoAI (Pola Tanam Mata Lima)...");
            let width_px = 2000u32;
            let height_px = 2000u32;
            let transform = GeoTransform::from_geotiff_tags(
                &[0.0, 0.0, 0.0, 99.188800, 2.967200, 0.0],
                &[9.0e-7, 9.0e-7, 0.0],
                0.10,
            )
            .unwrap_or_else(|_| GeoTransform::fallback_local_grid(0.10));

            let mut rng = StdRng::seed_from_u64(42);
            let spacing_px = cfg.estate.planting_spacing_meters / transform.meters_per_pixel;
            let row_step_px = spacing_px * 0.866_025_4;
            let margin_px = spacing_px * 0.5;

            let mut simulated_trees = Vec::new();
            let mut row = 0usize;
            let mut y = margin_px;

            while y < (height_px as f64 - margin_px) {
                let x_off = if row % 2 == 1 { spacing_px * 0.5 } else { 0.0 };
                let mut x = margin_px + x_off;

                while x < (width_px as f64 - margin_px) {
                    let roll: f32 = rng.gen();
                    if roll > 0.08 {
                        let jitter_x: f64 = rng.gen_range(-4.5..4.5);
                        let jitter_y: f64 = rng.gen_range(-4.5..4.5);
                        let loc = transform.pixel_to_geo(x + jitter_x, y + jitter_y);

                        let in_outbreak_zone = x > 1300.0 && y > 1300.0;
                        let (status, spectral_idx) = if in_outbreak_zone && roll < 0.65 {
                            if roll < 0.25 {
                                (HealthStatus::DeadStanding, 0.01)
                            } else {
                                (HealthStatus::PestOrFungus, 0.06)
                            }
                        } else if roll < 0.18 {
                            (HealthStatus::EarlyStress, 0.16)
                        } else {
                            (HealthStatus::Healthy, rng.gen_range(0.28..0.44))
                        };

                        simulated_trees.push(DetectedTree {
                            tree_id: Uuid::new_v4(),
                            block_id: "BLOK-DEMO-A01".to_string(),
                            location: loc,
                            crown_radius_meters: rng.gen_range(3.6..4.5),
                            confidence: rng.gen_range(0.84..0.99),
                            spectral_index: spectral_idx,
                            status,
                            detected_at: Utc::now(),
                        });
                    }
                    x += spacing_px;
                }
                y += row_step_px;
                row += 1;
            }

            run_spatial_and_export(
                "BLOK-DEMO-A01",
                width_px,
                height_px,
                &transform,
                &cfg,
                &simulated_trees,
                &output_dir,
                false,
            )?;
        }
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run_spatial_and_export(
    block_id: &str,
    width_px: u32,
    height_px: u32,
    transform: &GeoTransform,
    cfg: &AppConfig,
    trees: &[DetectedTree],
    output_dir: &PathBuf,
    obfuscate: bool,
) -> ArborResult<()> {
    let (summary, empty_spots) = analyze_block_planting(
        block_id,
        width_px,
        height_px,
        transform,
        &cfg.estate,
        trees,
    );

    let hotspots = detect_outbreak_hotspots(trees, 4);

    let geojson_path = output_dir.join("plantation_census.geojson");
    let csv_path = output_dir.join("field_tasks_mandor.csv");
    let summary_path = output_dir.join("block_summary.json");
    let map_html_path = output_dir.join("plantation_map.html");

    export_plantation_geojson(
        &geojson_path,
        trees,
        &empty_spots,
        &hotspots,
        Some(transform),
        obfuscate,
    )?;
    export_field_tasks_csv(&csv_path, trees, &empty_spots)?;
    export_block_summary_json(&summary_path, &summary)?;
    export_interactive_web_map(&map_html_path, &summary, trees, &empty_spots, &hotspots)?;

    info!("==========================================");
    info!("ANALISIS SPASIAL & EKSPOR SELESAI!");
    info!("Blok Kebun        : {}", summary.block_id);
    info!("Luas Area         : {:.2} Ha", summary.area_hectares);
    info!("Pohon Hidup       : {} pokok", summary.total_live_trees);
    info!(
        "SPH Aktual/Target : {:.1} / {:.1} pokok/Ha",
        summary.actual_sph, summary.target_sph
    );
    info!("Titik Sisip Bibit : {} titik kosong", empty_spots.len());
    info!("Episentrum Wabah  : {} zona hotspot", hotspots.len());
    info!("GeoJSON (QGIS)    : {:?}", geojson_path);
    info!("Laporan Mandor    : {:?}", csv_path);
    info!("Peta Web          : {:?}", map_html_path);
    info!("==========================================");

    Ok(())
}
