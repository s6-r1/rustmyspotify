use adblock::Engine;
use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use std::fs;
use std::path::{Path, PathBuf};

const CACHE_MAGIC: &[u8; 8] = b"RMSADB02";

const DEFAULT_CUSTOM_FILTERS_TEMPLATE: &str = "\
! RustMySpotify Custom Filters (Brave / Adblock Plus / uBlock syntax)
! Add your own rules or paste EasyList / uBO rules below, then click
! 'Reload Filters' in the system tray menu.
!
! Examples:
! ||example-tracker.com^
! open.spotify.com##.some-banner
";

/// Curated Brave-compatible filter rules focused on Spotify ad/telemetry
/// endpoints (across all regional spclient subdomains) and third-party ad
/// networks while keeping playback, artwork, search, lyrics, and OAuth untouched.
pub const BUILTIN_RULES: &str = r#"
! === Spotify ad & telemetry endpoints (all regional spclient & ad hosts) ===
||adeventtracker.spotify.com^
||ads-fa.spotify.com^
||ads.spotify.com^
||analytics.spotify.com^
||pixel.spotify.com^
||log.spotify.com^
||log2.spotify.com^
||audio-sp-*.spotifycdn.com^
||audio-sp-*.pscdn.co^
||spotify.com/ads/
||spotify.com/ad-logic/
||spotify.com/gabo-receiver-service/
||spotify.com/sponsored-content/
*spclient*.spotify.com/ads/
*spclient*.spotify.com/ad-logic/
*spclient*.spotify.com/gabo-receiver-service/
*spclient*.spotify.com/sponsored-content/
||audio-ak-spotify-com.akamaized.net/ad/
||heads-ak-spotify-com.akamaized.net/ad/
||audio4-ak-spotify-com.akamaized.net/ad/

! === Third-party ad & tracking networks (EasyList / EasyPrivacy core) ===
||doubleclick.net^
||googlesyndication.com^
||googleadservices.com^
||googletagmanager.com^
||google-analytics.com^
||adservice.google.com^
||pagead2.googlesyndication.com^
||adnxs.com^
||pubmatic.com^
||rubiconproject.com^
||openx.net^
||criteo.com^
||criteo.net^
||moatads.com^
||scorecardresearch.com^
||quantserve.com^
||taboola.com^
||outbrain.com^
||demdex.net^
||omtrdc.net^
||2mdn.net^
||adsafeprotected.com^
||serving-sys.com^
||casalemedia.com^
||amazon-adsystem.com^
||branch.io^
||app.link^
||adjust.com^
||appsflyer.com^
||kochava.com^
||sentry.io^
||ingest.sentry.io^
||bugsnag.com^
||newrelic.com^
||nr-data.net^
||hotjar.com^
||mixpanel.com^
||segment.io^
||segment.com^
||amplitude.com^
||clarity.ms^

! === Cosmetic hiding on Spotify Web Player ===
open.spotify.com##[data-testid="ad-slot-container"]
open.spotify.com##[data-testid="billboard-ad"]
open.spotify.com##[data-testid="hpto-ad"]
open.spotify.com##[data-testid="sponsored-playlist-card"]
open.spotify.com##[data-testid="context-item-info-ad"]
open.spotify.com##[aria-label*="Advertisement"]
open.spotify.com##div[class*="ad-slot"]
"#;

/// Minimal valid silent MP3 frame (MPEG1 Layer 3, 32kbps, 44.1kHz) so blocked
/// audio ad streams resolve immediately without stalling the HTML5 audio element.
pub const SILENT_MP3_BYTES: &[u8] = &[
    0xFF, 0xFB, 0x10, 0xC4, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x49, 0x6E, 0x66, 0x6F, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockAction {
    Allow,
    EmptyJson,
    EmptyMedia,
    Deny,
}

pub struct AdblockEngine {
    engine: Engine,
}

impl AdblockEngine {
    pub fn load_or_build(data_dir: &Path) -> Self {
        let _ = fs::create_dir_all(data_dir);
        let filters_path = custom_filters_path(data_dir);
        if !filters_path.exists() {
            let _ = fs::write(&filters_path, DEFAULT_CUSTOM_FILTERS_TEMPLATE);
        }

        let user_rules = fs::read_to_string(&filters_path).unwrap_or_default();
        let digest = fnv1a64(&[BUILTIN_RULES.as_bytes(), b"\n", user_rules.as_bytes()]);
        let cache_path = data_dir.join("adblock.dat");

        if let Some(engine) = Self::try_load_cache(&cache_path, digest) {
            return Self { engine };
        }

        let engine = Self::compile(&user_rules);
        Self::save_cache(&cache_path, digest, &engine);
        Self { engine }
    }

    #[cfg(test)]
    pub fn from_rules_for_test(extra_rules: &str) -> Self {
        Self {
            engine: Self::compile(extra_rules),
        }
    }

    pub fn evaluate_request(
        &self,
        url: &str,
        source_url: &str,
        request_type: &str,
        method: &str,
    ) -> BlockAction {
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            return BlockAction::Allow;
        }
        let Ok(request) = Request::new(url, source_url, request_type, method) else {
            return BlockAction::Allow;
        };
        if !self.engine.check_network_request(&request).should_block() {
            return BlockAction::Allow;
        }

        match request_type {
            "media" => BlockAction::EmptyMedia,
            "xhr" | "fetch" if url.contains("spotify.com") => BlockAction::EmptyJson,
            _ => BlockAction::Deny,
        }
    }

    pub fn cosmetic_css(&self, page_url: &str) -> String {
        let res = self.engine.url_cosmetic_resources(page_url);
        if res.hide_selectors.is_empty() {
            return String::new();
        }
        let mut css = String::new();
        for (idx, selector) in res.hide_selectors.iter().enumerate() {
            if idx > 0 {
                css.push_str(", ");
            }
            css.push_str(selector);
        }
        css.push_str(" { display: none !important; }");
        css
    }

    fn compile(user_rules: &str) -> Engine {
        let mut filter_set = FilterSet::new(false);
        filter_set.add_filter_list(BUILTIN_RULES.to_string(), ParseOptions::default());
        if !user_rules.trim().is_empty() {
            filter_set.add_filter_list(user_rules.to_string(), ParseOptions::default());
        }
        Engine::new_with_filter_set(filter_set)
    }

    fn try_load_cache(cache_path: &Path, expected_digest: u64) -> Option<Engine> {
        let bytes = fs::read(cache_path).ok()?;
        if bytes.len() < 16 || &bytes[..8] != CACHE_MAGIC {
            return None;
        }
        let stored_digest = u64::from_le_bytes(bytes[8..16].try_into().ok()?);
        if stored_digest != expected_digest {
            return None;
        }
        let mut engine = Engine::default();
        engine.deserialize(&bytes[16..]).ok()?;
        Some(engine)
    }

    fn save_cache(cache_path: &Path, digest: u64, engine: &Engine) {
        let serialized = engine.serialize();
        let mut out = Vec::with_capacity(16 + serialized.len());
        out.extend_from_slice(CACHE_MAGIC);
        out.extend_from_slice(&digest.to_le_bytes());
        out.extend_from_slice(&serialized);
        let _ = fs::write(cache_path, out);
    }
}

