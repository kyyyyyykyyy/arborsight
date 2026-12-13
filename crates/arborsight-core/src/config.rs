use crate::error::{ArborError, ArborResult};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::Path;

fn default_max_generalization_gap() -> f32 {
    0.15
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstateConfig {
    pub name: String,
    pub commodity: String,
    pub target_sph: f64,
    pub planting_spacing_meters: f64,
    pub planting_pattern: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TilingConfig {
    pub tile_size: u32,
    pub overlap_ratio: f32,
    pub max_concurrent_tiles: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpectralConfig {
    pub healthy_min_index: f32,
    pub early_stress_min_index: f32,
    pub critical_max_index: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    pub architecture: String,
    pub input_resolution: u32,
    pub crop_resolution: u32,
    pub batch_size: usize,
    pub confidence_threshold: f32,
    pub nms_distance_meters: f32,
    #[serde(default = "default_max_generalization_gap")]
    pub max_generalization_gap: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub enable_ed25519_signing: bool,
    pub enable_chacha20_encryption: bool,
    pub coordinate_obfuscation_offset_x: f64,
    pub coordinate_obfuscation_offset_y: f64,
}

/// Konfigurasi utama yang dimuat dari file TOML.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub estate: EstateConfig,
    pub tiling: TilingConfig,
    pub spectral: SpectralConfig,
    pub model: ModelConfig,
    pub security: SecurityConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            estate: EstateConfig {
                name: "Kebun Sawit Nusantara".to_string(),
                commodity: "Elaeis guineensis".to_string(),
                target_sph: 143.0,
                planting_spacing_meters: 9.0,
                planting_pattern: "mata_lima".to_string(),
            },
            tiling: TilingConfig {
                tile_size: 512,
                overlap_ratio: 0.25,
                max_concurrent_tiles: 4,
            },
            spectral: SpectralConfig {
                healthy_min_index: 0.22,
                early_stress_min_index: 0.12,
                critical_max_index: 0.05,
            },
            model: ModelConfig {
                architecture: "convnext_nano_spectral".to_string(),
                input_resolution: 512,
                crop_resolution: 128,
                batch_size: 16,
                confidence_threshold: 0.45,
                nms_distance_meters: 4.5,
                max_generalization_gap: default_max_generalization_gap(),
            },
            security: SecurityConfig {
                enable_ed25519_signing: true,
                enable_chacha20_encryption: false,
                coordinate_obfuscation_offset_x: 0.1375,
                coordinate_obfuscation_offset_y: -0.0842,
            },
        }
    }
}

impl AppConfig {
    /// Memuat dan memvalidasi file konfigurasi TOML.
    pub fn from_file<P: AsRef<Path>>(path: P) -> ArborResult<Self> {
        let content = fs::read_to_string(path.as_ref()).map_err(|e| {
            ArborError::ConfigError(format!(
                "Gagal membaca file config {:?}: {}",
                path.as_ref(),
                e
            ))
        })?;

        let cfg: AppConfig = toml::from_str(&content)
            .map_err(|e| ArborError::ConfigError(format!("Format TOML tidak valid: {}", e)))?;

        cfg.validate()?;
        Ok(cfg)
    }

    /// Validasi batas aman agar sesuai kapasitas RAM & VRAM perangkat.
    pub fn validate(&self) -> ArborResult<()> {
        if !(0.0..0.5).contains(&self.tiling.overlap_ratio) {
            return Err(ArborError::ConfigError(
                "overlap_ratio harus berada di antara 0.0 dan 0.5".into(),
            ));
        }
        if self.model.batch_size == 0 || self.model.batch_size > 16 {
            return Err(ArborError::ConfigError(
                "batch_size harus antara 1 sampai 16 agar aman untuk RAM/VRAM".into(),
            ));
        }
        if self.estate.planting_spacing_meters <= 0.0 {
            return Err(ArborError::ConfigError(
                "planting_spacing_meters harus lebih besar dari 0".into(),
            ));
        }
        Ok(())
    }
}

/// Konfigurasi runtime yang dimuat secara aman dari .env (tidak disimpan ke repo).
#[derive(Debug, Clone)]
pub struct RuntimeSecrets {
    pub kaggle_api_token: Option<String>,
    pub kaggle_username: Option<String>,
    pub kaggle_key: Option<String>,
    pub gpu_preference: String,
    pub max_ram_mb: usize,
}

impl RuntimeSecrets {
    /// Memuat variabel lingkungan dari .env tanpa mengekspos nilai rahasia ke log.
    pub fn load_from_env() -> Self {
        let _ = dotenvy::dotenv();

        let kaggle_api_token = env::var("KAGGLE_API_TOKEN").ok().filter(|s| !s.is_empty());
        let kaggle_username = env::var("KAGGLE_USERNAME").ok().filter(|s| !s.is_empty());
        let kaggle_key = env::var("KAGGLE_KEY").ok().filter(|s| !s.is_empty());

        let gpu_preference = env::var("ARBORSIGHT_GPU_PREFERENCE")
            .unwrap_or_else(|_| "NVIDIA".to_string());

        let max_ram_mb = env::var("ARBORSIGHT_MAX_RAM_MB")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(1200);

        Self {
            kaggle_api_token,
            kaggle_username,
            kaggle_key,
            gpu_preference,
            max_ram_mb,
        }
    }
}
