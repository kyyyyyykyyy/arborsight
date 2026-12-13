use crate::affine::GeoTransform;
use arborsight_core::{ArborError, ArborResult, TileMetadata};
use image::{DynamicImage, GenericImageView, RgbImage};
use memmap2::Mmap;
use std::fs::File;
use std::io::Cursor;
use std::path::Path;
use tiff::decoder::{Decoder, DecodingResult};
use tiff::tags::Tag;
use tracing::{info, warn};

/// Tag standar GeoTIFF untuk koordinat referensi dan skala piksel.
const TAG_MODEL_PIXEL_SCALE: u16 = 33550;
const TAG_MODEL_TIEPOINT: u16 = 33922;

/// Potongan gambar RGB siap inferensi beserta metadata posisinya di peta penuh.
#[derive(Debug, Clone)]
pub struct ImageTile {
    pub meta: TileMetadata,
    /// Buffer piksel RGB terurut [R, G, B, ...] berukuran (tile_size * tile_size * 3).
    pub rgb_bytes: Vec<u8>,
}

/// Sumber citra peta yang di-map langsung dari SSD NVMe dengan penjaga batas RAM.
pub struct OrthoMapSource {
    pub width: u32,
    pub height: u32,
    pub transform: GeoTransform,
    image_data: RgbImage,
}

impl OrthoMapSource {
    /// Membuka file GeoTIFF (.tif/.tiff) atau citra uji (.png/.jpg) dengan validasi batas RAM.
    pub fn open<P: AsRef<Path>>(
        path: P,
        default_meters_per_pixel: f64,
        max_ram_mb: usize,
    ) -> ArborResult<Self> {
        let file = File::open(path.as_ref())?;
        // Safety: File hanya dibaca (read-only) selama pemrosesan berlangsung.
        let mmap = unsafe {
            Mmap::map(&file)
                .map_err(|e| ArborError::GeoTiffError(format!("Gagal memetakan file ke SSD: {}", e)))?
        };

        let ext = path
            .as_ref()
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        if ext == "tif" || ext == "tiff" {
            Self::decode_geotiff(&mmap, default_meters_per_pixel, max_ram_mb)
        } else {
            Self::decode_standard_image(&mmap, default_meters_per_pixel, max_ram_mb)
        }
    }

    fn decode_geotiff(
        mmap: &[u8],
        default_meters_per_pixel: f64,
        max_ram_mb: usize,
    ) -> ArborResult<Self> {
        let mut decoder = Decoder::new(Cursor::new(mmap))
            .map_err(|e| ArborError::GeoTiffError(format!("Header GeoTIFF tidak valid: {}", e)))?;

        let (width, height) = decoder
            .dimensions()
            .map_err(|e| ArborError::GeoTiffError(format!("Gagal membaca dimensi TIFF: {}", e)))?;

        Self::check_memory_budget(width, height, max_ram_mb)?;

        // Ekstrak tag geospasial (ModelTiepoint & ModelPixelScale) jika tersedia
        let tiepoint = decoder.get_tag_f64_vec(Tag::Unknown(TAG_MODEL_TIEPOINT)).ok();
        let pixel_scale = decoder.get_tag_f64_vec(Tag::Unknown(TAG_MODEL_PIXEL_SCALE)).ok();

        let transform = match (tiepoint, pixel_scale) {
            (Some(tp), Some(ps)) => {
                GeoTransform::from_geotiff_tags(&tp, &ps, default_meters_per_pixel)?
            }
            _ => {
                warn!("Tag GeoTIFF tidak ditemukan, menggunakan grid koordinat lokal.");
                GeoTransform::fallback_local_grid(default_meters_per_pixel)
            }
        };

        let decoded = decoder
            .read_image()
            .map_err(|e| ArborError::GeoTiffError(format!("Gagal mendekode piksel TIFF: {}", e)))?;

        let rgb_bytes = match decoded {
            DecodingResult::U8(data) => Self::normalize_channels_u8(data, width, height)?,
            DecodingResult::U16(data) => {
                let downscaled: Vec<u8> = data.into_iter().map(|v| (v >> 8) as u8).collect();
                Self::normalize_channels_u8(downscaled, width, height)?
            }
            _ => {
                return Err(ArborError::GeoTiffError(
                    "Tipe bit GeoTIFF belum didukung (gunakan 8-bit atau 16-bit)".into(),
                ));
            }
        };

        let image_data = RgbImage::from_raw(width, height, rgb_bytes).ok_or_else(|| {
            ArborError::GeoTiffError("Ukuran buffer RGB tidak cocok dengan dimensi citra".into())
        })?;

        info!(
            "GeoTIFF berhasil dimuat: {}x{} piksel ({:.2} MB RAM)",
            width,
            height,
            (width as f64 * height as f64 * 3.0) / (1024.0 * 1024.0)
        );

        Ok(Self {
            width,
            height,
            transform,
            image_data,
        })
    }

