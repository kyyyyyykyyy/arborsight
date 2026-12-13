use arborsight_core::HealthStatus;
use burn::config::Config;
use burn::module::Module;
use burn::nn::conv::{Conv2d, Conv2dConfig};
use burn::nn::pool::{AdaptiveAvgPool2d, AdaptiveAvgPool2dConfig};
use burn::nn::{BatchNorm, BatchNormConfig, Dropout, DropoutConfig, Linear, LinearConfig, PaddingConfig2d};
use burn::tensor::activation::{gelu, relu, sigmoid, softmax};
use burn::tensor::backend::Backend;
use burn::tensor::{Tensor, TensorData};

/// Konfigurasi arsitektur ConvNeXt-Nano + Spectral Gate.
#[derive(Config, Debug)]
pub struct ConvNeXtFusionConfig {
    #[config(default = 32)]
    pub base_dim: usize,
    #[config(default = 4)]
    pub spectral_features: usize,
    #[config(default = 4)]
    pub num_classes: usize,
    #[config(default = 0.25)]
    pub dropout_prob: f64,
}

/// Blok modern ConvNeXt: Depthwise 7x7 -> Pointwise Expand (4x) -> GELU -> Pointwise Project + Residual.
#[derive(Module, Debug)]
pub struct ConvNeXtBlock<B: Backend> {
    dw_conv: Conv2d<B>,
    norm: BatchNorm<B, 2>,
    pw_expand: Conv2d<B>,
    pw_project: Conv2d<B>,
}

impl<B: Backend> ConvNeXtBlock<B> {
    pub fn new(dim: usize, device: &B::Device) -> Self {
        let dw_conv = Conv2dConfig::new([dim, dim], [7, 7])
            .with_padding(PaddingConfig2d::Explicit(3, 3))
            .with_groups(dim)
            .with_bias(false)
            .init(device);

        let norm = BatchNormConfig::new(dim).init(device);

        let pw_expand = Conv2dConfig::new([dim, dim * 4], [1, 1])
            .with_bias(true)
            .init(device);

        let pw_project = Conv2dConfig::new([dim * 4, dim], [1, 1])
            .with_bias(true)
            .init(device);

        Self {
            dw_conv,
            norm,
            pw_expand,
            pw_project,
        }
    }

    pub fn forward(&self, x: Tensor<B, 4>) -> Tensor<B, 4> {
        let residual = x.clone();
        let h = self.dw_conv.forward(x);
        let h = self.norm.forward(h);
        let h = gelu(self.pw_expand.forward(h));
        let h = self.pw_project.forward(h);
        residual + h
    }
}

/// Model Klasifikasi Kesehatan Tanaman Multimodal (Visual ConvNeXt-Nano + Spectral Gate).
#[derive(Module, Debug)]
pub struct ConvNeXtSpectralClassifier<B: Backend> {
    // Visual Stem & Stages
    stem: Conv2d<B>,
    stem_bn: BatchNorm<B, 2>,
    block1: ConvNeXtBlock<B>,
    downsample: Conv2d<B>,
    down_bn: BatchNorm<B, 2>,
    block2: ConvNeXtBlock<B>,
    global_pool: AdaptiveAvgPool2d,

    // Cabang Spectral Gate (mengubah 4 statistik indeks vegetasi menjadi bobot perhatian fitur)
    spectral_fc1: Linear<B>,
    spectral_gate: Linear<B>,

    // Classifier Head dengan Dropout untuk mencegah overfitting
    dropout: Dropout,
    head_fc: Linear<B>,
}

