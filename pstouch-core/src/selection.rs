//! Selection mask, Marquee, Magic Wand flood-fill, and Feathering.

#[derive(Debug, Clone)]
pub struct SelectionMask {
    pub width: u32,
    pub height: u32,
    /// 0 = unselected, 255 = fully selected
    pub mask: Vec<u8>,
    pub active: bool,
}

impl SelectionMask {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            mask: vec![0; (width as usize) * (height as usize)],
            active: false,
        }
    }

    pub fn clear(&mut self) {
        self.mask.fill(0);
        self.active = false;
    }

    pub fn select_all(&mut self) {
        self.mask.fill(255);
        self.active = true;
    }

    pub fn invert(&mut self) {
        for v in &mut self.mask {
            *v = 255 - *v;
        }
        self.active = self.mask.iter().any(|&v| v > 0);
    }

    pub fn select_rect(&mut self, x: u32, y: u32, w: u32, h: u32) {
        self.mask.fill(0);
        let x_end = (x + w).min(self.width);
        let y_end = (y + h).min(self.height);
        for py in y.min(self.height)..y_end {
            let row = (py as usize) * (self.width as usize);
            for px in x.min(self.width)..x_end {
                self.mask[row + px as usize] = 255;
            }
        }
        self.active = w > 0 && h > 0;
    }

    /// Contiguous Magic Wand flood-fill on an RGBA8 buffer.
    pub fn magic_wand(&mut self, pixels: &[u8], seed_x: u32, seed_y: u32, tolerance: u8) {
        if seed_x >= self.width || seed_y >= self.height {
            return;
        }
        self.mask.fill(0);
        let w = self.width as usize;
        let h = self.height as usize;
        let seed_idx = (seed_y as usize) * w + (seed_x as usize);
        let sr = pixels[seed_idx * 4] as i32;
        let sg = pixels[seed_idx * 4 + 1] as i32;
        let sb = pixels[seed_idx * 4 + 2] as i32;
        let tol = tolerance as i32;

        let mut stack = vec![(seed_x as usize, seed_y as usize)];
        let mut visited = vec![false; w * h];
        visited[seed_idx] = true;

        while let Some((cx, cy)) = stack.pop() {
            let idx = cy * w + cx;
            let off = idx * 4;
            let dr = (pixels[off] as i32 - sr).abs();
            let dg = (pixels[off + 1] as i32 - sg).abs();
            let db = (pixels[off + 2] as i32 - sb).abs();

            if dr <= tol && dg <= tol && db <= tol {
                self.mask[idx] = 255;
                if cx > 0 && !visited[idx - 1] {
                    visited[idx - 1] = true;
                    stack.push((cx - 1, cy));
                }
                if cx + 1 < w && !visited[idx + 1] {
                    visited[idx + 1] = true;
                    stack.push((cx + 1, cy));
                }
                if cy > 0 && !visited[idx - w] {
                    visited[idx - w] = true;
                    stack.push((cx, cy - 1));
                }
                if cy + 1 < h && !visited[idx + w] {
                    visited[idx + w] = true;
                    stack.push((cx, cy + 1));
                }
            }
        }
        self.active = true;
    }
}
