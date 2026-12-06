<div align="center">

<h1>RustMySpotify</h1>

<p>
  <strong>A lightweight, standalone desktop Spotify client built in Rust + native Windows WebView2.</strong><br/>
  Zero browser chrome. Brave-powered ad blocking. Taskbar hover controls. Per-app volume mixer. Auto-updates.
</p>

<p>
  <a href="https://github.com/yvs1n/rustmyspotify/releases/latest">
    <img src="https://img.shields.io/github/v/release/yvs1n/rustmyspotify?style=for-the-badge&color=1ed760&labelColor=121212" alt="Latest Release" />
  </a>
  <a href="https://github.com/yvs1n/rustmyspotify/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/yvs1n/rustmyspotify/ci.yml?branch=main&style=for-the-badge&label=CI&labelColor=121212" alt="CI Status" />
  </a>
  <img src="https://img.shields.io/badge/Rust-2024-orange?style=for-the-badge&logo=rust&labelColor=121212" alt="Rust 2024" />
  <img src="https://img.shields.io/badge/Windows-WebView2-0078D4?style=for-the-badge&logo=windows&labelColor=121212" alt="Windows WebView2" />
</p>

<p>
  <a href="https://yvs1n.github.io/rustmyspotify/"><strong>Landing Page</strong></a>
  &bull;
  <a href="https://github.com/yvs1n/rustmyspotify/releases/latest"><strong>Download Latest</strong></a>
  &bull;
  <a href="#features"><strong>Features</strong></a>
  &bull;
  <a href="#build-from-source"><strong>Build from Source</strong></a>
</p>

</div>

---

## Why RustMySpotify?

Instead of bundling a 200+ MB Chromium/Electron runtime, **RustMySpotify** builds a minimal native Rust shell (`tao` + `wry`) on top of Windows' built-in Edge WebView2 runtime:

- **Widevine DRM included natively** via Edge WebView2 so Spotify playback works out of the box.
- **Looks & feels standalone:** Frameless 38px `#000000` custom titlebar, Windows 11 rounded corners, no URL bar, no browser tabs, no Edge context menus, and no accidental browser hotkeys (`F3`, `F5`, `F12`, `Ctrl+P`, `Ctrl+U`).
- **Low memory footprint:** Rewrites 640px Spotify covers down to 300px (with automatic fallback), caps renderer/cache budgets, and drops WebView2 to `MemoryUsageLevel::Low` whenever minimized or hidden to tray.
- **Zero telemetry:** Your session, preferences, and Widevine state live locally in `%LOCALAPPDATA%\RustMySpotify\profile`.

---

## Features

| Feature | Details |
| :--- | :--- |
| **Brave Ad Shield (`adblock-rust`)** | Uses Brave's official Rust filter engine inside WebView2 `WebResourceRequested` (`https://*` & `http://*` only, skipping `blob:` audio streams). Caches compiled FlatBuffers in `adblock.dat`, returns instant `200 {}` / silent media for ad endpoints, injects cosmetic CSS, and skips active ad breaks. |
| **Unified Titlebar Controls** | **Download (`spotdl`)**, **Ad Shield** badge + toggle, and **App Volume** slider sit neatly beside **Minimize**, **Maximize**, and **Close**—never overlapping Spotify's top header. |
| **Windows Taskbar Hover Controls** | `ITaskbarList3` thumbnail toolbar with **Previous**, **Play / Pause**, **Next**, **Volume Down (-10%)**, **Mute / Unmute**, and **Volume Up (+10%)** synced live. |
| **Per-App Volume Mixer (WASAPI)** | Controls the Windows Volume Mixer level (`0–100%`) and mute state for `rustmyspotify.exe` and its child WebView2 audio processes, independent of Spotify's player volume. |
| **One-Click `spotdl` Downloader** | Open any track, playlist, album, artist, episode, or show, click **Download**, pick a save folder, and `cmd.exe` launches running `spotdl` cleanly. |
| **Automatic GitHub Updates** | Checks GitHub Releases in the background via native WinHTTP, stages new `.exe` releases silently, and lets you restart immediately or apply automatically on exit. |
| **System Tray & Single Instance** | Left-click tray to show/hide; right-click for playback, app volume presets, Shield toggle, custom filters, and updates. Re-launching focuses the running window. |

---

## Quick Start

1. Download **`RustMySpotify-win64.zip`** (or standalone **`rustmyspotify.exe`**) from the [Latest Release](https://github.com/yvs1n/rustmyspotify/releases/latest).
2. Run `rustmyspotify.exe` and sign in to Spotify.
3. *(Optional)* Install [`spotdl`](https://github.com/spotDL/spotify-downloader) (`pip install spotdl`) to enable one-click downloads from the titlebar.

> **Verification:** Every GitHub Release is built cleanly on `windows-latest` via [`.github/workflows/release.yml`](.github/workflows/release.yml) and published with `SHA256SUMS.txt`.

---

## Shortcuts & Customization

| Shortcut / Flag | Action |
| :--- | :--- |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>&uarr;</kbd> / <kbd>&darr;</kbd> | Increase / decrease App Volume by 5% |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>M</kbd> | Mute / unmute app audio |
| `--devtools` | Launch with WebView2 DevTools &amp; context menus enabled |

### Custom Filter Rules

Edit `%LOCALAPPDATA%\RustMySpotify\filters.txt` (or click **Edit Custom Filters...** in the tray menu) using standard Brave / Adblock Plus / uBlock syntax, then click **Reload Filters**.

---

## Build from Source

Requires Rust (2024 edition) and Windows 10/11 (Edge WebView2 Runtime is pre-installed on Windows 11 and most Windows 10 systems).

```powershell
cargo test
cargo build --release
```

Run the compiled binary:

```powershell
.\target\release\rustmyspotify.exe
```

*(If building locally with `x86_64-pc-windows-gnullvm`, `build.rs` automatically embeds the multi-size `.res` app icon and copies `WebView2Loader.dll` beside the binary.)*

---

## Cutting a Release

Push a semver tag (`v*`) to trigger the automated Windows release build & upload:

```powershell
git tag v0.1.0
git push origin v0.1.0
```
