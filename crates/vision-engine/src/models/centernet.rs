use arborsight_core::PixelBBox;
use burn::config::Config;
use burn::module::Module;
use burn::nn::conv::{Conv2d, Conv2dConfig, ConvTranspose2d, ConvTranspose2dConfig};
use burn::nn::{BatchNorm, BatchNormConfig, PaddingConfig2d};
use burn::tensor::activation::{relu, sigmoid};
use burn::tensor::backend::Backend;
use burn::tensor::{Tensor, TensorData};

/// Konfigurasi hyperparameter untuk arsitektur CenterNet ringan.
#[derive(Config, Debug)]
pub struct CenterNetConfig {
    #[config(default = 32)]
    pub base_channels: usize,
    #[config(default = 4)]
    pub stride: usize,
}

/// Output mentah jaringan CenterNet:
/// - `heatmap`: Tensor [Batch, 1, H/4, W/4] probabilitas titik pusat tajuk pohon (0.0..1.0)
/// - `size_offset`: Tensor [Batch, 4, H/4, W/4] berisi [width, height, offset_x, offset_y]
#[derive(Debug, Clone)]
pub struct CenterNetOutput<B: Backend> {
    pub heatmap: Tensor<B, 4>,
    pub size_offset: Tensor<B, 4>,
}

/// Blok konvolusi + BatchNorm untuk mengekstrak fitur spasial tajuk pohon.
#[derive(Module, Debug)]
pub struct ConvBlock<B: Backend> {
    conv: Conv2d<B>,
    bn: BatchNorm<B, 2>,
}

impl<B: Backend> ConvBlock<B> {
    pub fn new(in_ch: usize, out_ch: usize, kernel: usize, stride: usize, device: &B::Device) -> Self {
        let pad = kernel / 2;
        let conv = Conv2dConfig::new([in_ch, out_ch], [kernel, kernel])
            .with_stride([stride, stride])
            .with_padding(PaddingConfig2d::Explicit(pad, pad))
            .with_bias(false)
            .init(device);
        let bn = BatchNormConfig::new(out_ch).init(device);
        Self { conv, bn }
    }

    pub fn forward(&self, x: Tensor<B, 4>) -> Tensor<B, 4> {
        relu(self.bn.forward(self.conv.forward(x)))
    }
}

/// Arsitektur Anchor-Free CenterNet untuk deteksi titik pusat & ukuran tajuk pohon.
#[derive(Module, Debug)]
pub struct CenterNetCrownDetector<B: Backend> {
    // Encoder: Downsample input 512x512 -> 64x64 dengan channel bertahap agar hemat VRAM
    stem: ConvBlock<B>,
    stage1: ConvBlock<B>,
    stage2: ConvBlock<B>,
    stage3: ConvBlock<B>,
    // Decoder: Upsample kembali ke resolusi 128x128 (stride 4) untuk lokalisasi presisi
    up1: ConvTranspose2d<B>,
    up_bn: BatchNorm<B, 2>,
    refine: ConvBlock<B>,
    // Dual Prediction Heads
    heatmap_head: Conv2d<B>,
    size_offset_head: Conv2d<B>,
}

impl CenterNetConfig {
    pub fn init<B: Backend>(&self, device: &B::Device) -> CenterNetCrownDetector<B> {
        let c = self.base_channels;

        let stem = ConvBlock::new(3, c, 3, 2, device); // /2
        let stage1 = ConvBlock::new(c, c * 2, 3, 2, device); // /4
        let stage2 = ConvBlock::new(c * 2, c * 4, 3, 2, device); // /8
        let stage3 = ConvBlock::new(c * 4, c * 4, 3, 1, device); // /8 refine

        // Transposed Conv kernel=4, stride=2, pad=1 menggandakan dimensi spasial (/8 -> /4)
        let up1 = ConvTranspose2dConfig::new([c * 4, c * 2], [4, 4])
            .with_stride([2, 2])
            .with_padding([1, 1])
            .with_bias(false)
            .init(device);
        let up_bn = BatchNormConfig::new(c * 2).init(device);
        let refine = ConvBlock::new(c * 2, c, 3, 1, device);

        let heatmap_head = Conv2dConfig::new([c, 1], [1, 1]).init(device);
        let size_offset_head = Conv2dConfig::new([c, 4], [1, 1]).init(device);

        CenterNetCrownDetector {
            stem,
            stage1,
            stage2,
            stage3,
            up1,
            up_bn,
            refine,
            heatmap_head,
            size_offset_head,
        }
    }
}

