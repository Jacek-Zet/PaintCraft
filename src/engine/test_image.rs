//! Procedural test landscape shown at startup. It contains smooth sky
//! gradients, structural mountain ridges, textured fields, a winding river,
//! a tree and small flowers — enough variety to judge brush styles.

use image::{Rgb, RgbImage};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::f32::consts::TAU;

#[inline]
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[inline]
fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn hash01(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(y.wrapping_mul(0x85EB_CA77))
        .wrapping_add(seed);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

fn ridge(x: f32, base: f32, amp: f32, f1: f32, f2: f32, phase: f32) -> f32 {
    base - amp
        * (0.62 * (x * f1 * TAU + phase).sin()
            + 0.27 * (x * f2 * TAU + phase * 2.13).sin()
            + 0.11 * (x * f2 * 2.71 * TAU + phase * 3.7).sin())
}

fn cloud(fx: f32, fy: f32, cx: f32, cy: f32, rx: f32, ry: f32, seed: f32) -> f32 {
    let dx = (fx - cx) / rx;
    let dy = (fy - cy) / ry;
    let d = (dx * dx + dy * dy).sqrt();
    let lumps = 0.78 + 0.15 * (fx * 21.0 + seed).sin() + 0.07 * (fy * 33.0 - seed * 1.7).sin();
    (1.0 - smoothstep(0.72, 1.04, d)) * lumps
}

fn put(img: &mut RgbImage, x: i32, y: i32, color: [f32; 3], alpha: f32) {
    if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 {
        return;
    }
    let px = img.get_pixel_mut(x as u32, y as u32);
    let a = alpha.clamp(0.0, 1.0);
    for c in 0..3 {
        let old = px[c] as f32 / 255.0;
        px[c] = ((old * (1.0 - a) + color[c] * a).clamp(0.0, 1.0) * 255.0).round() as u8;
    }
}

pub fn generate(width: u32, height: u32) -> RgbImage {
    let w = width.max(96);
    let h = height.max(96);
    let mut img = RgbImage::new(w, h);
    let wf = w as f32;
    let hf = h as f32;

    let sky_top = [0.20, 0.42, 0.72];
    let sky_horizon = [1.0, 0.77, 0.55];
    let horizon_y = 0.56;

    for y in 0..h {
        let fy = y as f32 / hf;
        for x in 0..w {
            let fx = x as f32 / wf;
            let mut c;

            if fy < horizon_y + 0.04 {
                let t = (fy / horizon_y).clamp(0.0, 1.0);
                c = mix(sky_top, sky_horizon, t.powf(1.45));

                // Sun and its glow.
                let sun_dx = x as f32 - wf * 0.735;
                let sun_dy = y as f32 - hf * 0.235;
                let sun_d = (sun_dx * sun_dx + sun_dy * sun_dy).sqrt() / hf;
                let glow = (-(sun_d * sun_d) / 0.030).exp();
                c = mix(c, [1.0, 0.90, 0.68], glow * 0.55);
                if sun_d < 0.045 {
                    c = mix(c, [1.0, 0.97, 0.82], smoothstep(0.045, 0.032, sun_d));
                }

                // Layered soft clouds.
                let cloud_a = cloud(fx, fy, 0.18, 0.20, 0.16, 0.045, 1.3)
                    .max(cloud(fx, fy, 0.31, 0.25, 0.11, 0.035, 3.1))
                    .max(cloud(fx, fy, 0.55, 0.15, 0.20, 0.040, 5.9))
                    .max(cloud(fx, fy, 0.82, 0.31, 0.14, 0.030, 8.2));
                if cloud_a > 0.01 {
                    let lit = mix(
                        [1.0, 0.86, 0.76],
                        [1.0, 0.98, 0.94],
                        (0.5 - (fy - 0.2)).clamp(0.0, 1.0),
                    );
                    c = mix(c, lit, cloud_a * 0.72);
                }
            } else {
                c = mix(sky_horizon, [0.62, 0.72, 0.58], 0.25);
            }

            // Mountain ranges (far to near).
            let mountains = [
                (0.545, 0.085, 1.1, 2.7, 0.4, [0.52, 0.58, 0.66]),
                (0.605, 0.070, 1.7, 3.4, 2.1, [0.39, 0.47, 0.47]),
                (0.648, 0.050, 2.4, 4.8, 4.0, [0.31, 0.40, 0.35]),
            ];
            for (base, amp, f1, f2, phase, color) in mountains {
                let top = ridge(fx, base, amp, f1, f2, phase);
                if fy > top {
                    let depth = fy - top;
                    let slope = ridge(fx + 0.004, base, amp, f1, f2, phase) - top;
                    let rock = hash01(x as u32 / 2, y as u32 / 2, 77) * 0.06 - 0.03;
                    let shade = 1.0 + slope * 1.6 + rock;
                    let mut col = [
                        (color[0] * shade).clamp(0.0, 1.0),
                        (color[1] * shade).clamp(0.0, 1.0),
                        (color[2] * shade).clamp(0.0, 1.0),
                    ];
                    // Atmospheric haze near the crest.
                    let haze = (1.0 - smoothstep(0.0, 0.055, depth)) * 0.28;
                    col = mix(col, sky_horizon, haze);
                    c = col;
                }
            }

            // Rolling hills and fields.
            let hills = [
                (0.705, 0.045, 1.2, 2.4, 1.2, [0.42, 0.56, 0.28]),
                (0.775, 0.035, 1.6, 3.1, 3.3, [0.35, 0.49, 0.22]),
                (0.842, 0.022, 2.1, 4.0, 0.7, [0.30, 0.44, 0.17]),
            ];
            for (base, amp, f1, f2, phase, color) in hills {
                let top = ridge(fx, base, amp, f1, f2, phase);
                if fy > top {
                    let depth = fy - top;
                    let noise = hash01(x as u32 / 2, y as u32 / 2, 913) - 0.5;
                    let blades = (fx * 190.0 + (fy * 37.0).sin() * 2.0).sin() * 0.035;
                    let shade = 1.0 + noise * 0.10 + blades + depth * 0.22;
                    c = [
                        (color[0] * shade).clamp(0.0, 1.0),
                        (color[1] * shade).clamp(0.0, 1.0),
                        (color[2] * shade).clamp(0.0, 1.0),
                    ];
                }
            }

            // Winding river reflecting the warm sky.
            if fy > 0.645 {
                let t = ((fy - 0.645) / 0.355).clamp(0.0, 1.0);
                let centre = 0.50 + 0.055 * ((fy * 8.5 + 0.6).sin()) * t;
                let half = 0.004 + 0.060 * t.powf(1.5);
                let edge = (half - (fx - centre).abs()) / half.max(1e-4);
                if edge > 0.0 {
                    let ripple = ((fy * 210.0 + (fx * 30.0).sin()).sin()) * 0.5 + 0.5;
                    let water = mix([0.68, 0.77, 0.73], [0.93, 0.83, 0.66], 0.38 + ripple * 0.22);
                    let bank = smoothstep(0.0, 0.18, edge);
                    c = mix(c, water, 0.55 + 0.35 * bank);
                }
            }

            let vignette = {
                let dx = (fx - 0.5) * 2.0;
                let dy = (fy - 0.5) * 2.0;
                1.0 - 0.10 * (dx * dx + dy * dy)
            };
            let grain = (hash01(x as u32, y as u32, 3311) - 0.5) * 0.028;
            let out = [
                ((c[0] * vignette + grain).clamp(0.0, 1.0) * 255.0).round() as u8,
                ((c[1] * vignette + grain).clamp(0.0, 1.0) * 255.0).round() as u8,
                ((c[2] * vignette + grain).clamp(0.0, 1.0) * 255.0).round() as u8,
            ];
            img.put_pixel(x, y, Rgb(out));
        }
    }

    let mut rng = StdRng::seed_from_u64(0x5EED_1234);

    // Tree shadow.
    for y in (hf * 0.86) as i32..(hf * 0.94) as i32 {
        let fy = y as f32 / hf;
        for x in (wf * 0.72) as i32..(wf * 0.94) as i32 {
            let fx = x as f32 / wf;
            let dx = (fx - 0.83) / 0.10;
            let dy = (fy - 0.905) / 0.022;
            let a = (1.0 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0) * 0.20;
            put(&mut img, x, y, [0.18, 0.25, 0.12], a);
        }
    }

    // Tree trunk.
    for y in (hf * 0.625) as i32..(hf * 0.92) as i32 {
        let t = (y as f32 / hf - 0.625) / 0.295;
        let width = (0.006 + 0.010 * t) * wf;
        let cx = wf * (0.825 + 0.012 * t);
        for x in (cx - width) as i32..=(cx + width) as i32 {
            let shade = 0.75 + 0.35 * (1.0 - (x as f32 - cx).abs() / width.max(1.0));
            put(
                &mut img,
                x,
                y,
                [0.30 * shade, 0.21 * shade, 0.13 * shade],
                0.95,
            );
        }
    }

    // Canopy blobs with directional lighting.
    for _ in 0..18 {
        let cx = wf * (0.825 + rng.gen_range(-0.055..0.055));
        let cy = hf * (0.585 + rng.gen_range(-0.055..0.045));
        let radius = hf * rng.gen_range(0.026..0.052);
        for y in (cy - radius) as i32..=(cy + radius) as i32 {
            for x in (cx - radius) as i32..=(cx + radius) as i32 {
                let dx = (x as f32 - cx) / radius;
                let dy = (y as f32 - cy) / radius;
                let d = (dx * dx + dy * dy).sqrt();
                if d > 1.0 {
                    continue;
                }
                let light = (0.62 - (dx * 0.32 + dy * 0.44)).clamp(0.0, 1.0);
                let base = mix([0.10, 0.26, 0.10], [0.32, 0.52, 0.16], light);
                let a = (1.0 - smoothstep(0.72, 1.0, d)) * 0.92;
                put(&mut img, x, y, base, a);
            }
        }
    }

    // Flowers in the meadow.
    for _ in 0..260 {
        let fx = rng.gen_range(0.03..0.97);
        let fy = rng.gen_range(0.80..0.985);
        let cx = fx * wf;
        let cy = fy * hf;
        let radius = rng.gen_range(0.8..2.2);
        let color = match rng.gen_range(0..3) {
            0 => [0.98, 0.86, 0.31],
            1 => [0.97, 0.95, 0.88],
            _ => [0.86, 0.33, 0.27],
        };
        // Do not paint flowers on the river.
        let t = ((fy - 0.645) / 0.355).clamp(0.0, 1.0);
        let centre = 0.50 + 0.055 * ((fy * 8.5 + 0.6).sin()) * t;
        let half = 0.004 + 0.060 * t.powf(1.5);
        if (fx - centre).abs() < half + 0.008 {
            continue;
        }
        for y in (cy - radius) as i32..=(cy + radius) as i32 {
            for x in (cx - radius) as i32..=(cx + radius) as i32 {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                if dx * dx + dy * dy <= radius * radius {
                    put(&mut img, x, y, color, 0.85);
                }
            }
        }
    }

    img
}
