//! Document, Layer, Mask, and Undo/Redo model.

use crate::blend::BlendMode;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayerKind {
    Raster,
    Text,
    Empty,
}

#[derive(Debug, Clone)]
pub struct Layer {
    pub id: u64,
    pub name: String,
    pub kind: LayerKind,
    pub visible: bool,
    pub locked: bool,
    pub opacity: f32,
    pub blend_mode: BlendMode,
    /// RGBA8 premultiplied pixel buffer (width * height * 4)
    pub pixels: Vec<u8>,
    /// Optional 8-bit grayscale mask (width * height)
    pub mask: Option<Vec<u8>>,
}

impl Layer {
    pub fn new_empty(id: u64, name: impl Into<String>, width: u32, height: u32) -> Self {
        let len = (width as usize) * (height as usize) * 4;
        Self {
            id,
            name: name.into(),
            kind: LayerKind::Raster,
            visible: true,
            locked: false,
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            pixels: vec![0; len],
            mask: None,
        }
    }
}

pub struct Document {
    pub width: u32,
    pub height: u32,
    pub layers: Vec<Layer>,
    pub active_layer: usize,
    next_id: u64,
}

impl Document {
    pub fn new(width: u32, height: u32) -> Self {
        let base = Layer::new_empty(1, "Layer 1", width, height);
        Self {
            width,
            height,
            layers: vec![base],
            active_layer: 0,
            next_id: 2,
        }
    }

    pub fn add_layer(&mut self, name: impl Into<String>) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        let layer = Layer::new_empty(id, name, self.width, self.height);
        self.layers.push(layer);
        self.active_layer = self.layers.len() - 1;
        self.active_layer
    }

    /// Composite all visible layers into a flat RGBA8 buffer using Rayon.
    pub fn composite(&self) -> Vec<u8> {
        let pixel_count = (self.width as usize) * (self.height as usize);
        let mut out = vec![0u8; pixel_count * 4];

        out.par_chunks_mut(4).enumerate().for_each(|(idx, dst)| {
            let mut r = 0.0f32;
            let mut g = 0.0f32;
            let mut b = 0.0f32;
            let mut a = 0.0f32;

            let off = idx * 4;
            for layer in &self.layers {
                if !layer.visible || layer.opacity <= 0.0 {
                    continue;
                }
                let sr = layer.pixels[off] as f32 / 255.0;
                let sg = layer.pixels[off + 1] as f32 / 255.0;
                let sb = layer.pixels[off + 2] as f32 / 255.0;
                let mut sa = (layer.pixels[off + 3] as f32 / 255.0) * layer.opacity;
                if let Some(mask) = &layer.mask {
                    sa *= mask[idx] as f32 / 255.0;
                }
                if sa <= 0.0 {
                    continue;
                }

                let br = layer.blend_mode.blend_channel(r, sr);
                let bg = layer.blend_mode.blend_channel(g, sg);
                let bb = layer.blend_mode.blend_channel(b, sb);

                r = br * sa + r * (1.0 - sa);
                g = bg * sa + g * (1.0 - sa);
                b = bb * sa + b * (1.0 - sa);
                a = sa + a * (1.0 - sa);
            }

            dst[0] = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
            dst[1] = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
            dst[2] = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
            dst[3] = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
        });

        out
    }
}
