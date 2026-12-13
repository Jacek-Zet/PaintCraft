//! Stroke rasterization: stamps a cached brush mask along a path, mixes wet
//! paint from the canvas and shades the impasto height field.

use super::mask::smoothstep;
use super::{BrushMask, BrushStroke, CanvasSurface};

fn polyline_length(points: &[(f32, f32)]) -> f32 {
    let mut total = 0.0;
    for pair in points.windows(2) {
        let dx = pair[1].0 - pair[0].0;
        let dy = pair[1].1 - pair[0].1;
        total += (dx * dx + dy * dy).sqrt();
    }
    total
}

fn impasto_shade(hx: f32, hy: f32, strength: f32) -> f32 {
    const LIGHT: [f32; 3] = [-0.45, -0.52, 0.72];
    let nx = -hx * 10.0;
    let ny = -hy * 10.0;
    let inv = 1.0 / (nx * nx + ny * ny + 1.0).sqrt();
    let ndl = (nx * LIGHT[0] + ny * LIGHT[1] + LIGHT[2]) * inv;
    let diffuse = 1.0 + strength * (ndl - 0.72) * 0.60;
    let specular = ndl.max(0.0).powi(30) * strength * 0.12;
    (diffuse + specular).clamp(0.80, 1.26)
}

/// Paint one stroke onto the surface. Safe for any point count; degenerate
/// strokes are ignored.
pub fn paint_stroke(surface: &mut CanvasSurface, mask: &BrushMask, stroke: &BrushStroke) {
    if stroke.points.is_empty() || stroke.size <= 0.2 || stroke.opacity <= 0.002 {
        return;
    }
    let total = polyline_length(&stroke.points);
    let spacing = (stroke.size * 0.14).max(1.1);
    let single = stroke.points.len() == 1;
    let mut stamps: Vec<(f32, f32, f32, f32)> = Vec::new();

    if single {
        let (x, y) = stroke.points[0];
        stamps.push((x, y, 0.0, 1.0));
    } else {
        let mut travelled = 0.0f32;
        let mut next = 0.0f32;
        for pair in stroke.points.windows(2) {
            let ax = pair[0].0;
            let ay = pair[0].1;
            let dx = pair[1].0 - ax;
            let dy = pair[1].1 - ay;
            let seg = (dx * dx + dy * dy).sqrt();
            if seg < 1e-4 {
                continue;
            }
            let angle = dy.atan2(dx);
            while next <= travelled + seg {
                let local = (next - travelled) / seg;
                let t = if total > 1e-4 { next / total } else { 0.0 };
                stamps.push((ax + dx * local, ay + dy * local, angle, t));
                next += spacing;
            }
            travelled += seg;
        }
        // Reliable end cap.
        if let (Some(last), Some(&(px, py, _, _))) = (stroke.points.last(), stamps.last()) {
            let dx = last.0 - px;
            let dy = last.1 - py;
            if (dx * dx + dy * dy).sqrt() > spacing * 0.45 {
                let angle = if stamps.len() > 1 {
                    stamps[stamps.len() - 1].2
                } else {
                    0.0
                };
                stamps.push((last.0, last.1, angle, 1.0));
            }
        }
        if stamps.is_empty() {
            let (x, y) = stroke.points[0];
            stamps.push((x, y, 0.0, 0.0));
        }
    }

    let radius = (stroke.size * 0.5).max(0.6);
    let w = surface.width as isize;
    let h = surface.height as isize;
    let impasto_on = stroke.impasto > 0.001;
    let mut picked = stroke.color;

    for (cx, cy, angle, t) in stamps {
        if cx < -radius || cy < -radius || cx > w as f32 + radius || cy > h as f32 + radius {
            continue;
        }
        let taper = if single {
            1.0
        } else {
            let head = smoothstep(0.0, 0.16, t);
            let tail = smoothstep(0.0, 0.16, 1.0 - t);
            0.35 + 0.65 * head * tail
        };

        // The brush picks up wet paint from the canvas as it travels.
        if stroke.wet_mix > 0.001 {
            let centre = surface.sample(cx, cy);
            let pick = 0.30 * (0.35 + stroke.wet_mix);
            for c in 0..3 {
                picked[c] += (centre[c] - picked[c]) * pick;
            }
        }
        let mut base = [0.0f32; 3];
        for c in 0..3 {
            base[c] = (stroke.color[c] * (1.0 - stroke.wet_mix) + picked[c] * stroke.wet_mix)
                .clamp(0.0, 1.0);
        }

        let cos_a = angle.cos();
        let sin_a = angle.sin();
        let x0 = ((cx - radius).floor() as isize).clamp(0, w - 1) as usize;
        let x1 = ((cx + radius).ceil() as isize).clamp(0, w - 1) as usize;
        let y0 = ((cy - radius).floor() as isize).clamp(0, h - 1) as usize;
        let y1 = ((cy + radius).ceil() as isize).clamp(0, h - 1) as usize;

        for py in y0..=y1 {
            let dy = py as f32 + 0.5 - cy;
            for px in x0..=x1 {
                let dx = px as f32 + 0.5 - cx;
                let u = (dx * cos_a + dy * sin_a) / radius;
                let v = (-dx * sin_a + dy * cos_a) / radius;
                if u.abs() > 1.02 || v.abs() > 1.02 {
                    continue;
                }
                let m = mask.sample(u, v);
                if m <= 0.002 {
                    continue;
                }
                let alpha = (m * stroke.opacity * taper).clamp(0.0, 1.0);
                if alpha <= 0.001 {
                    continue;
                }
                let idx = py * surface.width + px;
                let mut shaded = base;
                if impasto_on {
                    let old_h = surface.height_map[idx];
                    surface.height_map[idx] = (old_h + alpha * 0.22).min(3.0);
                    let hx = surface.height_at((px + 1).min(surface.width - 1), py)
                        - surface.height_at(px.saturating_sub(1), py);
                    let hy = surface.height_at(px, (py + 1).min(surface.height - 1))
                        - surface.height_at(px, py.saturating_sub(1));
                    let shade = impasto_shade(hx, hy, stroke.impasto);
                    for c in 0..3 {
                        shaded[c] = (base[c] * shade).clamp(0.0, 1.0);
                    }
                }

                let old = surface.color[idx];
                let inv = 1.0 - alpha;
                surface.color[idx] = [
                    old[0] * inv + shaded[0] * alpha,
                    old[1] * inv + shaded[1] * alpha,
                    old[2] * inv + shaded[2] * alpha,
                ];
            }
        }

        // Restore unshaded base for the next stamp (shading was applied to the
        // local copy) — `base` is recreated above, so nothing to do here.
    }
}
