pub mod backend;
pub mod models;
pub mod pipeline;
pub mod trainer;
pub mod weights;

pub use backend::{select_compute_device, InferenceBackend, TrainingBackend};
pub use models::{CenterNetCrownDetector, CenterNetOutput, ConvNeXtSpectralClassifier};
pub use pipeline::{ArborVisionPipeline, RawCrownDetection};
pub use trainer::{train_multimodal_classifier, EpochMetric, TrainingReport};
pub use weights::{load_module_safetensors, save_module_safetensors};
