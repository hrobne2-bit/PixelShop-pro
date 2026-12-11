//! OKLCH <-> Linear sRGB <-> sRGB8 color conversions (DESIGN.md §2).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Oklch {
    /// Lightness in [0.0, 1.0]
    pub l: f32,
    /// Chroma >= 0.0
    pub c: f32,
    /// Hue in degrees [0.0, 360.0)
    pub h: f32,
    /// Alpha in [0.0, 1.0]
    pub alpha: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RgbaF32 {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Oklch {
    pub const fn new(l: f32, c: f32, h: f32) -> Self {
        Self { l, c, h, alpha: 1.0 }
    }

    pub const fn with_alpha(l: f32, c: f32, h: f32, alpha: f32) -> Self {
        Self { l, c, h, alpha }
    }

    /// Convert OKLCH to linear sRGB (clamped to [0, 1] gamut).
    pub fn to_linear_srgb(self) -> RgbaF32 {
        let h_rad = self.h.to_radians();
        let a_ok = self.c * h_rad.cos();
        let b_ok = self.c * h_rad.sin();

        let l_ = self.l + 0.39633778 * a_ok + 0.21580376 * b_ok;
        let m_ = self.l - 0.105561346 * a_ok - 0.06385417 * b_ok;
        let s_ = self.l - 0.08948418 * a_ok - 1.2914855 * b_ok;

        let l = l_ * l_ * l_;
        let m = m_ * m_ * m_;
        let s = s_ * s_ * s_;

        let r = (4.0767417 * l - 3.3077116 * m + 0.23096994 * s).clamp(0.0, 1.0);
        let g = (-1.268438 * l + 2.6097574 * m - 0.34131938 * s).clamp(0.0, 1.0);
        let b = (-0.0041960863 * l - 0.7034186 * m + 1.7076147 * s).clamp(0.0, 1.0);

        RgbaF32 {
            r,
            g,
            b,
            a: self.alpha.clamp(0.0, 1.0),
        }
    }

    pub fn to_srgb8(self) -> Rgba8 {
        self.to_linear_srgb().to_srgb8()
    }
}

fn linear_to_srgb_channel(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let srgb = if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0).round() as u8
}

impl RgbaF32 {
    pub fn to_srgb8(self) -> Rgba8 {
        Rgba8 {
            r: linear_to_srgb_channel(self.r),
            g: linear_to_srgb_channel(self.g),
            b: linear_to_srgb_channel(self.b),
            a: (self.a.clamp(0.0, 1.0) * 255.0).round() as u8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_seed_converts_cleanly() {
        // DESIGN.md §2 fallback seed: oklch(0.72 0.14 265)
        let seed = Oklch::new(0.72, 0.14, 265.0);
        let rgba = seed.to_srgb8();
        assert_eq!(rgba.a, 255);
        assert!(rgba.b > rgba.r);
    }
}
