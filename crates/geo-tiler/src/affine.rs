use arborsight_core::{ArborError, ArborResult, GeoPoint};
use serde::{Deserialize, Serialize};

/// Matriks transformasi Affine 6-parameter standar GDAL/GeoTIFF:
/// X_geo = origin_x + pixel_x * pixel_width + pixel_y * row_rotation
/// Y_geo = origin_y + pixel_x * col_rotation + pixel_y * pixel_height
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct GeoTransform {
    pub origin_x: f64,
    pub pixel_width: f64,
    pub row_rotation: f64,
    pub origin_y: f64,
    pub col_rotation: f64,
    /// Biasanya bernilai negatif karena sumbu Y citra ke bawah, sedangkan lintang/Northing ke atas.
    pub pixel_height: f64,
    /// Resolusi spasial dalam meter per piksel (misal: 0.05 m = 5 cm/piksel untuk drone).
    pub meters_per_pixel: f64,
}

impl GeoTransform {
    /// Membuat GeoTransform dari tag standar GeoTIFF: ModelTiepoint (33922) dan ModelPixelScale (33550).
    pub fn from_geotiff_tags(
        tiepoint: &[f64],
        pixel_scale: &[f64],
        meters_per_pixel: f64,
    ) -> ArborResult<Self> {
        if tiepoint.len() < 6 || pixel_scale.len() < 2 {
            return Err(ArborError::GeoTiffError(
                "Tag GeoTIFF ModelTiepoint atau ModelPixelScale tidak lengkap".into(),
            ));
        }

        let raster_x = tiepoint[0];
        let raster_y = tiepoint[1];
        let model_x = tiepoint[3];
        let model_y = tiepoint[4];

        let scale_x = pixel_scale[0];
        let scale_y = pixel_scale[1];

        let origin_x = model_x - raster_x * scale_x;
        let origin_y = model_y + raster_y * scale_y;

        Ok(Self {
            origin_x,
            pixel_width: scale_x,
            row_rotation: 0.0,
            origin_y,
            col_rotation: 0.0,
            pixel_height: -scale_y,
            meters_per_pixel,
        })
    }

    /// Fallback presisi skala meter untuk citra pengujian non-georeferenced (.png/.jpg).
    pub fn fallback_local_grid(meters_per_pixel: f64) -> Self {
        let deg_per_meter = 1.0 / 111_320.0;
        let deg_per_px = meters_per_pixel * deg_per_meter;
        Self {
            origin_x: 99.188800,
            pixel_width: deg_per_px,
            row_rotation: 0.0,
            origin_y: 2.967200,
            col_rotation: 0.0,
            pixel_height: -deg_per_px,
            meters_per_pixel,
        }
    }

    /// Mengonversi koordinat piksel (x, y) pada peta penuh menjadi koordinat geografis (GeoPoint).
    pub fn pixel_to_geo(&self, pixel_x: f64, pixel_y: f64) -> GeoPoint {
        let lon = self.origin_x + pixel_x * self.pixel_width + pixel_y * self.row_rotation;
        let lat = self.origin_y + pixel_x * self.col_rotation + pixel_y * self.pixel_height;
        GeoPoint { lon, lat }
    }

    /// Mengonversi koordinat geografis kembali ke posisi piksel (x, y).
    pub fn geo_to_pixel(&self, point: GeoPoint) -> ArborResult<(f64, f64)> {
        let det = self.pixel_width * self.pixel_height - self.row_rotation * self.col_rotation;
        if det.abs() < f64::EPSILON {
            return Err(ArborError::SpatialError(
                "Determinan matriks GeoTransform nol (tidak dapat diinvers)".into(),
            ));
        }

        let dx = point.lon - self.origin_x;
        let dy = point.lat - self.origin_y;

        let px = (self.pixel_height * dx - self.row_rotation * dy) / det;
        let py = (-self.col_rotation * dx + self.pixel_width * dy) / det;
        Ok((px, py))
    }

    /// Mengonversi ukuran radius/jarak dalam piksel menjadi meter di lapangan.
    pub fn pixels_to_meters(&self, pixels: f32) -> f32 {
        pixels * (self.meters_per_pixel as f32)
    }

    /// Menerapkan pergeseran koordinat rahasia (Geo-Obfuscation) untuk melindungi lokasi HGU.
    pub fn obfuscate_point(point: GeoPoint, offset_x: f64, offset_y: f64) -> GeoPoint {
        GeoPoint {
            lon: point.lon + offset_x,
            lat: point.lat + offset_y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pixel_geo_roundtrip() {
        let gt = GeoTransform::from_geotiff_tags(
            &[0.0, 0.0, 0.0, 98.6722, 3.5952, 0.0],
            &[0.000001, 0.000001, 0.0],
            0.10,
        )
        .unwrap();

        let geo = gt.pixel_to_geo(500.0, 250.0);
        let (px, py) = gt.geo_to_pixel(geo).unwrap();

        assert!((px - 500.0).abs() < 1e-6);
        assert!((py - 250.0).abs() < 1e-6);
    }
}
