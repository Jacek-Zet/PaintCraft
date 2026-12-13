//! Ink contour pass: thresholded Sobel ridges are thinned to one-pixel
//! centerlines, traced into connected chains and drawn with anti-aliased dabs.

use crate::analysis::ImageAnalysis;
use crate::brush::{smoothstep, CanvasSurface};
use crate::presets::PaintStyle;

fn blur_magnitude(src: &[f32], w: usize, h: usize) -> Vec<f32> {
    let mut tmp = vec![0.0f32; src.len()];
    let mut out = vec![0.0f32; src.len()];
    for y in 0..h {
        for x in 0..w {
            let mut sum = 0.0;
            for k in -1..=1 {
                let xi = (x as isize + k).clamp(0, w as isize - 1) as usize;
                sum += src[y * w + xi];
            }
            tmp[y * w + x] = sum / 3.0;
        }
    }
    for y in 0..h {
        for x in 0..w {
            let mut sum = 0.0;
            for k in -1..=1 {
                let yi = (y as isize + k).clamp(0, h as isize - 1) as usize;
                sum += tmp[yi * w + x];
            }
            out[y * w + x] = sum / 3.0;
        }
    }
    out
}

/// Zhang-Suen thinning. Reduces thick gradient ridges to one-pixel lines while
/// keeping them connected.
fn thin(edge: &mut [bool], w: usize, h: usize) {
    if w < 3 || h < 3 {
        return;
    }
    let mut changed = true;
    let mut remove: Vec<usize> = Vec::new();
    while changed {
        changed = false;
        for step in 0..2 {
            remove.clear();
            for y in 1..h - 1 {
                for x in 1..w - 1 {
                    let i = y * w + x;
                    if !edge[i] {
                        continue;
                    }
                    let get = |dx: isize, dy: isize| -> u8 {
                        edge[(y as isize + dy) as usize * w + (x as isize + dx) as usize] as u8
                    };
                    let p2 = get(0, -1);
                    let p3 = get(1, -1);
                    let p4 = get(1, 0);
                    let p5 = get(1, 1);
                    let p6 = get(0, 1);
                    let p7 = get(-1, 1);
                    let p8 = get(-1, 0);
                    let p9 = get(-1, -1);
                    let b = p2 + p3 + p4 + p5 + p6 + p7 + p8 + p9;
                    if !(2..=6).contains(&b) {
                        continue;
                    }
                    let seq = [p2, p3, p4, p5, p6, p7, p8, p9, p2];
                    let mut transitions = 0;
                    for k in 0..8 {
                        if seq[k] == 0 && seq[k + 1] == 1 {
                            transitions += 1;
                        }
                    }
                    if transitions != 1 {
                        continue;
                    }
                    let keep = if step == 0 {
                        p2 * p4 * p6 == 0 && p4 * p6 * p8 == 0
                    } else {
                        p2 * p4 * p8 == 0 && p2 * p6 * p8 == 0
                    };
                    if keep {
                        remove.push(i);
                    }
                }
            }
            if !remove.is_empty() {
                changed = true;
                for &i in &remove {
                    edge[i] = false;
                }
            }
        }
    }
}

fn stamp_ink(
    surface: &mut CanvasSurface,
    cx: f32,
    cy: f32,
    radius: f32,
    color: [f32; 3],
    alpha: f32,
) {
    let w = surface.width;
    let h = surface.height;
    let x0 = (cx - radius).floor().max(0.0) as usize;
    let x1 = (cx + radius).ceil().min(w as f32 - 1.0) as usize;
    let y0 = (cy - radius).floor().max(0.0) as usize;
    let y1 = (cy + radius).ceil().min(h as f32 - 1.0) as usize;
    for py in y0..=y1 {
        let dy = py as f32 + 0.5 - cy;
        for px in x0..=x1 {
            let dx = px as f32 + 0.5 - cx;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > radius + 0.7 {
                continue;
            }
            let a = (1.0 - smoothstep(radius - 0.55, radius + 0.1, dist)) * alpha;
            if a <= 0.003 {
                continue;
            }
            let idx = py * w + px;
            let old = surface.color[idx];
            let inv = 1.0 - a;
            surface.color[idx] = [
                old[0] * inv + color[0] * a,
                old[1] * inv + color[1] * a,
                old[2] * inv + color[2] * a,
            ];
        }
    }
}

