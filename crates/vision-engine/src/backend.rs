use arborsight_core::RuntimeSecrets;
use burn::backend::wgpu::{Wgpu, WgpuDevice};
use burn::backend::Autodiff;
use tracing::info;

/// Backend standar untuk eksekusi inferensi berkecepatan tinggi di GPU.
pub type InferenceBackend = Wgpu<f32, i32>;

/// Backend dengan Autodiff (backpropagation) untuk melatih model langsung di Rust.
pub type TrainingBackend = Autodiff<InferenceBackend>;

/// Memilih device GPU terbaik secara eksplisit (memprioritaskan Discrete GPU NVIDIA RTX).
pub fn select_compute_device(secrets: &RuntimeSecrets) -> WgpuDevice {
    let pref = secrets.gpu_preference.to_uppercase();

    if pref.contains("NVIDIA") || pref.contains("RTX") || pref.contains("DISCRETE") {
        info!(
            "Mengunci akselerasi Deep Learning ke Discrete GPU (NVIDIA GeForce RTX) via WGPU"
        );
        // DiscreteGpu(0) memilih GPU diskrit pertama (NVIDIA RTX), melewati iGPU terintegrasi
        WgpuDevice::DiscreteGpu(0)
    } else if pref.contains("CPU") {
        info!("Menggunakan CPU sebagai fallback device komputasi");
        WgpuDevice::Cpu
    } else {
        info!("Menggunakan BestAvailable GPU device via WGPU");
        WgpuDevice::default()
    }
}
