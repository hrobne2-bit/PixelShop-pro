//! Brush engine with Smooth Draw stroke stabilization (DESIGN.md §13).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StrokePoint {
    pub x: f32,
    pub y: f32,
    pub pressure: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BrushConfig {
    pub size: f32,
    pub hardness: f32,
    pub opacity: f32,
    pub flow: f32,
    /// Smooth Draw stabilization factor in [0.0, 1.0] (0 = off, 1 = max smooth)
    pub smoothing: f32,
}

impl Default for BrushConfig {
    fn default() -> Self {
        Self {
            size: 24.0,
            hardness: 0.8,
            opacity: 1.0,
            flow: 1.0,
            smoothing: 0.35,
        }
    }
}

/// Real-time exponential moving average (EMA) stroke stabilizer for Smooth Draw.
#[derive(Debug, Clone)]
pub struct SmoothDrawFilter {
    smoothing: f32,
    last: Option<StrokePoint>,
}

impl SmoothDrawFilter {
    pub fn new(smoothing: f32) -> Self {
        Self {
            smoothing: smoothing.clamp(0.0, 0.98),
            last: None,
        }
    }

    pub fn reset(&mut self) {
        self.last = None;
    }

    pub fn push(&mut self, point: StrokePoint) -> StrokePoint {
        let Some(prev) = self.last else {
            self.last = Some(point);
            return point;
        };
        let alpha = 1.0 - self.smoothing;
        let filtered = StrokePoint {
            x: prev.x + alpha * (point.x - prev.x),
            y: prev.y + alpha * (point.y - prev.y),
            pressure: prev.pressure + alpha * (point.pressure - prev.pressure),
        };
        self.last = Some(filtered);
        filtered
    }
}

/// Paint a single anti-aliased, hardness-controlled circular dab onto an RGBA8 layer buffer.
pub fn paint_dab(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    cx: f32,
    cy: f32,
    radius: f32,
    hardness: f32,
    color: [u8; 4],
    mask: Option<&[u8]>,
) {
    if radius <= 0.0 || width == 0 || height == 0 {
        return;
    }
    let min_x = (cx - radius).floor().max(0.0) as u32;
    let max_x = (cx + radius).ceil().min((width - 1) as f32) as u32;
    let min_y = (cy - radius).floor().max(0.0) as u32;
    let max_y = (cy + radius).ceil().min((height - 1) as f32) as u32;

    let hard_r = radius * hardness.clamp(0.0, 0.99);
    let feather = (radius - hard_r).max(1.0);
    let src_a = color[3] as f32 / 255.0;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > radius {
                continue;
            }
            let falloff = if dist <= hard_r {
                1.0
            } else {
                1.0 - ((dist - hard_r) / feather).clamp(0.0, 1.0)
            };
            let idx = (y as usize) * (width as usize) + (x as usize);
            let mask_w = mask.map_or(1.0, |m| m[idx] as f32 / 255.0);
            let a = src_a * falloff * mask_w;
            if a <= 0.0 {
                continue;
            }
            let off = idx * 4;
            for c in 0..3 {
                let dst = pixels[off + c] as f32;
                let src = color[c] as f32;
                pixels[off + c] = (src * a + dst * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
            }
            let dst_a = pixels[off + 3] as f32 / 255.0;
            let out_a = a + dst_a * (1.0 - a);
            pixels[off + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paint_dab_draws_center_pixel() {
        let mut buf = vec![0u8; 16 * 16 * 4];
        paint_dab(&mut buf, 16, 16, 8.0, 8.0, 4.0, 1.0, [255, 0, 0, 255], None);
        let center = (8 * 16 + 8) * 4;
        assert_eq!(buf[center], 255);
        assert_eq!(buf[center + 3], 255);
    }
}
