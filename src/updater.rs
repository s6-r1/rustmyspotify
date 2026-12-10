use std::fs;
use std::path::{Path, PathBuf};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const GITHUB_API_HOST: &str = "api.github.com";
const GITHUB_RELEASES_PATH: &str = "/repos/yvs1n/rustmyspotify/releases/latest";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub download_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedUpdate {
    pub version: String,
    pub staged_path: PathBuf,
}

pub fn cleanup_old_binary() {
    let staged = staged_update_path();
    if staged.exists() {
        let _ = fs::remove_file(&staged);
    }

    let marker = cleanup_marker_path();
    if !marker.exists() {
        return;
    }
    let _ = fs::remove_file(&marker);

    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let old_path = staged_sibling(&exe, "old");
    if old_path.exists() {
        let _ = fs::remove_file(old_path);
    }
}

pub fn check_and_stage_update() -> Option<StagedUpdate> {
    let body = http_get_bytes(&format!("https://{GITHUB_API_HOST}{GITHUB_RELEASES_PATH}"))?;
    let json = String::from_utf8(body).ok()?;
    let release = parse_release_json(&json)?;
    if !is_newer_version(CURRENT_VERSION, &release.version) {
        return None;
    }

    let staged_path = staged_update_path();
    if let Some(parent) = staged_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let binary = http_get_bytes(&release.download_url)?;

    if !is_valid_binary(&binary) {
        return None;
    }

    fs::write(&staged_path, binary).ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&staged_path, fs::Permissions::from_mode(0o755));
    }

    Some(StagedUpdate {
        version: release.version,
        staged_path,
    })
}

pub fn apply_staged_update(staged_path: &Path, relaunch: bool) -> bool {
    let Ok(current_exe) = std::env::current_exe() else {
        return false;
    };
    if !staged_path.is_file() {
        return false;
    }

    let backup_exe = staged_sibling(&current_exe, "old");
    let _ = fs::remove_file(&backup_exe);

    if fs::rename(&current_exe, &backup_exe).is_err() {
        return false;
    }

    if fs::rename(staged_path, &current_exe).is_err() {
        if fs::copy(staged_path, &current_exe).is_err() {
            let _ = fs::rename(&backup_exe, &current_exe);
            return false;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&current_exe, fs::Permissions::from_mode(0o755));
        }
        let _ = fs::remove_file(staged_path);
    }

    let marker = cleanup_marker_path();
    if let Some(parent) = marker.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&marker, b"1");

    if relaunch {
        let _ = std::process::Command::new(&current_exe).spawn();
    }
    true
}

fn staged_update_path() -> PathBuf {
    crate::state::app_data_dir().join("rustmyspotify.new")
}

fn cleanup_marker_path() -> PathBuf {
    crate::state::app_data_dir().join(".pending_old_cleanup")
}

fn staged_sibling(exe: &Path, suffix: &str) -> PathBuf {
    let name = exe
        .file_name()
        .map(|n| format!("{}.{suffix}", n.to_string_lossy()))
        .unwrap_or_else(|| format!("rustmyspotify.{suffix}"));
    exe.with_file_name(name)
}

fn is_valid_binary(bytes: &[u8]) -> bool {
    if bytes.len() < 100_000 {
        return false;
    }
    #[cfg(target_os = "windows")]
    {
        &bytes[..2] == b"MZ"
    }
    #[cfg(target_os = "linux")]
    {
        &bytes[..4] == b"\x7FELF"
    }
    #[cfg(target_os = "macos")]
    {
        matches!(
            &bytes[..4],
            [0xFE, 0xED, 0xFA, 0xCF]
                | [0xCF, 0xFA, 0xED, 0xFE]
                | [0xCA, 0xFE, 0xBA, 0xBE]
                | [0xBE, 0xBA, 0xFE, 0xCA]
        )
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        true
    }
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let clean = raw.trim().strip_prefix('v').unwrap_or(raw.trim());
    let core = clean.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

pub fn expected_asset_suffix() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        ".exe"
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        "rustmyspotify-macos-arm64"
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        "rustmyspotify-macos-x64"
    }
    #[cfg(target_os = "linux")]
    {
        "rustmyspotify-linux-x64"
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        "rustmyspotify"
    }
}

pub fn parse_release_json(json: &str) -> Option<ReleaseInfo> {
    parse_release_json_for_suffix(json, expected_asset_suffix())
}

pub fn parse_release_json_for_suffix(json: &str, suffix: &str) -> Option<ReleaseInfo> {
    let tag_name = extract_json_string(json, "\"tag_name\"")?;
    let version = tag_name.trim_start_matches('v').to_string();

    let mut search_from = 0usize;
    let needle = "\"browser_download_url\"";
    while let Some(rel_idx) = json[search_from..].find(needle) {
        let abs_idx = search_from + rel_idx;
        if let Some(url) = extract_json_string(&json[abs_idx..], needle) {
            let lower = url.to_ascii_lowercase();
            if lower.starts_with("https://") && lower.ends_with(suffix) {
                return Some(ReleaseInfo {
                    version,
                    download_url: url,
                });
            }
        }
        search_from = abs_idx + needle.len();
    }
    None
}

