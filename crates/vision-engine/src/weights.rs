use arborsight_core::{ArborError, ArborResult};
use burn::module::Module;
use burn::record::{BinBytesRecorder, FullPrecisionSettings, Recorder};
use burn::tensor::backend::Backend;
use safetensors::tensor::{Dtype, SafeTensors, TensorView};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use tracing::info;

/// Menyimpan modul Burn ke dalam kontainer Safetensors yang aman dan terverifikasi.
pub fn save_module_safetensors<B: Backend, M: Module<B>, P: AsRef<Path>>(
    module: &M,
    path: P,
    model_name: &str,
) -> ArborResult<()> {
    let recorder = BinBytesRecorder::<FullPrecisionSettings>::default();
    let raw_bytes = recorder
        .record(module.clone().into_record(), ())
        .map_err(|e| ArborError::ModelError(format!("Gagal serialisasi bobot {}: {}", model_name, e)))?;

    let tensor_view = TensorView::new(Dtype::U8, vec![raw_bytes.len()], &raw_bytes)
        .map_err(|e| ArborError::ModelError(format!("Gagal membuat TensorView: {}", e)))?;

    let mut tensors = HashMap::new();
    tensors.insert("burn_record_bytes".to_string(), tensor_view);

    let mut metadata = HashMap::new();
    metadata.insert("framework".to_string(), "arborsight-burn".to_string());
    metadata.insert("model_name".to_string(), model_name.to_string());

    let serialized = safetensors::serialize(&tensors, &Some(metadata))
        .map_err(|e| ArborError::ModelError(format!("Gagal mengemas Safetensors: {}", e)))?;

    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path.as_ref(), serialized)?;

    info!("Bobot model '{}' berhasil disimpan ke {:?}", model_name, path.as_ref());
    Ok(())
}

/// Memuat bobot modul Burn dari file Safetensors dengan validasi integritas header.
pub fn load_module_safetensors<B: Backend, M: Module<B>, P: AsRef<Path>>(
    module: M,
    path: P,
    device: &B::Device,
) -> ArborResult<M> {
    let file_bytes = fs::read(path.as_ref()).map_err(|e| {
        ArborError::ModelError(format!("File bobot {:?} tidak ditemukan: {}", path.as_ref(), e))
    })?;

    let st = SafeTensors::deserialize(&file_bytes)
        .map_err(|e| ArborError::SecurityViolation(format!("Header Safetensors tidak valid/korup: {}", e)))?;

    let view = st
        .tensor("burn_record_bytes")
        .map_err(|e| ArborError::ModelError(format!("Tensor bobot utama tidak ditemukan: {}", e)))?;

    let recorder = BinBytesRecorder::<FullPrecisionSettings>::default();
    let record = recorder
        .load(view.data().to_vec(), device)
        .map_err(|e| ArborError::ModelError(format!("Gagal memulihkan record model: {}", e)))?;

    info!("Bobot Safetensors berhasil dimuat dari {:?}", path.as_ref());
    Ok(module.load_record(record))
}
