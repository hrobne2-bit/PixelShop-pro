//! Parallel image adjustments and filters (selection-mask-aware).

use crate::selection::SelectionMask;
use rayon::prelude::*;

#[derive(Debug, Clone, Copy)]
pub enum Adjustment {
    BrightnessContrast { brightness: f32, contrast: f32 },
    Saturation { amount: f32 },
    TemperatureTint { temperature: f32, tint: f32 },
    ColorBalance { shadows: [f32; 3], midtones: [f32; 3], highlights: [f32; 3] },
    ShadowHilite { shadows: f32, highlights: f32 },
    Levels { black: f32, gamma: f32, white: f32 },
    Colorize { r: f32, g: f32, b: f32, amount: f32 },
    ReplaceColor { target: [u8; 3], replacement: [u8; 3], tolerance: f32 },
    HdrLook { strength: f32 },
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
            Adjustment::TemperatureTint { temperature, tint } => {
                (
                    (r0 + temperature * 0.2).clamp(0.0, 1.0),
                    (g0 + tint * 0.2).clamp(0.0, 1.0),
                    (b0 - temperature * 0.2).clamp(0.0, 1.0),
                )
            }
            Adjustment::ColorBalance { shadows, midtones, highlights } => {
                let lum = 0.2126 * r0 + 0.7152 * g0 + 0.0722 * b0;
                let sw = (1.0 - lum * 2.0).max(0.0);
                let hw = (lum * 2.0 - 1.0).max(0.0);
                let mw = 1.0 - sw - hw;
                (
                    (r0 + shadows[0] * sw + midtones[0] * mw + highlights[0] * hw).clamp(0.0, 1.0),
                    (g0 + shadows[1] * sw + midtones[1] * mw + highlights[1] * hw).clamp(0.0, 1.0),
                    (b0 + shadows[2] * sw + midtones[2] * mw + highlights[2] * hw).clamp(0.0, 1.0),
                )
            }
            Adjustment::ShadowHilite { shadows, highlights } => {
                let lum = 0.2126 * r0 + 0.7152 * g0 + 0.0722 * b0;
                let s_boost = shadows * (1.0 - lum).powi(2) * 0.5;
                let h_boost = highlights * lum.powi(2) * 0.5;
                let delta = s_boost - h_boost;
                (
                    (r0 + delta).clamp(0.0, 1.0),
                    (g0 + delta).clamp(0.0, 1.0),
                    (b0 + delta).clamp(0.0, 1.0),
                )
            }
            Adjustment::Colorize { r, g, b, amount } => {
                let lum = 0.2126 * r0 + 0.7152 * g0 + 0.0722 * b0;
                let a = amount.clamp(0.0, 1.0);
                (
                    (r0 * (1.0 - a) + (lum * r) * a).clamp(0.0, 1.0),
                    (g0 * (1.0 - a) + (lum * g) * a).clamp(0.0, 1.0),
                    (b0 * (1.0 - a) + (lum * b) * a).clamp(0.0, 1.0),
                )
            }
            Adjustment::ReplaceColor { target, replacement, tolerance } => {
                let dr = r0 - target[0] as f32 / 255.0;
                let dg = g0 - target[1] as f32 / 255.0;
                let db = b0 - target[2] as f32 / 255.0;
                let dist = (dr * dr + dg * dg + db * db).sqrt();
                if dist <= tolerance {
                    (
                        replacement[0] as f32 / 255.0,
                        replacement[1] as f32 / 255.0,
                        replacement[2] as f32 / 255.0,
                    )
                } else {
                    (r0, g0, b0)
                }
            }
            Adjustment::HdrLook { strength } => {
                let s = strength.clamp(0.0, 2.0);
                let f = |v: f32| {
                    let c = (v - 0.5) * (1.0 + 0.6 * s) + 0.5;
                    c.clamp(0.0, 1.0)
                };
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
