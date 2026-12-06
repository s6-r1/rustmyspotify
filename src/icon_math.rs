/// Shared supersampled RGBA "Rusted Spotify" icon generator used by both `build.rs`
/// (PE `.res` resource embedding) and `src/icon.rs` (runtime window & system tray icons).
///
/// Combines Spotify's iconic green circle + three curved soundwaves with organic
/// oxidized iron/copper-rust patina creeping across the badge.
pub fn generate_app_icon_rgba(size: u32) -> Vec<u8> {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let subsamples = 4u32;
    let inv_sub_sq = 1.0 / ((subsamples * subsamples) as f32);

    for py in 0..size {
        for px in 0..size {
            let mut r_acc = 0.0f32;
            let mut g_acc = 0.0f32;
            let mut b_acc = 0.0f32;
            let mut a_acc = 0.0f32;

            for sy in 0..subsamples {
                for sx in 0..subsamples {
                    let u = ((px as f32) + (sx as f32 + 0.5) / (subsamples as f32)) / (size as f32);
                    let v = ((py as f32) + (sy as f32 + 0.5) / (subsamples as f32)) / (size as f32);
                    let x = u * 2.0 - 1.0;
                    let y = v * 2.0 - 1.0;
                    let dist = (x * x + y * y).sqrt();

                    if dist <= 0.92 {
                        a_acc += 1.0;
                        if is_in_sound_wave(x, y) {
                            // Deep iron-charcoal wave cutout with subtle oxide warmth
                            let pit = fbm(x * 7.5 + 3.1, y * 7.5 - 1.4);
                            r_acc += 14.0 + pit * 18.0;
                            g_acc += 10.0 + pit * 7.0;
                            b_acc += 8.0;
                        } else {
                            let (r, g, b) = sample_rusted_spotify_surface(x, y, dist);
                            r_acc += r;
                            g_acc += g;
                            b_acc += b;
                        }
                    }
                }
            }

            let idx = ((py * size + px) * 4) as usize;
            let alpha = a_acc * inv_sub_sq;
            if alpha > 0.0 {
                rgba[idx] = (r_acc / a_acc).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 1] = (g_acc / a_acc).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 2] = (b_acc / a_acc).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 3] = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }

    rgba
}

fn sample_rusted_spotify_surface(x: f32, y: f32, dist: f32) -> (f32, f32, f32) {
    // Base Spotify green gradient (#24E066 -> #17B850)
    let t = ((y + 0.92) / 1.84).clamp(0.0, 1.0);
    let base_r = 36.0 * (1.0 - t) + 22.0 * t;
    let base_g = 224.0 * (1.0 - t) + 184.0 * t;
    let base_b = 102.0 * (1.0 - t) + 80.0 * t;

    // Organic rust mask: stronger around outer edge and upper-left / lower-right oxidation blooms
    let edge_bias = ((dist - 0.34) / 0.58).clamp(0.0, 1.0);
    let bloom1 = (-((x + 0.56).powi(2) + (y + 0.42).powi(2)) * 4.2).exp();
    let bloom2 = (-((x - 0.54).powi(2) + (y - 0.52).powi(2)) * 4.6).exp();
    let noise_macro = fbm(x * 3.4 + 1.7, y * 3.4 + 5.2);
    let noise_micro = fbm(x * 11.0 - 2.3, y * 11.0 + 0.9);

    let rust_field = edge_bias * 0.55 + bloom1 * 0.48 + bloom2 * 0.46 + noise_macro * 0.52 + noise_micro * 0.22;
    let rust_blend = ((rust_field - 0.72) * 3.8).clamp(0.0, 1.0);

    // Rich oxidized iron / copper-rust palette (#5A1E08 -> #B7410E -> #DE722B)
    let ox = (noise_macro * 0.65 + noise_micro * 0.35).clamp(0.0, 1.0);
    let (rust_r, rust_g, rust_b) = if ox < 0.42 {
        let k = ox / 0.42;
        (90.0 + k * 93.0, 30.0 + k * 35.0, 8.0 + k * 6.0)
    } else {
        let k = (ox - 0.42) / 0.58;
        (183.0 + k * 42.0, 65.0 + k * 52.0, 14.0 + k * 32.0)
    };

    // Subtle dark oxidation seam right where rust meets green
    let seam = (1.0 - ((rust_blend - 0.42).abs() * 5.0).clamp(0.0, 1.0)) * 0.32;
    let r = (base_r * (1.0 - rust_blend) + rust_r * rust_blend) * (1.0 - seam);
    let g = (base_g * (1.0 - rust_blend) + rust_g * rust_blend) * (1.0 - seam);
    let b = (base_b * (1.0 - rust_blend) + rust_b * rust_blend) * (1.0 - seam);
    (r, g, b)
}

fn fbm(x: f32, y: f32) -> f32 {
    let mut sum = 0.0f32;
    let mut amp = 0.5f32;
    let mut freq = 1.0f32;
    for _ in 0..4 {
        sum += amp * value_noise(x * freq, y * freq);
        freq *= 2.05;
        amp *= 0.5;
    }
    sum
}

fn value_noise(x: f32, y: f32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let xf = x - (xi as f32);
    let yf = y - (yi as f32);
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);

    let n00 = hash2(xi, yi);
    let n10 = hash2(xi + 1, yi);
    let n01 = hash2(xi, yi + 1);
    let n11 = hash2(xi + 1, yi + 1);

    let nx0 = n00 * (1.0 - u) + n10 * u;
    let nx1 = n01 * (1.0 - u) + n11 * u;
    nx0 * (1.0 - v) + nx1 * v
}

fn hash2(x: i32, y: i32) -> f32 {
    let mut h = (x.wrapping_mul(374761393)).wrapping_add(y.wrapping_mul(668265263)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0
}

fn is_in_sound_wave(x: f32, y: f32) -> bool {
    let angle = 0.14f32;
    let rx = x * angle.cos() + y * angle.sin();
    let ry = -x * angle.sin() + y * angle.cos();

    let cx = -0.02f32;
    let cy = 1.18f32;
    let dx = rx - cx;
    let dy = ry - cy;
    let r = (dx * dx + dy * dy).sqrt();
    let theta = dx.atan2(-dy);

    let arcs = [
        (1.43f32, 0.082f32, 0.41f32),
        (1.17f32, 0.072f32, 0.38f32),
        (0.92f32, 0.062f32, 0.34f32),
    ];

    for (radius, half_thick, half_angle) in arcs {
        if (r - radius).abs() <= half_thick && theta.abs() <= half_angle {
            return true;
        }
        for sign in [-1.0f32, 1.0f32] {
            let cap_angle = sign * half_angle;
            let cap_x = cx + radius * cap_angle.sin();
            let cap_y = cy - radius * cap_angle.cos();
            let cdx = rx - cap_x;
            let cdy = ry - cap_y;
            if (cdx * cdx + cdy * cdy) <= half_thick * half_thick {
                return true;
            }
        }
    }

    false
}