fn draw_segment(
    surface: &mut CanvasSurface,
    from: (isize, isize),
    to: (isize, isize),
    radius: f32,
    color: [f32; 3],
    alpha: f32,
) {
    let x0 = from.0 as f32 + 0.5;
    let y0 = from.1 as f32 + 0.5;
    let dx = to.0 as f32 - from.0 as f32;
    let dy = to.1 as f32 - from.1 as f32;
    let len = (dx * dx + dy * dy).sqrt();
    let steps = (len / (radius * 0.55).max(0.5)).ceil().max(1.0) as usize;
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        stamp_ink(surface, x0 + dx * t, y0 + dy * t, radius, color, alpha);
    }
}

fn find_neighbour(
    edge: &[bool],
    visited: &[bool],
    w: usize,
    h: usize,
    cx: isize,
    cy: isize,
    radius: isize,
) -> Option<(isize, isize)> {
    let mut best: Option<(isize, isize, isize)> = None;
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let d2 = dx * dx + dy * dy;
            if d2 == 0 || d2 > radius * radius {
                continue;
            }
            if radius > 1 && d2 < (radius - 1) * (radius - 1) {
                // The inner ring was already checked by a previous radius.
                continue;
            }
            let nx = cx + dx;
            let ny = cy + dy;
            if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
                continue;
            }
            let ni = ny as usize * w + nx as usize;
            if !edge[ni] || visited[ni] {
                continue;
            }
            if best.map(|b| d2 < b.2).unwrap_or(true) {
                best = Some((nx, ny, d2));
            }
        }
    }
    best.map(|(x, y, _)| (x, y))
}

pub(crate) fn apply_ink(analysis: &ImageAnalysis, style: &PaintStyle, surface: &mut CanvasSurface) {
    let w = analysis.width;
    let h = analysis.height;
    let threshold = style.ink_threshold.clamp(0.02, 1.0);
    let smoothed = blur_magnitude(&analysis.magnitude, w, h);
    let mut edge = vec![false; w * h];
    for i in 0..edge.len() {
        edge[i] = smoothed[i] >= threshold;
    }
    thin(&mut edge, w, h);

    let radius = (style.ink_thickness * 0.50).clamp(0.7, 5.0);
    let ink = [
        style.ink_color[0] as f32 / 255.0,
        style.ink_color[1] as f32 / 255.0,
        style.ink_color[2] as f32 / 255.0,
    ];
    let alpha = 0.92f32;
    let mut visited = vec![false; w * h];
    let mut chain: Vec<(isize, isize)> = Vec::with_capacity(256);

    for y in 1..h.saturating_sub(1) {
        for x in 1..w.saturating_sub(1) {
            let start = y * w + x;
            if !edge[start] || visited[start] {
                continue;
            }
            chain.clear();
            let mut cx = x as isize;
            let mut cy = y as isize;
            loop {
                let idx = cy as usize * w + cx as usize;
                visited[idx] = true;
                chain.push((cx, cy));
                let next = find_neighbour(&edge, &visited, w, h, cx, cy, 1)
                    .or_else(|| find_neighbour(&edge, &visited, w, h, cx, cy, 2));
                match next {
                    Some((nx, ny)) => {
                        cx = nx;
                        cy = ny;
                    }
                    None => break,
                }
            }

            if chain.len() >= 12 {
                for pair in chain.windows(2) {
                    draw_segment(surface, pair[0], pair[1], radius, ink, alpha);
                }
            }
        }
    }
}