fn extract_json_string(slice: &str, key: &str) -> Option<String> {
    let key_pos = slice.find(key)?;
    let after_key = &slice[key_pos + key.len()..];
    let colon_pos = after_key.find(':')?;
    let after_colon = after_key[colon_pos + 1..].trim_start();
    if !after_colon.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = after_colon[1..].chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => out.push(other),
            },
            other => out.push(other),
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn http_get_bytes(url: &str) -> Option<Vec<u8>> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Networking::WinHttp::{
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY,
        WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
        WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    };
    use windows::core::PCWSTR;

    let rest = url.strip_prefix("https://")?;
    let (host, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    let agent = to_wide(&format!("RustMySpotify/{CURRENT_VERSION}"));
    let host_w = to_wide(host);
    let verb_w = to_wide("GET");
    let path_w = to_wide(path);
    let headers_w = to_wide("Accept: application/vnd.github+json\r\n");

    struct HandleGuard(*mut core::ffi::c_void);
    impl Drop for HandleGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let _ = WinHttpCloseHandle(self.0);
                }
            }
        }
    }

    unsafe {
        let session = HandleGuard(WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            None,
            None,
            0,
        ));
        if session.0.is_null() {
            return None;
        }

        let policy = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS.to_le_bytes();
        let _ = WinHttpSetOption(Some(session.0), WINHTTP_OPTION_REDIRECT_POLICY, Some(&policy));

        let connect = HandleGuard(WinHttpConnect(session.0, PCWSTR(host_w.as_ptr()), 443, 0));
        if connect.0.is_null() {
            return None;
        }

        let request = HandleGuard(WinHttpOpenRequest(
            connect.0,
            PCWSTR(verb_w.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            None,
            None,
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ));
        if request.0.is_null() {
            return None;
        }

        WinHttpSendRequest(request.0, Some(&headers_w[..headers_w.len() - 1]), None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).ok()?;

        let mut status: u32 = 0;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            None,
            Some(&mut status as *mut u32 as *mut _),
            &mut status_len,
            std::ptr::null_mut(),
        )
        .ok()?;
        if status != 200 {
            return None;
        }

        let mut body = Vec::new();
        let mut buf = [0u8; 16384];
        loop {
            let mut read: u32 = 0;
            if WinHttpReadData(request.0, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut read).is_err() {
                return None;
            }
            if read == 0 {
                break;
            }
            body.extend_from_slice(&buf[..read as usize]);
            if body.len() > 64 * 1024 * 1024 {
                return None;
            }
        }
        Some(body)
    }
}

#[cfg(not(target_os = "windows"))]
fn http_get_bytes(url: &str) -> Option<Vec<u8>> {
    if !url.starts_with("https://") {
        return None;
    }
    let out = std::process::Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "30",
            "-H",
            &format!("User-Agent: RustMySpotify/{CURRENT_VERSION}"),
            url,
        ])
        .output()
        .ok()?;
    if !out.status.success() || out.stdout.len() > 64 * 1024 * 1024 {
        return None;
    }
    Some(out.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_tags_correctly() {
        assert!(is_newer_version("0.1.0", "0.2.0"));
        assert!(is_newer_version("0.1.0", "v0.1.1"));
        assert!(is_newer_version("0.1.9", "1.0.0"));
        assert!(!is_newer_version("0.2.0", "0.2.0"));
        assert!(!is_newer_version("0.2.0", "v0.1.9"));
        assert!(!is_newer_version("0.2.0", "invalid"));
    }

    #[test]
    fn extracts_platform_assets_from_github_release_json() {
        let sample = r#"{
            "tag_name": "v0.2.0",
            "assets": [
                { "browser_download_url": "https://github.com/yvs1n/rustmyspotify/releases/download/v0.2.0/RustMySpotify-win64.zip" },
                { "browser_download_url": "https://github.com/yvs1n/rustmyspotify/releases/download/v0.2.0/rustmyspotify.exe" },
                { "browser_download_url": "https://github.com/yvs1n/rustmyspotify/releases/download/v0.2.0/rustmyspotify-macos-arm64" },
                { "browser_download_url": "https://github.com/yvs1n/rustmyspotify/releases/download/v0.2.0/rustmyspotify-macos-x64" },
                { "browser_download_url": "https://github.com/yvs1n/rustmyspotify/releases/download/v0.2.0/rustmyspotify-linux-x64" }
            ]
        }"#;

        assert_eq!(
            parse_release_json_for_suffix(sample, ".exe")
                .unwrap()
                .download_url,
            "https://github.com/yvs1n/rustmyspotify/releases/download/v0.2.0/rustmyspotify.exe"
        );
        assert_eq!(
            parse_release_json_for_suffix(sample, "rustmyspotify-macos-arm64")
                .unwrap()
                .download_url,
            "https://github.com/yvs1n/rustmyspotify/releases/download/v0.2.0/rustmyspotify-macos-arm64"
        );
        assert_eq!(
            parse_release_json_for_suffix(sample, "rustmyspotify-linux-x64")
                .unwrap()
                .download_url,
            "https://github.com/yvs1n/rustmyspotify/releases/download/v0.2.0/rustmyspotify-linux-x64"
        );
    }
}
