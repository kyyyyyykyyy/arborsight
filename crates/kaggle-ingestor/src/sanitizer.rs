use arborsight_core::{ArborError, ArborResult};
use image::ImageReader;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufReader, Cursor, Read};
use std::path::{Component, Path, PathBuf};

/// Batas aman resolusi gambar agar sisa RAM laptop tetap terjaga.
const MAX_SAFE_IMAGE_WIDTH: u32 = 4096;
const MAX_SAFE_IMAGE_HEIGHT: u32 = 4096;
/// Batas maksimal ukuran satu file gambar terkompresi di dalam arsip (25 MB).
const MAX_SINGLE_ENTRY_BYTES: u64 = 25 * 1024 * 1024;

/// Memastikan path internal di dalam file ZIP aman dan tidak keluar dari folder tujuan (Anti Zip-Slip).
pub fn sanitize_archive_path(base_dir: &Path, entry_name: &str) -> ArborResult<PathBuf> {
    let entry_path = Path::new(entry_name);

    for component in entry_path.components() {
        match component {
            Component::Normal(_) => {}
            Component::CurDir => {}
            _ => {
                return Err(ArborError::SecurityViolation(format!(
                    "Path berbahaya terdeteksi dalam arsip (potensi Zip-Slip): {}",
                    entry_name
                )));
            }
        }
    }

    Ok(base_dir.join(entry_path))
}

/// Menghitung hash SHA-256 file secara streaming (hemat RAM, buffer hanya 64 KB).
pub fn compute_file_sha256<P: AsRef<Path>>(path: P) -> ArborResult<String> {
    let file = File::open(path.as_ref())?;
    let mut reader = BufReader::with_capacity(64 * 1024, file);
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];

    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    Ok(hex::encode(hasher.finalize()))
}

/// Memvalidasi header gambar dari memori sebelum didekode penuh (mencegah Decompression Bomb).
pub fn validate_image_bytes(bytes: &[u8], filename: &str) -> ArborResult<(u32, u32)> {
    if bytes.len() as u64 > MAX_SINGLE_ENTRY_BYTES {
        return Err(ArborError::SecurityViolation(format!(
            "Ukuran file '{}' melebihi batas aman 25 MB",
            filename
        )));
    }

    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| {
            ArborError::SecurityViolation(format!("Format gambar '{}' tidak dikenali: {}", filename, e))
        })?;

    let (width, height) = reader.into_dimensions().map_err(|e| {
        ArborError::SecurityViolation(format!("Header gambar '{}' korup: {}", filename, e))
    })?;

    if width == 0 || height == 0 {
        return Err(ArborError::SecurityViolation(format!(
            "Dimensi gambar '{}' tidak valid (0x0)",
            filename
        )));
    }

    if width > MAX_SAFE_IMAGE_WIDTH || height > MAX_SAFE_IMAGE_HEIGHT {
        return Err(ArborError::MemoryGuardTriggered {
            max_mb: 1200,
            context: format!(
                "Gambar '{}' beresolusi {}x{} melebihi batas aman {}x{}",
                filename, width, height, MAX_SAFE_IMAGE_WIDTH, MAX_SAFE_IMAGE_HEIGHT
            ),
        });
    }

    Ok((width, height))
}