    fn decode_standard_image(
        mmap: &[u8],
        default_meters_per_pixel: f64,
        max_ram_mb: usize,
    ) -> ArborResult<Self> {
        let dyn_img = image::load_from_memory(mmap)
            .map_err(|e| ArborError::GeoTiffError(format!("Gagal membaca citra uji: {}", e)))?;

        let (width, height) = dyn_img.dimensions();
        Self::check_memory_budget(width, height, max_ram_mb)?;

        let image_data = dyn_img.to_rgb8();
        let transform = GeoTransform::fallback_local_grid(default_meters_per_pixel);

        Ok(Self {
            width,
            height,
            transform,
            image_data,
        })
    }

    fn check_memory_budget(width: u32, height: u32, max_ram_mb: usize) -> ArborResult<()> {
        let estimated_mb = (width as usize * height as usize * 3) / (1024 * 1024);
        if estimated_mb > max_ram_mb {
            return Err(ArborError::MemoryGuardTriggered {
                max_mb: max_ram_mb,
                context: format!(
                    "Citra {}x{} membutuhkan ~{} MB RAM, melebihi batas aman perangkat",
                    width, height, estimated_mb
                ),
            });
        }
        Ok(())
    }

    fn normalize_channels_u8(data: Vec<u8>, width: u32, height: u32) -> ArborResult<Vec<u8>> {
        let total_pixels = (width * height) as usize;
        if data.len() == total_pixels * 3 {
            Ok(data)
        } else if data.len() == total_pixels * 4 {
            // Buang channel Alpha (RGBA -> RGB)
            let mut rgb = Vec::with_capacity(total_pixels * 3);
            for chunk in data.chunks_exact(4) {
                rgb.extend_from_slice(&chunk[..3]);
            }
            Ok(rgb)
        } else if data.len() == total_pixels {
            // Grayscale -> RGB
            let mut rgb = Vec::with_capacity(total_pixels * 3);
            for &g in &data {
                rgb.extend_from_slice(&[g, g, g]);
            }
            Ok(rgb)
        } else {
            Err(ArborError::GeoTiffError(format!(
                "Jumlah channel piksel tidak didukung (total byte: {}, piksel: {})",
                data.len(),
                total_pixels
            )))
        }
    }

    /// Menghasilkan daftar koordinat grid Sliding-Window dengan overlap tanpa menyalin piksel.
    pub fn plan_tiles(&self, tile_size: u32, overlap_ratio: f32) -> Vec<TileMetadata> {
        let step = ((tile_size as f32) * (1.0 - overlap_ratio)).max(1.0) as u32;
        let mut tiles = Vec::new();
        let mut tile_id = 0u32;

        let mut y = 0u32;
        while y < self.height {
            let mut x = 0u32;
            while x < self.width {
                let w = (self.width - x).min(tile_size);
                let h = (self.height - y).min(tile_size);

                tiles.push(TileMetadata {
                    tile_id,
                    offset_x: x,
                    offset_y: y,
                    width: w,
                    height: h,
                });

                tile_id += 1;
                if x + tile_size >= self.width {
                    break;
                }
                x += step;
            }
            if y + tile_size >= self.height {
                break;
            }
            y += step;
        }

        tiles
    }

    /// Memotong satu tile gambar secara on-demand dan melakukan zero-padding jika di tepi peta.
    pub fn extract_tile(&self, meta: &TileMetadata, target_size: u32) -> ImageTile {
        let cropped = DynamicImage::ImageRgb8(self.image_data.clone())
            .crop_imm(meta.offset_x, meta.offset_y, meta.width, meta.height)
            .to_rgb8();

        let mut padded = RgbImage::new(target_size, target_size);
        image::imageops::overlay(&mut padded, &cropped, 0, 0);

        ImageTile {
            meta: meta.clone(),
            rgb_bytes: padded.into_raw(),
        }
    }
}
