use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::sha256;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const GITHUB_API_HOST: &str = "api.github.com";
const GITHUB_RELEASES_PATH: &str = "/repos/yvs1n/rustmyspotify/releases/latest";
const RELEASE_DOWNLOAD_PREFIX: &str = "https://github.com/yvs1n/rustmyspotify/releases/download/";
const CHECKSUMS_ASSET: &str = "SHA256SUMS.txt";

/// Guards against a startup check and a tray-triggered check writing the
/// staged binary/checksum at the same time.
static UPDATE_CHECK_ACTIVE: AtomicBool = AtomicBool::new(false);

struct UpdateCheckGuard;

impl UpdateCheckGuard {
    fn acquire() -> Option<Self> {
        UPDATE_CHECK_ACTIVE
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| Self)
    }
}

impl Drop for UpdateCheckGuard {
    fn drop(&mut self) {
        UPDATE_CHECK_ACTIVE.store(false, Ordering::Release);
    }
}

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
    let _check_guard = UpdateCheckGuard::acquire()?;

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

    let binary = http_get_bytes(&release.download_url)?;
    if !is_valid_binary(&binary) {
        return None;
    }
    let actual_sha256 = sha256::hex_digest(&binary);
    if !actual_sha256.eq_ignore_ascii_case(&expected_sha256) {
        return None;
    }

    let exe = std::env::current_exe().ok()?;
    let staged_path = staged_sibling(&exe, "new");
    let checksum_path = checksum_sibling(&staged_path);

    // The checksum sidecar is written first: `apply_staged_update` refuses to
    // swap a staged binary that has no matching recorded digest.
    if fs::write(&checksum_path, expected_sha256.as_bytes()).is_err() {
        return None;
    }
    if fs::write(&staged_path, binary).is_err() {
        let _ = fs::remove_file(&checksum_path);
        return None;
    }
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

/// Re-validates the staged binary immediately before swapping it in. The file
/// may have sat on disk for hours between download and apply, so header, size
/// and recorded digest are checked again against fresh bytes from disk.
fn staged_update_is_valid(staged_path: &Path) -> bool {
    let Ok(expected) = fs::read_to_string(checksum_sibling(staged_path)) else {
        return false;
    };
    let expected = expected.trim();
    if !is_sha256_hex(expected) {
        return false;
    }
    let Ok(bytes) = fs::read(staged_path) else {
        return false;
    };
    is_valid_binary(&bytes) && sha256::hex_digest(&bytes).eq_ignore_ascii_case(expected)
}

