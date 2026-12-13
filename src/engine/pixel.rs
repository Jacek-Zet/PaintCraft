//! Pixel-art finish: quantise the canvas into square blocks so the result reads
//! as low-resolution sprite art instead of a painted photo. Zero disables it.

use crate::brush::CanvasSurface;

/// Replace every `size`-pixel block with its average colour. Averaging first
/// avoids aliasing (a single sample would drop thin lines), then the flat fill
/// produces the characteristic hard, stepped edges.
pub(crate) fn apply(surface: &mut CanvasSurface, size: u32) {
    let block = size as usize;
    if block < 2 || surface.width < block || surface.height < block {
        return;
    }
    let w = surface.width;
    let h = surface.height;
    let mut by = 0;
    while by < h {
        let y_end = (by + block).min(h);
        let mut bx = 0;
        while bx < w {
            let x_end = (bx + block).min(w);
            let count = ((x_end - bx) * (y_end - by)) as f32;
            let mut sum = [0.0f32; 3];
            for y in by..y_end {
                for x in bx..x_end {
                    let c = surface.color[y * w + x];
                    for ch in 0..3 {
                        sum[ch] += c[ch];
                    }
                }
            }
            let avg = [sum[0] / count, sum[1] / count, sum[2] / count];
            for y in by..y_end {
                for x in bx..x_end {
                    surface.color[y * w + x] = avg;
                }
            }
            bx += block;
        }
        by += block;
    }
}
