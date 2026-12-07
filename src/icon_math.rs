/// Shared supersampled RGBA "RustMySpotify" icon generator used by both `build.rs`
/// (PE `.res` resource embedding) and `src/icon.rs` (runtime window & system tray icons).
///
/// Pairs a brushed obsidian-iron medallion with subtle oxidized copper/bronze patina
/// and crisp warm-ivory Spotify soundwaves (high-contrast at 16px..256px, zero red+green clash).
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
                            // Crisp warm champagne-ivory waves with subtle brushed metal micro-grain
                            let grain = fbm(x * 8.0 + 2.1, y * 8.0 - 1.7);
                            r_acc += 236.0 + grain * 14.0;
                            g_acc += 220.0 + grain * 12.0;
                            b_acc += 206.0 + grain * 10.0;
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
    // Deep brushed obsidian-graphite base (#2A2523 -> #161414)
    let t = ((y + 0.92) / 1.84).clamp(0.0, 1.0);
    let base_r = 44.0 * (1.0 - t) + 22.0 * t;
    let base_g = 38.0 * (1.0 - t) + 20.0 * t;
    let base_b = 36.0 * (1.0 - t) + 20.0 * t;

    // Warm oxidized copper-bronze patina along outer bezel & brushed diagonal sweep
    let edge_bias = ((dist - 0.50) / 0.42).clamp(0.0, 1.0);
    let rim_ring = ((dist - 0.82) / 0.10).clamp(0.0, 1.0);
    let bloom1 = (-((x + 0.52).powi(2) + (y + 0.46).powi(2)) * 3.6).exp();
    let bloom2 = (-((x - 0.56).powi(2) + (y - 0.50).powi(2)) * 4.2).exp();
    let noise_macro = fbm(x * 3.4 + 1.7, y * 3.4 + 5.2);
    let noise_micro = fbm(x * 11.0 - 2.3, y * 11.0 + 0.9);

    let copper_field =
        edge_bias * 0.58 + bloom1 * 0.52 + bloom2 * 0.44 + noise_macro * 0.42 + noise_micro * 0.16;
    let copper_blend = ((copper_field - 0.62) * 3.2).clamp(0.0, 1.0).max(rim_ring * 0.72);

    // Warm satin bronze / amber-copper palette (#6E3E22 -> #A96136 -> #D18752)
    let ox = (noise_macro * 0.65 + noise_micro * 0.35).clamp(0.0, 1.0);
    let (rust_r, rust_g, rust_b) = if ox < 0.45 {
        let k = ox / 0.45;
        (110.0 + k * 59.0, 62.0 + k * 35.0, 34.0 + k * 20.0)
    } else {
        let k = (ox - 0.45) / 0.55;
        (169.0 + k * 40.0, 97.0 + k * 38.0, 54.0 + k * 28.0)
    };

    // Subtle specular top-left rim catchlight for crisp edge definition on dark taskbars
    let spec = ((-((x + 0.42).powi(2) + (y + 0.48).powi(2)) * 3.2).exp()) * rim_ring * 24.0;
    let r = base_r * (1.0 - copper_blend) + rust_r * copper_blend + spec;
    let g = base_g * (1.0 - copper_blend) + rust_g * copper_blend + spec * 0.85;
    let b = base_b * (1.0 - copper_blend) + rust_b * copper_blend + spec * 0.70;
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
