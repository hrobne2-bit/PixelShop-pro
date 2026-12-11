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
