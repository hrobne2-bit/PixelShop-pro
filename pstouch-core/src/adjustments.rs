//! Parallel image adjustments and filters (selection-mask-aware).

use crate::selection::SelectionMask;
use rayon::prelude::*;

#[derive(Debug, Clone, Copy)]
pub enum Adjustment {
    BrightnessContrast { brightness: f32, contrast: f32 },
    Saturation { amount: f32 },
    Levels { black: f32, gamma: f32, white: f32 },
    Threshold { level: u8 },
    Posterize { levels: u8 },
    Invert,
}

pub fn apply_adjustment(pixels: &mut [u8], mask: Option<&SelectionMask>, adj: Adjustment) {
    let mask_slice = mask.filter(|m| m.active).map(|m| m.mask.as_slice());

    pixels.par_chunks_mut(4).enumerate().for_each(|(idx, px)| {
        let weight = match mask_slice {
            Some(m) => m[idx] as f32 / 255.0,
            None => 1.0,
        };
        if weight <= 0.0 {
            return;
        }

        let r0 = px[0] as f32 / 255.0;
        let g0 = px[1] as f32 / 255.0;
        let b0 = px[2] as f32 / 255.0;

        let (r1, g1, b1) = match adj {
            Adjustment::BrightnessContrast { brightness, contrast } => {
                let c = (1.0 + contrast).max(0.0);
                let f = |v: f32| (((v - 0.5) * c + 0.5) + brightness).clamp(0.0, 1.0);
                (f(r0), f(g0), f(b0))
            }
            Adjustment::Saturation { amount } => {
                let lum = 0.2126 * r0 + 0.7152 * g0 + 0.0722 * b0;
                let s = (1.0 + amount).max(0.0);
                let f = |v: f32| (lum + (v - lum) * s).clamp(0.0, 1.0);
                (f(r0), f(g0), f(b0))
            }
            Adjustment::Levels { black, gamma, white } => {
                let range = (white - black).max(0.001);
                let inv_gamma = 1.0 / gamma.max(0.01);
                let f = |v: f32| ((v - black) / range).clamp(0.0, 1.0).powf(inv_gamma);
                (f(r0), f(g0), f(b0))
            }
            Adjustment::Threshold { level } => {
                let lum = (0.2126 * r0 + 0.7152 * g0 + 0.0722 * b0) * 255.0;
                let v = if lum >= level as f32 { 1.0 } else { 0.0 };
                (v, v, v)
            }
            Adjustment::Posterize { levels } => {
                let lv = (levels.max(2) - 1) as f32;
                let f = |v: f32| (v * lv).round() / lv;
                (f(r0), f(g0), f(b0))
            }
            Adjustment::Invert => (1.0 - r0, 1.0 - g0, 1.0 - b0),
        };

        px[0] = ((r0 + (r1 - r0) * weight) * 255.0).round() as u8;
        px[1] = ((g0 + (g1 - g0) * weight) * 255.0).round() as u8;
        px[2] = ((b0 + (b1 - b0) * weight) * 255.0).round() as u8;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invert_works() {
        let mut px = vec![10, 20, 30, 255];
        apply_adjustment(&mut px, None, Adjustment::Invert);
        assert_eq!(px, vec![245, 235, 225, 255]);
    }
}
