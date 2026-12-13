//! Low-level filters: Sobel derivatives and separable box blur.

#[inline]
fn clamp_index(value: isize, len: usize) -> usize {
    value.clamp(0, len as isize - 1) as usize
}

pub fn sobel(gray: &[f32], w: usize, h: usize) -> (Vec<f32>, Vec<f32>) {
    let mut gx = vec![0.0f32; gray.len()];
    let mut gy = vec![0.0f32; gray.len()];
    for y in 0..h {
        let up = y.saturating_sub(1);
        let down = (y + 1).min(h - 1);
        for x in 0..w {
            let left = x.saturating_sub(1);
            let right = (x + 1).min(w - 1);
            let tl = gray[up * w + left];
            let tm = gray[up * w + x];
            let tr = gray[up * w + right];
            let ml = gray[y * w + left];
            let mr = gray[y * w + right];
            let bl = gray[down * w + left];
            let bm = gray[down * w + x];
            let br = gray[down * w + right];
            gx[y * w + x] = (tr + 2.0 * mr + br - tl - 2.0 * ml - bl) * 0.25;
            gy[y * w + x] = (bl + 2.0 * bm + br - tl - 2.0 * tm - tr) * 0.25;
        }
    }
    (gx, gy)
}

fn box_blur_horizontal(src: &[f32], dst: &mut [f32], w: usize, h: usize, radius: usize) {
    let norm = 1.0 / (2 * radius + 1) as f32;
    let r = radius as isize;
    for y in 0..h {
        let row = y * w;
        let mut sum = 0.0f32;
        for i in -r..=r {
            sum += src[row + clamp_index(i, w)];
        }
        for x in 0..w {
            dst[row + x] = sum * norm;
            let add = src[row + clamp_index(x as isize + r + 1, w)];
            let sub = src[row + clamp_index(x as isize - r, w)];
            sum += add - sub;
        }
    }
}

fn box_blur_vertical(src: &[f32], dst: &mut [f32], w: usize, h: usize, radius: usize) {
    let norm = 1.0 / (2 * radius + 1) as f32;
    let r = radius as isize;
    for x in 0..w {
        let mut sum = 0.0f32;
        for i in -r..=r {
            sum += src[clamp_index(i, h) * w + x];
        }
        for y in 0..h {
            dst[y * w + x] = sum * norm;
            let add = src[clamp_index(y as isize + r + 1, h) * w + x];
            let sub = src[clamp_index(y as isize - r, h) * w + x];
            sum += add - sub;
        }
    }
}

pub fn box_blur(src: &[f32], w: usize, h: usize, radius: usize) -> Vec<f32> {
    if radius == 0 || src.is_empty() {
        return src.to_vec();
    }
    let mut tmp = vec![0.0f32; src.len()];
    let mut out = vec![0.0f32; src.len()];
    box_blur_horizontal(src, &mut tmp, w, h, radius);
    box_blur_vertical(&tmp, &mut out, w, h, radius);
    out
}
