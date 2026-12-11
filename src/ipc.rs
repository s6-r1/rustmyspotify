use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedbackKind {
    Bug,
    Feature,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IpcCommand {
    Retry,
    BarReady,
    BarToggleVol,
    BarDlClick,
    FocusSpotify,
    FocusBar,
    KbdPlayPause,
    KbdNext,
    KbdPrev,
    KbdSeekBack,
    KbdSeekFwd,
    KbdSearch,
    KbdHelp,
    NavBack,
    NavForward,
    DlReady(bool),
    UpdateApply,
    WinDrag,
    WinMinimize,
    WinMaximize,
    WinClose,
    AdSkipped,
    SpotdlDownload(String),
    SpotdlDisable,
    SpotdlToggle,
    StatePlaying,
    StatePaused,
    AccountTier(String),
    ShieldToggle,
    MuteToggle,
    VolumeSet(u8),
    VolumeDelta(i16),
    Toast(String),
    OpenFeedback { kind: FeedbackKind, capture: bool },
    FeedbackCaptureUrl(String),
    FeedbackOpenUrl(String),
    UiReady,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseIpcError(pub String);

impl std::fmt::Display for ParseIpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "unknown IPC message: {}", self.0)
    }
}

impl std::error::Error for ParseIpcError {}

impl FromStr for IpcCommand {
    type Err = ParseIpcError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let cmd = match raw {
            "retry" => Self::Retry,
            "bar:ready" => Self::BarReady,
            "bar:toggle_vol" => Self::BarToggleVol,
            "bar:dl_click" => Self::BarDlClick,
            "nav:focus_spotify" => Self::FocusSpotify,
            "nav:focus_bar" => Self::FocusBar,
            "kbd:play_pause" => Self::KbdPlayPause,
            "kbd:next" => Self::KbdNext,
            "kbd:prev" => Self::KbdPrev,
            "kbd:seek_back" => Self::KbdSeekBack,
            "kbd:seek_fwd" => Self::KbdSeekFwd,
            "kbd:search" => Self::KbdSearch,
            "kbd:help" => Self::KbdHelp,
            "nav:back" => Self::NavBack,
            "nav:forward" => Self::NavForward,
            "dl:ready:1" => Self::DlReady(true),
            "dl:ready:0" => Self::DlReady(false),
            "update:apply" => Self::UpdateApply,
            "win:drag" => Self::WinDrag,
            "win:minimize" => Self::WinMinimize,
            "win:maximize" => Self::WinMaximize,
            "win:close" => Self::WinClose,
            "ad:skipped" => Self::AdSkipped,
            "spotdl:disable" => Self::SpotdlDisable,
            "spotdl:toggle" => Self::SpotdlToggle,
            "state:playing" => Self::StatePlaying,
            "state:paused" => Self::StatePaused,
            "account:premium" => Self::AccountTier("premium".to_string()),
            "account:free" => Self::AccountTier("free".to_string()),
            "shield:toggle" => Self::ShieldToggle,
            "mute:toggle" => Self::MuteToggle,
            "open:feedback" => Self::OpenFeedback {
                kind: FeedbackKind::Feature,
                capture: false,
            },
            "feedback:bug" => Self::OpenFeedback {
                kind: FeedbackKind::Bug,
                capture: true,
            },
            "feedback:feature" => Self::OpenFeedback {
                kind: FeedbackKind::Feature,
                capture: false,
            },
            "ui:ready" => Self::UiReady,
            _ => {
                if let Some(url) = raw.strip_prefix("spotdl:") {
                    return Ok(Self::SpotdlDownload(url.to_string()));
                }
                if let Some(val_str) = raw.strip_prefix("volume:") {
                    let v = val_str
                        .trim()
                        .parse::<u8>()
                        .map_err(|_| ParseIpcError(raw.to_string()))?;
                    return Ok(Self::VolumeSet(v.min(100)));
                }
                if let Some(delta_str) = raw.strip_prefix("volume_delta:") {
                    let delta = delta_str
                        .trim()
                        .parse::<i16>()
                        .map_err(|_| ParseIpcError(raw.to_string()))?;
                    return Ok(Self::VolumeDelta(delta.clamp(-100, 100)));
                }
                if let Some(msg) = raw.strip_prefix("toast:") {
                    return Ok(Self::Toast(msg.to_string()));
                }
                if let Some(url) = raw.strip_prefix("feedback_capture:") {
                    return Ok(Self::FeedbackCaptureUrl(url.to_string()));
                }
                if let Some(url) = raw.strip_prefix("feedback_open:") {
                    return Ok(Self::FeedbackOpenUrl(url.to_string()));
                }
                return Err(ParseIpcError(raw.to_string()));
            }
        };
        Ok(cmd)
    }
}

