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

/// Generates a monochrome black-and-clear supersampled RGBA template icon for
/// the macOS menu bar (`NSImage.isTemplate = true`), including crisp circular
/// dot cutouts in the patina zones so the menu bar icon shows distinct black dots.
#[allow(dead_code)]
pub fn generate_macos_template_icon_rgba(size: u32) -> Vec<u8> {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let subsamples = 4u32;
    let inv_sub_sq = 1.0 / ((subsamples * subsamples) as f32);

    for py in 0..size {
        for px in 0..size {
            let mut hits = 0.0f32;

            for sy in 0..subsamples {
                for sx in 0..subsamples {
                    let u = ((px as f32) + (sx as f32 + 0.5) / (subsamples as f32)) / (size as f32);
                    let v = ((py as f32) + (sy as f32 + 0.5) / (subsamples as f32)) / (size as f32);
                    let x = (u * 2.0 - 1.0) / 0.90;
                    let y = (v * 2.0 - 1.0) / 0.90;
                    let dist = (x * x + y * y).sqrt();

                    if dist <= 0.92 && !is_in_sound_wave(x, y) && !is_in_menu_bar_dot(x, y) {
                        hits += 1.0;
                    }
                }
            }

            let alpha = hits * inv_sub_sq;
            if alpha > 0.0 {
                let idx = ((py * size + px) * 4) as usize;
                rgba[idx] = 0;
                rgba[idx + 1] = 0;
                rgba[idx + 2] = 0;
                rgba[idx + 3] = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }

    rgba
}

#[allow(dead_code)]
fn is_in_menu_bar_dot(x: f32, y: f32) -> bool {
    const DOTS: [(f32, f32, f32); 6] = [
        (-0.62, -0.34, 0.095),
        (-0.44, -0.58, 0.075),
        (-0.74, -0.08, 0.068),
        (0.58, 0.42, 0.095),
        (0.38, 0.64, 0.075),
        (0.72, 0.16, 0.068),
    ];
    for (cx, cy, r) in DOTS {
        let dx = x - cx;
        let dy = y - cy;
        if dx * dx + dy * dy <= r * r {
            return true;
        }
    }
    false
}

fn sample_rusted_spotify_surface(x: f32, y: f32, dist: f32) -> (f32, f32, f32) {
    // Radial obsidian metal disc matching logo-rusted.svg (#322b28 highlight -> #161313)
    let hl_dist = ((x + 0.30).powi(2) + (y + 0.44).powi(2)).sqrt();
    let rad_t = (hl_dist / 1.45).clamp(0.0, 1.0);
    let mut r = 50.0 * (1.0 - rad_t) + 21.0 * rad_t;
    let mut g = 43.0 * (1.0 - rad_t) + 18.0 * rad_t;
    let mut b = 40.0 * (1.0 - rad_t) + 18.0 * rad_t;

    // Smooth curved bronze patina crescents (intersecting circles matching logo-rusted.svg, zero boxy edges)
    let arc_tl = ((x + 0.56).powi(2) + (y + 0.50).powi(2) < 0.62f32.powi(2))
        && ((x - 0.18).powi(2) + (y - 0.26).powi(2) > 0.86f32.powi(2));
    let arc_br = ((x - 0.56).powi(2) + (y - 0.50).powi(2) < 0.60f32.powi(2))
        && ((x + 0.16).powi(2) + (y + 0.22).powi(2) > 0.84f32.powi(2));
    let arc_bl = ((x + 0.28).powi(2) + (y - 0.86).powi(2) < 0.42f32.powi(2))
        && ((x - 0.05).powi(2) + (y - 0.10).powi(2) > 0.82f32.powi(2));

    if arc_tl {
        let k = ((-x - y) * 0.45 + 0.25).clamp(0.25, 0.72);
        r = r * (1.0 - k) + 158.0 * k;
        g = g * (1.0 - k) + 92.0 * k;
        b = b * (1.0 - k) + 52.0 * k;
    } else if arc_br {
        let k = ((x + y) * 0.45 + 0.22).clamp(0.22, 0.68);
        r = r * (1.0 - k) + 178.0 * k;
        g = g * (1.0 - k) + 106.0 * k;
        b = b * (1.0 - k) + 60.0 * k;
    } else if arc_bl {
        let k = 0.28;
        r = r * (1.0 - k) + 112.0 * k;
        g = g * (1.0 - k) + 62.0 * k;
        b = b * (1.0 - k) + 34.0 * k;
    }

    // Fine brushed metal / patina micro-pits at SVG coordinates
    let pits = [
        (-0.60f32, -0.43f32, 0.022f32),
        (-0.54f32, -0.50f32, 0.015f32),
        (0.59f32, 0.33f32, 0.024f32),
        (0.65f32, 0.23f32, 0.016f32),
    ];
    for (px, py, pr) in pits {
        if (x - px).powi(2) + (y - py).powi(2) <= pr * pr {
            r = r * 0.74 + 201.0 * 0.26;
            g = g * 0.74 + 126.0 * 0.26;
            b = b * 0.74 + 74.0 * 0.26;
        }
    }

    // Drop-shadow halo directly beneath soundwaves (matches SVG waveCrisp filter)
    if is_in_sound_wave(x, y - 0.024) {
        r *= 0.45;
        g *= 0.45;
        b *= 0.45;
    }

    // Crisp satin-copper outer bevel ring (sharp at 16px..256px)
    if dist >= 0.865 {
        let sheen = (0.5 - 0.35 * (x + y)).clamp(0.0, 1.0);
        let rim_r = 110.0 + sheen * 106.0;
        let rim_g = 62.0 + sheen * 84.0;
        let rim_b = 34.0 + sheen * 58.0;
        let bevel_k = ((dist - 0.865) / 0.025).clamp(0.0, 1.0);
        r = r * (1.0 - bevel_k) + rim_r * bevel_k;
        g = g * (1.0 - bevel_k) + rim_g * bevel_k;
        b = b * (1.0 - bevel_k) + rim_b * bevel_k;
    }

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
