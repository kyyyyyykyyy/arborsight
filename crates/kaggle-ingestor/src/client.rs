use crate::sanitizer::compute_file_sha256;
use arborsight_core::{ArborError, ArborResult, RuntimeSecrets};
use reqwest::Client;
use std::path::{Path, PathBuf};
use tokio::fs;
use tokio::io::AsyncWriteExt;
use tracing::info;

/// Client HTTP asinkron untuk menarik dataset Kaggle secara streaming & hemat RAM.
pub struct KaggleClient {
    http: Client,
    secrets: RuntimeSecrets,
}

impl KaggleClient {
    /// Membuat instance client baru dengan TLS modern (rustls).
    pub fn new(secrets: RuntimeSecrets) -> ArborResult<Self> {
        let http = Client::builder()
            .user_agent("ArborSight-GeoAI/0.1.0")
            .build()
            .map_err(|e| ArborError::KaggleApiError(format!("Gagal inisialisasi HTTP client: {}", e)))?;

        Ok(Self { http, secrets })
    }

    /// Mengunduh dataset (misal: "owner/dataset-slug") secara streaming ke folder tujuan.
    /// Mengembalikan tuple (Path file .zip, SHA-256 hash).
    pub async fn download_dataset<P: AsRef<Path>>(
        &self,
        dataset_slug: &str,
        output_dir: P,
    ) -> ArborResult<(PathBuf, String)> {
        let parts: Vec<&str> = dataset_slug.split('/').collect();
        if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
            return Err(ArborError::KaggleApiError(format!(
                "Format dataset '{}' tidak valid. Gunakan format 'owner/dataset-name'",
                dataset_slug
            )));
        }

        let url = format!(
            "https://www.kaggle.com/api/v1/datasets/download/{}/{}",
            parts[0], parts[1]
        );

        let mut request = self.http.get(&url);

        // Prioritaskan Bearer Token (KGAT_...), fallback ke Basic Auth klasik
        if let Some(ref token) = self.secrets.kaggle_api_token {
            request = request.bearer_auth(token);
        } else if let (Some(ref user), Some(ref key)) =
            (&self.secrets.kaggle_username, &self.secrets.kaggle_key)
        {
            request = request.basic_auth(user, Some(key));
        } else {
            return Err(ArborError::KaggleApiError(
                "Kredensial Kaggle tidak ditemukan di .env (isi KAGGLE_API_TOKEN)".into(),
            ));
        }

        info!("Menghubungi Kaggle API untuk dataset: {}", dataset_slug);
        let mut response = request
            .send()
            .await
            .map_err(|e| ArborError::KaggleApiError(format!("Koneksi gagal: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let err_body = response.text().await.unwrap_or_default();
            return Err(ArborError::KaggleApiError(format!(
                "Kaggle API menolak permintaan (HTTP {}): {}",
                status, err_body
            )));
        }

        fs::create_dir_all(output_dir.as_ref()).await?;
        let safe_filename = format!("{}_{}.zip", parts[0], parts[1]);
        let zip_path = output_dir.as_ref().join(&safe_filename);

        let mut file = fs::File::create(&zip_path).await?;
        let mut total_bytes: u64 = 0;

        // Streaming chunk demi chunk langsung ke SSD agar RAM tidak terbebani
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|e| ArborError::KaggleApiError(format!("Stream terputus: {}", e)))?
        {
            file.write_all(&chunk).await?;
            total_bytes += chunk.len() as u64;
        }
        file.flush().await?;

        let sha256 = compute_file_sha256(&zip_path)?;
        info!(
            "Unduhan selesai: {:?} ({:.2} MB) | SHA-256: {}",
            zip_path,
            total_bytes as f64 / (1024.0 * 1024.0),
            sha256
        );

        Ok((zip_path, sha256))
    }
}
