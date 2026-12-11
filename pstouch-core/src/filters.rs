//! Convolution filters (Box Blur, Sharpen).

pub fn box_blur(pixels: &mut [u8], width: u32, height: u32, radius: u32) {
    if radius == 0 || width == 0 || height == 0 {
        return;
    }
    let w = width as i32;
    let h = height as i32;
    let r = radius as i32;
    let src = pixels.to_vec();

    for y in 0..h {
        for x in 0..w {
            let mut sum = [0u32; 4];
            let mut count = 0u32;
            for ky in (y - r).max(0)..=(y + r).min(h - 1) {
                for kx in (x - r).max(0)..=(x + r).min(w - 1) {
                    let idx = ((ky * w + kx) * 4) as usize;
                    sum[0] += src[idx] as u32;
                    sum[1] += src[idx + 1] as u32;
                    sum[2] += src[idx + 2] as u32;
                    sum[3] += src[idx + 3] as u32;
                    count += 1;
                }
            }
            let dst = ((y * w + x) * 4) as usize;
            pixels[dst] = (sum[0] / count) as u8;
            pixels[dst + 1] = (sum[1] / count) as u8;
            pixels[dst + 2] = (sum[2] / count) as u8;
            pixels[dst + 3] = (sum[3] / count) as u8;
        }
    }
}

/// 3x3 unsharp/sharpen convolution filter.
pub fn sharpen(pixels: &mut [u8], width: u32, height: u32, amount: f32) {
    if width < 3 || height < 3 || amount <= 0.0 {
        return;
    }
    let w = width as usize;
    let h = height as usize;
    let src = pixels.to_vec();
    let k = amount.clamp(0.0, 2.0);

    for y in 1..(h - 1) {
        for x in 1..(w - 1) {
            let idx = (y * w + x) * 4;
            for c in 0..3 {
                let center = src[idx + c] as f32;
                let neighbors = src[((y - 1) * w + x) * 4 + c] as f32
                    + src[((y + 1) * w + x) * 4 + c] as f32
                    + src[(y * w + x - 1) * 4 + c] as f32
                    + src[(y * w + x + 1) * 4 + c] as f32;
                let laplacian = 4.0 * center - neighbors;
                pixels[idx + c] = (center + k * laplacian).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Directional motion blur along (dx, dy).
pub fn directional_blur(pixels: &mut [u8], width: u32, height: u32, angle_deg: f32, distance: u32) {
    if distance == 0 || width == 0 || height == 0 {
        return;
    }
    let w = width as i32;
    let h = height as i32;
    let src = pixels.to_vec();
    let rad = angle_deg.to_radians();
    let dx = rad.cos();
    let dy = rad.sin();
    let steps = distance as i32;

    for y in 0..h {
        for x in 0..w {
            let mut sum = [0u32; 4];
            let mut count = 0u32;
            for s in -steps..=steps {
                let sx = (x as f32 + s as f32 * dx).round() as i32;
                let sy = (y as f32 + s as f32 * dy).round() as i32;
                if sx >= 0 && sx < w && sy >= 0 && sy < h {
                    let idx = ((sy * w + sx) * 4) as usize;
                    for c in 0..4 {
                        sum[c] += src[idx + c] as u32;
                    }
                    count += 1;
                }
            }
            let dst = ((y * w + x) * 4) as usize;
            for c in 0..4 {
                pixels[dst + c] = (sum[c] / count.max(1)) as u8;
            }
        }
    }
}

/// Sobel edge detection filter.
pub fn edges(pixels: &mut [u8], width: u32, height: u32) {
    if width < 3 || height < 3 {
        return;
    }
    let w = width as usize;
    let h = height as usize;
    let src = pixels.to_vec();
    let lum = |x: usize, y: usize| -> f32 {
        let i = (y * w + x) * 4;
        0.2126 * src[i] as f32 + 0.7152 * src[i + 1] as f32 + 0.0722 * src[i + 2] as f32
    };

    for y in 1..(h - 1) {
        for x in 1..(w - 1) {
            let gx = -lum(x - 1, y - 1) + lum(x + 1, y - 1)
                - 2.0 * lum(x - 1, y) + 2.0 * lum(x + 1, y)
                - lum(x - 1, y + 1) + lum(x + 1, y + 1);
            let gy = -lum(x - 1, y - 1) - 2.0 * lum(x, y - 1) - lum(x + 1, y - 1)
                + lum(x - 1, y + 1) + 2.0 * lum(x, y + 1) + lum(x + 1, y + 1);
            let mag = (gx * gx + gy * gy).sqrt().clamp(0.0, 255.0) as u8;
            let dst = (y * w + x) * 4;
            pixels[dst] = mag;
            pixels[dst + 1] = mag;
            pixels[dst + 2] = mag;
        }
    }
}

/// Old Sepia tone filter.
pub fn sepia(pixels: &mut [u8]) {
    for px in pixels.chunks_exact_mut(4) {
        let r = px[0] as f32;
        let g = px[1] as f32;
        let b = px[2] as f32;
        px[0] = (0.393 * r + 0.769 * g + 0.189 * b).clamp(0.0, 255.0) as u8;
        px[1] = (0.349 * r + 0.686 * g + 0.168 * b).clamp(0.0, 255.0) as u8;
        px[2] = (0.272 * r + 0.534 * g + 0.131 * b).clamp(0.0, 255.0) as u8;
    }
}

/// TV Monitor scanline effect.
pub fn tv_monitor(pixels: &mut [u8], width: u32, height: u32, scanline_strength: f32) {
    let factor = (1.0 - scanline_strength.clamp(0.0, 1.0)).max(0.1);
    for y in (0..height as usize).step_by(2) {
        for x in 0..width as usize {
            let idx = (y * width as usize + x) * 4;
            for c in 0..3 {
                pixels[idx + c] = (pixels[idx + c] as f32 * factor).round() as u8;
            }
        }
    }
}

/// Drop Shadow layer style (renders shadow behind existing non-transparent pixels).
pub fn drop_shadow(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    offset_x: i32,
    offset_y: i32,
    blur_radius: u32,
    shadow_color: [u8; 4],
) {
    let w = width as i32;
    let h = height as i32;
    let src = pixels.to_vec();
    let mut shadow = vec![0u8; src.len()];

    for y in 0..h {
        for x in 0..w {
            let sx = x - offset_x;
            let sy = y - offset_y;
            if sx >= 0 && sx < w && sy >= 0 && sy < h {
                let src_a = src[((sy * w + sx) * 4 + 3) as usize];
                if src_a > 0 {
                    let dst = ((y * w + x) * 4) as usize;
                    shadow[dst] = shadow_color[0];
                    shadow[dst + 1] = shadow_color[1];
                    shadow[dst + 2] = shadow_color[2];
                    shadow[dst + 3] = ((src_a as f32 * shadow_color[3] as f32) / 255.0).round() as u8;
                }
            }
        }
    }
    if blur_radius > 0 {
        box_blur(&mut shadow, width, height, blur_radius);
    }

    // Composite original over shadow
    for i in (0..pixels.len()).step_by(4) {
        let sa = src[i + 3] as f32 / 255.0;
        let da = shadow[i + 3] as f32 / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a > 0.0 {
            for c in 0..3 {
                let sc = src[i + c] as f32;
                let dc = shadow[i + c] as f32;
                pixels[i + c] = ((sc * sa + dc * da * (1.0 - sa)) / out_a)
                    .round()
                    .clamp(0.0, 255.0) as u8;
            }
        }
        pixels[i + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
    }
}
