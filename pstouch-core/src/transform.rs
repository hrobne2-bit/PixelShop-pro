//! Document & layer geometry transforms (Crop, Flip, Rotate).

use crate::document::Document;

impl Document {
    pub fn crop(&mut self, x: u32, y: u32, new_w: u32, new_h: u32) {
        if new_w == 0 || new_h == 0 || x >= self.width || y >= self.height {
            return;
        }
        let cw = new_w.min(self.width - x);
        let ch = new_h.min(self.height - y);
        let old_w = self.width as usize;

        for layer in &mut self.layers {
            let mut cropped = vec![0u8; (cw as usize) * (ch as usize) * 4];
            for row in 0..ch as usize {
                let src_start = ((y as usize + row) * old_w + x as usize) * 4;
                let dst_start = row * (cw as usize) * 4;
                let len = (cw as usize) * 4;
                cropped[dst_start..dst_start + len]
                    .copy_from_slice(&layer.pixels[src_start..src_start + len]);
            }
            layer.pixels = cropped;
        }
        self.width = cw;
        self.height = ch;
    }

    pub fn flip_horizontal(&mut self) {
        let w = self.width as usize;
        let h = self.height as usize;
        for layer in &mut self.layers {
            for y in 0..h {
                for x in 0..(w / 2) {
                    let left = (y * w + x) * 4;
                    let right = (y * w + (w - 1 - x)) * 4;
                    for c in 0..4 {
                        layer.pixels.swap(left + c, right + c);
                    }
                }
            }
        }
    }
}