fn pct_encode_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for &b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn build_github_issue_url(
    kind: FeedbackKind,
    os: &str,
    version: &str,
    tier: &str,
    shield: bool,
    with_screenshot: bool,
) -> String {
    let env = format!(
        "{os}, v{version}, tier={tier}, shield={}",
        if shield { "on" } else { "off" }
    );
    match kind {
        FeedbackKind::Bug => {
            let note = if with_screenshot {
                "_(Window screenshot copied to clipboard — press Ctrl+V below)_"
            } else {
                ""
            };
            format!(
                "https://github.com/yvs1n/rustmyspotify/issues/new?template=bug_report.yml&title={}&summary={}&env={}",
                pct_encode_component("[Bug]: "),
                pct_encode_component(note),
                pct_encode_component(&env),
            )
        }
        FeedbackKind::Feature => format!(
            "https://github.com/yvs1n/rustmyspotify/issues/new?template=feature_request.yml&title={}&solution={}",
            pct_encode_component("[Feature]: "),
            pct_encode_component(&format!("Submitted from RustMySpotify ({env})")),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_static_and_parameterized_commands() {
        assert_eq!("win:close".parse::<IpcCommand>(), Ok(IpcCommand::WinClose));
        assert_eq!(
            "nav:focus_bar".parse::<IpcCommand>(),
            Ok(IpcCommand::FocusBar)
        );
        assert_eq!(
            "volume:150".parse::<IpcCommand>(),
            Ok(IpcCommand::VolumeSet(100))
        );
        assert_eq!(
            "volume_delta:-5".parse::<IpcCommand>(),
            Ok(IpcCommand::VolumeDelta(-5))
        );
        assert_eq!(
            "spotdl:https://open.spotify.com/track/123".parse::<IpcCommand>(),
            Ok(IpcCommand::SpotdlDownload(
                "https://open.spotify.com/track/123".to_string()
            ))
        );
        assert_eq!(
            "feedback:bug".parse::<IpcCommand>(),
            Ok(IpcCommand::OpenFeedback {
                kind: FeedbackKind::Bug,
                capture: true
            })
        );
    }

    #[test]
    fn rejects_unknown_or_invalid_commands() {
        assert!("volume:notanumber".parse::<IpcCommand>().is_err());
        assert!("volume_delta:abc".parse::<IpcCommand>().is_err());
        assert!("unknown:action".parse::<IpcCommand>().is_err());
    }

    #[test]
    fn builds_valid_github_issue_urls() {
        let bug = build_github_issue_url(FeedbackKind::Bug, "windows", "0.3.0", "free", true, true);
        assert!(bug.starts_with(
            "https://github.com/yvs1n/rustmyspotify/issues/new?template=bug_report.yml"
        ));
        assert!(bug.contains("Ctrl%2BV"));

        let feat = build_github_issue_url(
            FeedbackKind::Feature,
            "linux",
            "0.3.0",
            "premium",
            false,
            false,
        );
        assert!(feat.starts_with(
            "https://github.com/yvs1n/rustmyspotify/issues/new?template=feature_request.yml"
        ));
    }
}