impl ConvNeXtFusionConfig {
    pub fn init<B: Backend>(&self, device: &B::Device) -> ConvNeXtSpectralClassifier<B> {
        let d1 = self.base_dim;
        let d2 = d1 * 2;

        // Patchify stem stride 4 (128x128 -> 32x32)
        let stem = Conv2dConfig::new([3, d1], [4, 4])
            .with_stride([4, 4])
            .with_bias(false)
            .init(device);
        let stem_bn = BatchNormConfig::new(d1).init(device);

        let block1 = ConvNeXtBlock::new(d1, device);

        // Downsample stage 2 (32x32 -> 16x16)
        let downsample = Conv2dConfig::new([d1, d2], [2, 2])
            .with_stride([2, 2])
            .with_bias(false)
            .init(device);
        let down_bn = BatchNormConfig::new(d2).init(device);

        let block2 = ConvNeXtBlock::new(d2, device);
        let global_pool = AdaptiveAvgPool2dConfig::new([1, 1]).init();

        // Cabang Spectral Gate: [Batch, 4] -> [Batch, d2]
        let spectral_fc1 = LinearConfig::new(self.spectral_features, d1).init(device);
        let spectral_gate = LinearConfig::new(d1, d2).init(device);

        let dropout = DropoutConfig::new(self.dropout_prob).init();
        let head_fc = LinearConfig::new(d2, self.num_classes).init(device);

        ConvNeXtSpectralClassifier {
            stem,
            stem_bn,
            block1,
            downsample,
            down_bn,
            block2,
            global_pool,
            spectral_fc1,
            spectral_gate,
            dropout,
            head_fc,
        }
    }
}

impl<B: Backend> ConvNeXtSpectralClassifier<B> {
    /// Forward pass multimodal:
    /// - `crown_crops`: Tensor [Batch, 3, 128, 128]
    /// - `spectral_vecs`: Tensor [Batch, 4]
    /// Mengembalikan logits [Batch, 4] untuk [Healthy, EarlyStress, PestOrFungus, DeadStanding].
    pub fn forward(&self, crown_crops: Tensor<B, 4>, spectral_vecs: Tensor<B, 2>) -> Tensor<B, 2> {
        let batch_size = crown_crops.dims()[0];

        // 1. Ekstraksi fitur visual ConvNeXt
        let v = gelu(self.stem_bn.forward(self.stem.forward(crown_crops)));
        let v = self.block1.forward(v);
        let v = gelu(self.down_bn.forward(self.downsample.forward(v)));
        let v = self.block2.forward(v);

        let pooled = self.global_pool.forward(v);
        let feat_dim = pooled.dims()[1];
        let visual_vec: Tensor<B, 2> = pooled.reshape([batch_size, feat_dim]);

        // 2. Hitung perhatian spektral (Gating mechanism 0.0..1.0)
        let s = relu(self.spectral_fc1.forward(spectral_vecs));
        let gate = sigmoid(self.spectral_gate.forward(s));

        // 3. Multimodal Gated Fusion: kalibrasi fitur visual dengan sinyal klorofil spektral
        let fused = visual_vec.clone() * gate + visual_vec * 0.5;
        let regularized = self.dropout.forward(fused);

        self.head_fc.forward(regularized)
    }

    /// Inferensi status kesehatan beserta skor probabilitas tertinggi.
    pub fn predict_status(
        &self,
        crown_crops: Tensor<B, 4>,
        spectral_vecs: Tensor<B, 2>,
    ) -> Vec<(HealthStatus, f32)> {
        let logits = self.forward(crown_crops, spectral_vecs);
        let probs = softmax(logits, 1);
        let data: TensorData = probs.into_data();

        let batch = data.shape[0];
        let classes = data.shape[1];
        let slice = data.as_slice::<f32>().unwrap_or(&[]);

        let mut results = Vec::with_capacity(batch);
        for b in 0..batch {
            let mut best_idx = 0usize;
            let mut best_prob = -1.0f32;
            for c in 0..classes {
                let p = slice[b * classes + c];
                if p > best_prob {
                    best_prob = p;
                    best_idx = c;
                }
            }

            let status = match best_idx {
                0 => HealthStatus::Healthy,
                1 => HealthStatus::EarlyStress,
                2 => HealthStatus::PestOrFungus,
                _ => HealthStatus::DeadStanding,
            };
            results.push((status, best_prob));
        }

        results
    }
}
