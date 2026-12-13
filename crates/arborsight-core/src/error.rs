use thiserror::Error;

/// Tipe Result standar yang digunakan di seluruh ekosistem ArborSight.
pub type ArborResult<T> = Result<T, ArborError>;

/// Daftar error terpusat untuk mencegah crash tak terduga di lapangan.
#[derive(Error, Debug)]
pub enum ArborError {
    #[error("Konfigurasi tidak valid: {0}")]
    ConfigError(String),

    #[error("Gagal membaca/menulis file I/O: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Gagal memproses format JSON/TOML: {0}")]
    SerializationError(String),

    #[error("Error koneksi atau autentikasi Kaggle API: {0}")]
    KaggleApiError(String),

    #[error("Pelanggaran keamanan arsip/data (Zip-Slip atau Hash tidak cocok): {0}")]
    SecurityViolation(String),

    #[error("Error pemrosesan citra atau format GeoTIFF: {0}")]
    GeoTiffError(String),

    #[error("Error kalkulasi spasial atau proyeksi koordinat: {0}")]
    SpatialError(String),

    #[error("Error eksekusi model Deep Learning / Tensor: {0}")]
    ModelInferenceError(String),

    #[error("Batas memori aman terlampaui (maksimal {max_mb} MB): {context}")]
    MemoryGuardTriggered { max_mb: usize, context: String },

    #[error("Error kriptografi (Signing/Enkripsi): {0}")]
    CryptoError(String),
    #[error("Model error: {0}")]
    ModelError(String),
}