pub fn custom_filters_path(data_dir: &Path) -> PathBuf {
    data_dir.join("filters.txt")
}

fn fnv1a64(chunks: &[&[u8]]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for chunk in chunks {
        for &byte in *chunk {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_regional_spotify_ads_with_empty_json_and_media() {
        let engine = AdblockEngine::from_rules_for_test("");
        assert_eq!(
            engine.evaluate_request(
                "https://adeventtracker.spotify.com/v1/event",
                "https://open.spotify.com/",
                "xhr",
                "POST",
            ),
            BlockAction::EmptyJson
        );
        assert_eq!(
            engine.evaluate_request(
                "https://gue1-spclient.spotify.com/ad-logic/state",
                "https://open.spotify.com/",
                "fetch",
                "GET",
            ),
            BlockAction::EmptyJson
        );
        assert_eq!(
            engine.evaluate_request(
                "https://gew1-spclient.spotify.com/ads/v2/config",
                "https://open.spotify.com/",
                "xhr",
                "GET",
            ),
            BlockAction::EmptyJson
        );
        assert_eq!(
            engine.evaluate_request(
                "https://audio-sp-lon.spotifycdn.com/ad123.mp3",
                "https://open.spotify.com/",
                "media",
                "GET",
            ),
            BlockAction::EmptyMedia
        );
        assert_eq!(
            engine.evaluate_request(
                "https://securepubads.g.doubleclick.net/gampad/ads",
                "https://open.spotify.com/",
                "script",
                "GET",
            ),
            BlockAction::Deny
        );
    }

    #[test]
    fn preserves_spotify_playback_artwork_and_auth() {
        let engine = AdblockEngine::from_rules_for_test("");
        assert_eq!(
            engine.evaluate_request(
                "https://open.spotify.com/",
                "https://open.spotify.com/",
                "document",
                "GET",
            ),
            BlockAction::Allow
        );
        assert_eq!(
            engine.evaluate_request(
                "https://i.scdn.co/image/ab67616d0000b273abc123",
                "https://open.spotify.com/",
                "image",
                "GET",
            ),
            BlockAction::Allow
        );
        assert_eq!(
            engine.evaluate_request(
                "https://audio-fa.scdn.co/audio/track123",
                "https://open.spotify.com/",
                "media",
                "GET",
            ),
            BlockAction::Allow
        );
        assert_eq!(
            engine.evaluate_request(
                "https://gue1-spclient.spotify.com/track-playback/v1/devices",
                "https://open.spotify.com/",
                "xhr",
                "GET",
            ),
            BlockAction::Allow
        );
        assert_eq!(
            engine.evaluate_request(
                "https://accounts.google.com/o/oauth2/v2/auth",
                "https://accounts.spotify.com/",
                "document",
                "GET",
            ),
            BlockAction::Allow
        );
    }

    #[test]
    fn generates_cosmetic_css_and_supports_custom_rules() {
        let engine = AdblockEngine::from_rules_for_test("||custom-ad-domain.example^");
        assert_eq!(
            engine.evaluate_request(
                "https://cdn.custom-ad-domain.example/banner.js",
                "https://open.spotify.com/",
                "script",
                "GET",
            ),
            BlockAction::Deny
        );
        let css = engine.cosmetic_css("https://open.spotify.com/");
        assert!(css.contains("ad-slot-container"));
        assert!(css.contains("display: none !important"));
    }

    #[test]
    fn flatbuffer_cache_roundtrip_works() {
        let tmp = std::env::temp_dir().join("rustmyspotify_adblock_test");
        let _ = fs::remove_dir_all(&tmp);
        let first = AdblockEngine::load_or_build(&tmp);
        assert_eq!(
            first.evaluate_request(
                "https://doubleclick.net/ad.js",
                "https://open.spotify.com/",
                "script",
                "GET",
            ),
            BlockAction::Deny
        );
        assert!(tmp.join("adblock.dat").is_file());
        let second = AdblockEngine::load_or_build(&tmp);
        assert_eq!(
            second.evaluate_request(
                "https://doubleclick.net/ad.js",
                "https://open.spotify.com/",
                "script",
                "GET",
            ),
            BlockAction::Deny
        );
        let _ = fs::remove_dir_all(&tmp);
    }
}
