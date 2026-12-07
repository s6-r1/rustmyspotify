use crate::icon_math;

pub fn generate_rgba(size: u32) -> Vec<u8> {
    icon_math::generate_app_icon_rgba(size)
}

#[derive(Debug, Clone, Copy)]
pub enum MediaGlyph {
    Previous,
    Play,
    Pause,
    Next,
    VolumeDown,
    VolumeUp,
    VolumeMute,
    VolumeUnmuted,
}

/// Generates a crisp 32x32 white monochrome RGBA glyph for taskbar thumbnail buttons.
pub fn generate_media_glyph_rgba(glyph: MediaGlyph, size: u32) -> Vec<u8> {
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
                    let x = u * 2.0 - 1.0;
                    let y = v * 2.0 - 1.0;
                    if in_glyph(glyph, x, y) {
                        hits += 1.0;
                    }
                }
            }
            let alpha = hits * inv_sub_sq;
            if alpha > 0.0 {
                let idx = ((py * size + px) * 4) as usize;
                rgba[idx] = 255;
                rgba[idx + 1] = 255;
                rgba[idx + 2] = 255;
                rgba[idx + 3] = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    rgba
}

fn in_glyph(glyph: MediaGlyph, x: f32, y: f32) -> bool {
    match glyph {
        MediaGlyph::Play => in_triangle_right(x, y, -0.34, 0.46, 0.50),
        MediaGlyph::Pause => {
            let in_y = y.abs() <= 0.46;
            let left_bar = (-0.40..=-0.13).contains(&x);
            let right_bar = (0.13..=0.40).contains(&x);
            in_y && (left_bar || right_bar)
        }
        MediaGlyph::Previous => {
            let bar = (-0.50..=-0.33).contains(&x) && y.abs() <= 0.44;
            let tri = in_triangle_left(x, y, -0.24, 0.48, 0.44);
            bar || tri
        }
        MediaGlyph::Next => {
            let tri = in_triangle_right(x, y, -0.48, 0.24, 0.44);
            let bar = (0.33..=0.50).contains(&x) && y.abs() <= 0.44;
            tri || bar
        }
        MediaGlyph::VolumeDown => {
            let speaker = in_speaker_body(x, y, -0.62);
            let minus = (0.10..=0.58).contains(&x) && y.abs() <= 0.085;
            speaker || minus
        }
        MediaGlyph::VolumeUp => {
            let speaker = in_speaker_body(x, y, -0.62);
            let horiz = (0.10..=0.58).contains(&x) && y.abs() <= 0.085;
            let vert = (0.255..=0.425).contains(&x) && y.abs() <= 0.24;
            speaker || horiz || vert
        }
        MediaGlyph::VolumeMute => {
            let speaker = in_speaker_body(x, y, -0.62);
            let d1 = in_segment(x, y, 0.14, -0.22, 0.56, 0.22, 0.08);
            let d2 = in_segment(x, y, 0.14, 0.22, 0.56, -0.22, 0.08);
            speaker || d1 || d2
        }
        MediaGlyph::VolumeUnmuted => {
            let speaker = in_speaker_body(x, y, -0.60);
            let dx = x + 0.05;
            let r = (dx * dx + y * y).sqrt();
            let angle_ok = dx > 0.0 && y.abs() <= dx * 0.95;
            let wave1 = angle_ok && (r - 0.28).abs() <= 0.065;
            let wave2 = angle_ok && (r - 0.52).abs() <= 0.065;
            speaker || wave1 || wave2
        }
    }
}

fn in_speaker_body(x: f32, y: f32, left: f32) -> bool {
    let box_end = left + 0.22;
    let cone_end = left + 0.52;
    if (left..=box_end).contains(&x) && y.abs() <= 0.19 {
        return true;
    }
    if (box_end..=cone_end).contains(&x) {
        let t = (x - box_end) / (cone_end - box_end);
        let half_h = 0.19 + t * 0.28;
        return y.abs() <= half_h;
    }
    false
}

fn in_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32, radius: f32) -> bool {
    let abx = bx - ax;
    let aby = by - ay;
    let len_sq = abx * abx + aby * aby;
    let t = (((px - ax) * abx + (py - ay) * aby) / len_sq).clamp(0.0, 1.0);
    let cx = ax + t * abx;
    let cy = ay + t * aby;
    let dx = px - cx;
    let dy = py - cy;
    dx * dx + dy * dy <= radius * radius
}

fn in_triangle_right(x: f32, y: f32, left: f32, right: f32, half_h: f32) -> bool {
    if x < left || x > right {
        return false;
    }
    let t = (x - left) / (right - left);
    y.abs() <= half_h * (1.0 - t)
}

fn in_triangle_left(x: f32, y: f32, left: f32, right: f32, half_h: f32) -> bool {
    if x < left || x > right {
        return false;
    }
    let t = (right - x) / (right - left);
    y.abs() <= half_h * (1.0 - t)
}

pub fn window_icon() -> Option<tao::window::Icon> {
    let size = 64;
    tao::window::Icon::from_rgba(generate_rgba(size), size, size).ok()
}

pub fn tray_icon() -> Option<tray_icon::Icon> {
    #[cfg(target_os = "macos")]
    {
        let size = 44;
        tray_icon::Icon::from_rgba(
            icon_math::generate_macos_template_icon_rgba(size),
            size,
            size,
        )
        .ok()
    }
    #[cfg(not(target_os = "macos"))]
    {
        let size = 32;
        tray_icon::Icon::from_rgba(generate_rgba(size), size, size).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_expected_buffer_size_and_transparency() {
        let data = generate_rgba(32);
        assert_eq!(data.len(), 32 * 32 * 4);
        assert_eq!(data[3], 0);
        let center_idx = ((16 * 32 + 16) * 4) as usize;
        assert_eq!(data[center_idx + 3], 255);
    }

    #[test]
    fn generates_monochrome_macos_menu_bar_template_icon() {
        let data = icon_math::generate_macos_template_icon_rgba(44);
        assert_eq!(data.len(), 44 * 44 * 4);
        assert_eq!(data[3], 0);
        assert!(data.chunks_exact(4).all(|px| px[0] == 0 && px[1] == 0 && px[2] == 0));
        assert!(data.chunks_exact(4).any(|px| px[3] == 255));
    }

    #[test]
    fn generates_media_glyphs_with_opaque_centers() {
        for glyph in [
            MediaGlyph::Previous,
            MediaGlyph::Play,
            MediaGlyph::Pause,
            MediaGlyph::Next,
            MediaGlyph::VolumeDown,
            MediaGlyph::VolumeUp,
            MediaGlyph::VolumeMute,
            MediaGlyph::VolumeUnmuted,
        ] {
            let buf = generate_media_glyph_rgba(glyph, 32);
            assert_eq!(buf.len(), 32 * 32 * 4);
            assert!(buf.chunks_exact(4).any(|px| px[3] > 200));
            assert_eq!(buf[3], 0);
        }
    }
}
