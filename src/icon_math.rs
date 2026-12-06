/// Shared supersampled RGBA app icon generator used by both `build.rs` (PE `.res`
/// resource embedding) and `src/icon.rs` (runtime window & system tray icons).
pub fn generate_app_icon_rgba(size: u32) -> Vec<u8> {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let subsamples = 4u32;
    let inv_sub_sq = 1.0 / ((subsamples * subsamples) as f32);

    // Spotify green #1ED760 with a subtle top-to-bottom richness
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
                            r_acc += 12.0;
                            g_acc += 12.0;
                            b_acc += 12.0;
                        } else {
                            // Subtle vertical gradient from #24E066 to #17BD52
                            let t = ((y + 0.92) / 1.84).clamp(0.0, 1.0);
                            r_acc += 36.0 * (1.0 - t) + 23.0 * t;
                            g_acc += 224.0 * (1.0 - t) + 189.0 * t;
                            b_acc += 102.0 * (1.0 - t) + 82.0 * t;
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