pub fn apply_staged_update(staged_path: &Path, relaunch: bool) -> bool {
    let Ok(current_exe) = std::env::current_exe() else {
        return false;
    };
    if !staged_update_is_valid(staged_path) {
        let _ = fs::remove_file(checksum_sibling(staged_path));
        let _ = fs::remove_file(staged_path);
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

    let _ = fs::remove_file(checksum_sibling(staged_path));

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

fn checksum_sibling(staged_path: &Path) -> PathBuf {
    let mut name = staged_path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(".sha256");
    staged_path.with_file_name(name)
}

fn asset_name_from_url(url: &str) -> Option<&str> {
    let name = url.rsplit('/').next()?;
    (!name.is_empty()).then_some(name)
}

fn checksums_url_for(download_url: &str) -> Option<String> {
    let (base, _) = download_url.rsplit_once('/')?;
    Some(format!("{base}/{CHECKSUMS_ASSET}"))
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Parses `sha256sum` output (`<hex>  <name>`, `*` marker optional) and
/// returns the digest recorded for `asset_name`.
fn sha256_for_asset(checksums: &[u8], asset_name: &str) -> Option<String> {
    let text = std::str::from_utf8(checksums).ok()?;
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        let (Some(hash), Some(name)) = (fields.next(), fields.next()) else {
            continue;
        };
        let name = name.strip_prefix('*').unwrap_or(name);
        let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
        if name == asset_name && is_sha256_hex(hash) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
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

pub fn expected_asset_name() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "rustmyspotify.exe"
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
    parse_release_json_for_asset(json, expected_asset_name())
}

pub fn parse_release_json_for_asset(json: &str, suffix: &str) -> Option<ReleaseInfo> {
    let tag_name = extract_json_string(json, "\"tag_name\"")?;
    let version = tag_name.trim_start_matches('v').to_string();

    let mut search_from = 0usize;
    let needle = "\"browser_download_url\"";
    while let Some(rel_idx) = json[search_from..].find(needle) {
        let abs_idx = search_from + rel_idx;
        if let Some(url) = extract_json_string(&json[abs_idx..], needle) {
            let lower = url.to_ascii_lowercase();
            let is_expected_asset = lower.rsplit('/').next().is_some_and(|name| name == suffix);
            if lower.starts_with(RELEASE_DOWNLOAD_PREFIX) && is_expected_asset {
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
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect,
        WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData,
        WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    };
    use windows::core::PCWSTR;

    // WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP (winhttp.h).
    // Release downloads redirect to objects.githubusercontent.com; that is
    // HTTPS, but a redirect down to plain HTTP must never be followed.
    const REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP: u32 = 1;

    let rest = url.strip_prefix("https://")?;
    let (host, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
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

        let policy = REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP.to_le_bytes();
        let _ = WinHttpSetOption(
            Some(session.0),
            WINHTTP_OPTION_REDIRECT_POLICY,
            Some(&policy),
        );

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

        WinHttpSendRequest(
            request.0,
            Some(&headers_w[..headers_w.len() - 1]),
            None,
            0,
            0,
            0,
        )
        .ok()?;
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
            if WinHttpReadData(
                request.0,
                buf.as_mut_ptr() as *mut _,
                buf.len() as u32,
                &mut read,
            )
            .is_err()
            {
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
            "--proto-redir",
            "=https",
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
            parse_release_json_for_asset(sample, "rustmyspotify.exe")
                .unwrap()
                .download_url,
            "https://github.com/yvs1n/rustmyspotify/releases/download/v0.2.0/rustmyspotify.exe"
        );
        assert_eq!(
            parse_release_json_for_asset(sample, "rustmyspotify-macos-arm64")
                .unwrap()
                .download_url,
            "https://github.com/yvs1n/rustmyspotify/releases/download/v0.2.0/rustmyspotify-macos-arm64"
        );
        assert_eq!(
            parse_release_json_for_asset(sample, "rustmyspotify-linux-x64")
                .unwrap()
                .download_url,
            "https://github.com/yvs1n/rustmyspotify/releases/download/v0.2.0/rustmyspotify-linux-x64"
        );
        assert!(parse_release_json_for_asset(sample, "installer.exe").is_none());
        assert!(parse_release_json_for_asset(sample, "rustmyspotify.exe").is_some());
    }

    #[test]
    fn derives_checksums_url_from_asset_url() {
        assert_eq!(
            checksums_url_for(
                "https://github.com/yvs1n/rustmyspotify/releases/download/v0.3.0/rustmyspotify.exe"
            )
            .unwrap(),
            "https://github.com/yvs1n/rustmyspotify/releases/download/v0.3.0/SHA256SUMS.txt"
        );
        assert!(asset_name_from_url("https://example.com/v0.3.0/rustmyspotify.exe").is_some());
        assert!(checksums_url_for("not-a-url").is_none());
    }

    #[test]
    fn finds_asset_digest_in_sha256sums_output() {
        let sums = b"ad84479a2d63ac462094c43501e4829e5c106b8d467409ebf972355989794d13  RustMySpotify-win64.zip\n\
3D0FDF3DAD7D28601758B7820347D5185DDEC94E5CA99884CE6D215B086ADD53  rustmyspotify.exe\n\
248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1 *./rustmyspotify-macos-arm64\n";

        assert_eq!(
            sha256_for_asset(sums, "rustmyspotify.exe").unwrap(),
            "3d0fdf3dad7d28601758b7820347d5185ddec94e5ca99884ce6d215b086add53"
        );
        assert!(sha256_for_asset(sums, "rustmyspotify-macos-arm64").is_some());
        assert!(sha256_for_asset(sums, "Myrustmyspotify.exe").is_none());
        assert!(sha256_for_asset(sums, "missing.zip").is_none());
        assert!(sha256_for_asset(b"\xff\xfe", "rustmyspotify.exe").is_none());
    }

    #[test]
    fn validates_staged_update_against_recorded_digest() {
        let dir = unique_temp_dir("staged");
        let staged = dir.join("rustmyspotify.exe.new");
        let bytes = platform_valid_binary();
        fs::write(&staged, &bytes).unwrap();
        let sidecar = checksum_sibling(&staged);

        assert!(
            !staged_update_is_valid(&staged),
            "missing sidecar must fail"
        );

        fs::write(&sidecar, sha256::hex_digest(&bytes)).unwrap();
        assert!(staged_update_is_valid(&staged));

        let mut tampered = bytes;
        tampered[100] ^= 0xFF;
        fs::write(&staged, &tampered).unwrap();
        assert!(
            !staged_update_is_valid(&staged),
            "tampered payload must fail"
        );

        fs::write(&staged, platform_valid_binary()).unwrap();
        fs::write(&sidecar, "not-a-digest").unwrap();
        assert!(
            !staged_update_is_valid(&staged),
            "malformed digest must fail"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    fn unique_temp_dir(label: &str) -> PathBuf {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "rustmyspotify-updater-test-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn platform_valid_binary() -> Vec<u8> {
        let mut bytes = vec![0u8; 100_000];
        #[cfg(target_os = "windows")]
        bytes[..2].copy_from_slice(b"MZ");
        #[cfg(target_os = "linux")]
        bytes[..4].copy_from_slice(b"\x7FELF");
        #[cfg(target_os = "macos")]
        bytes[..4].copy_from_slice(&[0xCF, 0xFA, 0xED, 0xFE]);
        bytes
    }
}
