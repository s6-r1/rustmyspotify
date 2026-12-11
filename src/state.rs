use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowGeometry {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

impl Default for WindowGeometry {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            width: 1360,
            height: 860,
            maximized: false,
        }
    }
}

impl WindowGeometry {
    pub fn load(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        Self::parse(&raw)
    }

    pub fn save(&self, path: &Path) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, self.serialize());
    }

    fn parse(raw: &str) -> Self {
        let mut geom = Self::default();
        for line in raw.lines() {
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let val = val.trim();
            match key {
                "x" => {
                    if let Ok(v) = val.parse::<i32>()
                        && (-8000..=16000).contains(&v)
                    {
                        geom.x = Some(v);
                    }
                }
                "y" => {
                    if let Ok(v) = val.parse::<i32>()
                        && (-8000..=16000).contains(&v)
                    {
                        geom.y = Some(v);
                    }
                }
                "width" => {
                    if let Ok(v) = val.parse::<u32>()
                        && (480..=10000).contains(&v)
                    {
                        geom.width = v;
                    }
                }
                "height" => {
                    if let Ok(v) = val.parse::<u32>()
                        && (360..=10000).contains(&v)
                    {
                        geom.height = v;
                    }
                }
                "maximized" => {
                    geom.maximized = val == "true" || val == "1";
                }
                _ => {}
            }
        }
        geom
    }

    fn serialize(&self) -> String {
        let mut out = String::new();
        if let Some(x) = self.x {
            out.push_str(&format!("x={x}\n"));
        }
        if let Some(y) = self.y {
            out.push_str(&format!("y={y}\n"));
        }
        out.push_str(&format!("width={}\n", self.width));
        out.push_str(&format!("height={}\n", self.height));
        out.push_str(&format!("maximized={}\n", self.maximized));
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSettings {
    pub shield_enabled: bool,
    pub app_volume: u8,
    pub app_muted: bool,
    pub download_dir: Option<PathBuf>,
    pub spotdl_enabled: bool,
    pub redesign_enabled: bool,
    pub native_settings_enabled: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            shield_enabled: true,
            app_volume: 100,
            app_muted: false,
            download_dir: None,
            spotdl_enabled: true,
            redesign_enabled: cfg!(target_os = "macos"),
            native_settings_enabled: true,
        }
    }
}

impl AppSettings {
    pub fn load(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        Self::parse(&raw)
    }

    pub fn save(&self, path: &Path) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, self.serialize());
    }

    fn parse(raw: &str) -> Self {
        let mut s = Self::default();
        for line in raw.lines() {
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let val = val.trim();
            match key {
                "shield_enabled" => s.shield_enabled = val == "true" || val == "1",
                "app_volume" => {
                    if let Ok(v) = val.parse::<u8>() {
                        s.app_volume = v.min(100);
                    }
                }
                "app_muted" => s.app_muted = val == "true" || val == "1",
                "download_dir" => {
                    if !val.is_empty() {
                        s.download_dir = Some(PathBuf::from(val));
                    }
                }
                "spotdl_enabled" => s.spotdl_enabled = val == "true" || val == "1",
                "redesign_enabled" => s.redesign_enabled = val == "true" || val == "1",
                "native_settings_enabled" => s.native_settings_enabled = val == "true" || val == "1",
                _ => {}
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            s.redesign_enabled = false;
        }
        s
    }

    fn serialize(&self) -> String {
        let mut out = format!(
            "shield_enabled={}\napp_volume={}\napp_muted={}\nspotdl_enabled={}\nredesign_enabled={}\nnative_settings_enabled={}\n",
            self.shield_enabled,
            self.app_volume,
            self.app_muted,
            self.spotdl_enabled,
            self.redesign_enabled,
            self.native_settings_enabled
            "shield_enabled={}\napp_volume={}\napp_muted={}\nspotdl_enabled={}\n",
            self.shield_enabled, self.app_volume, self.app_muted, self.spotdl_enabled,
        );
        if let Some(dir) = &self.download_dir {
            out.push_str(&format!("download_dir={}\n", dir.display()));
        }
        out
    }
}

pub fn app_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local_app_data).join("RustMySpotify");
    }

    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(xdg).join("rustmyspotify");
    }

    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("rustmyspotify");
    }

    std::env::temp_dir().join("RustMySpotify")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_geometry() {
        let original = WindowGeometry {
            x: Some(120),
            y: Some(80),
            width: 1440,
            height: 900,
            maximized: true,
        };
        let parsed = WindowGeometry::parse(&original.serialize());
        assert_eq!(parsed, original);
    }

    #[test]
    fn rejects_invalid_geometry_values() {
        let parsed = WindowGeometry::parse("x=-99999\ny=50\nwidth=10\nheight=500\nmaximized=yes");
        assert_eq!(parsed.x, None);
        assert_eq!(parsed.y, Some(50));
        assert_eq!(parsed.width, WindowGeometry::default().width);
        assert_eq!(parsed.height, 500);
        assert!(!parsed.maximized);
    }

    #[test]
    fn roundtrip_and_clamp_app_settings() {
        let original = AppSettings {
            shield_enabled: false,
            app_volume: 65,
            app_muted: true,
            download_dir: Some(PathBuf::from("C:\\Music\\Spotify")),
            spotdl_enabled: false,
            redesign_enabled: false,
            native_settings_enabled: false,
        };
        assert_eq!(AppSettings::parse(&original.serialize()), original);

        let clamped = AppSettings::parse(
            "shield_enabled=1\napp_volume=250\napp_muted=false\nredesign_enabled=false\n",
        );
        assert!(clamped.shield_enabled);
        assert_eq!(clamped.app_volume, 100);
        assert!(!clamped.app_muted);
        assert!(clamped.spotdl_enabled);
        assert_eq!(clamped.redesign_enabled, cfg!(target_os = "macos"));
        assert!(clamped.native_settings_enabled);
        assert!(!AppSettings::parse("redesign_enabled=false\n").redesign_enabled);
        assert_eq!(
            AppSettings::parse("redesign_enabled=true\n").redesign_enabled,
            cfg!(target_os = "macos")
        );
    }
}