impl<B: Backend> CenterNetCrownDetector<B> {
    /// Forward pass: memetakan tensor gambar [B, 3, H, W] menjadi heatmap & ukuran tajuk.
    pub fn forward(&self, images: Tensor<B, 4>) -> CenterNetOutput<B> {
        let x1 = self.stem.forward(images);
        let x2 = self.stage1.forward(x1);
        let x3 = self.stage2.forward(x2);
        let x4 = self.stage3.forward(x3);

        let u1 = relu(self.up_bn.forward(self.up1.forward(x4)));
        let feat = self.refine.forward(u1);

        let heatmap = sigmoid(self.heatmap_head.forward(feat.clone()));
        let size_offset = relu(self.size_offset_head.forward(feat));

        CenterNetOutput {
            heatmap,
            size_offset,
        }
    }

    /// Mengekstrak titik puncak lokal (3x3 local maxima) dari heatmap menjadi daftar Bounding Box.
    pub fn decode_peaks(
        output: &CenterNetOutput<B>,
        confidence_threshold: f32,
        stride: f32,
    ) -> Vec<Vec<(PixelBBox, f32)>> {
        let hm_data: TensorData = output.heatmap.clone().into_data();
        let so_data: TensorData = output.size_offset.clone().into_data();

        let shape = &hm_data.shape;
        let batch_size = shape[0];
        let h = shape[2];
        let w = shape[3];

        let hm_slice = hm_data.as_slice::<f32>().unwrap_or(&[]);
        let so_slice = so_data.as_slice::<f32>().unwrap_or(&[]);

        let mut batch_detections = Vec::with_capacity(batch_size);
        let hw = h * w;

        for b in 0..batch_size {
            let mut detections = Vec::new();
            let hm_offset = b * hw;
            let so_offset = b * 4 * hw;

            for y in 1..(h.saturating_sub(1)) {
                for x in 1..(w.saturating_sub(1)) {
                    let idx = hm_offset + y * w + x;
                    let score = hm_slice[idx];

                    if score < confidence_threshold {
                        continue;
                    }

                    // Cek apakah piksel ini adalah puncak tertinggi di lingkungan 3x3
                    let mut is_peak = true;
                    'neighbor: for dy in -1isize..=1 {
                        for dx in -1isize..=1 {
                            if dy == 0 && dx == 0 {
                                continue;
                            }
                            let ny = (y as isize + dy) as usize;
                            let nx = (x as isize + dx) as usize;
                            if hm_slice[hm_offset + ny * w + nx] > score {
                                is_peak = false;
                                break 'neighbor;
                            }
                        }
                    }

                    if is_peak {
                        let cell = y * w + x;
                        let box_w = so_slice[so_offset + cell].max(8.0);
                        let box_h = so_slice[so_offset + hw + cell].max(8.0);
                        let off_x = so_slice[so_offset + 2 * hw + cell].min(1.0);
                        let off_y = so_slice[so_offset + 3 * hw + cell].min(1.0);

                        let cx = (x as f32 + off_x) * stride;
                        let cy = (y as f32 + off_y) * stride;

                        let bbox = PixelBBox {
                            x_min: (cx - box_w * 0.5).max(0.0),
                            y_min: (cy - box_h * 0.5).max(0.0),
                            x_max: cx + box_w * 0.5,
                            y_max: cy + box_h * 0.5,
                        };
                        detections.push((bbox, score));
                    }
                }
            }
            batch_detections.push(detections);
        }

        batch_detections
    }
}
