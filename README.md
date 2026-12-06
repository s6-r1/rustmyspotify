<div align="center">

<img src="docs/assets/logo-rusted.svg" alt="RustMySpotify rusted Spotify logo" width="112" height="112" />

# RustMySpotify

**A lightweight, native desktop Spotify client built in Rust for Windows, macOS, and Linux.**  
Zero Electron bloat. Dual-layer Brave-powered ad blocking. Taskbar hover controls. Per-app volume mixer. Auto-updates from GitHub Releases.

<p>
<a href="https://github.com/yvs1n/rustmyspotify/releases/latest"><img src="https://img.shields.io/github/v/release/yvs1n/rustmyspotify?style=for-the-badge&color=1DB954&label=RELEASE" alt="Latest Release"/></a> <a href="https://github.com/yvs1n/rustmyspotify/actions/workflows/ci.yml"><img src="https://github.com/yvs1n/rustmyspotify/actions/workflows/ci.yml/badge.svg?style=for-the-badge" alt="CI Status"/></a> <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-2024-DE722B?style=for-the-badge&logo=rust&logoColor=white" alt="Built with Rust 2024"/></a> <img src="https://img.shields.io/badge/Platforms-Windows%20%E2%80%A2%20macOS%20%E2%80%A2%20Linux-181818?style=for-the-badge" alt="Windows, macOS, and Linux"/> <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-4D4D4D?style=for-the-badge" alt="MIT License"/></a>
</p>

<img src="docs/assets/app-showcase.png" alt="RustMySpotify desktop client running with custom rusted titlebar controls" width="900" />

</div>

---

## Why RustMySpotify?

Instead of bundling a separate copy of Chromium like Electron apps, **RustMySpotify** compiles down to a single native Rust executable powered by your OS's built-in web runtime (`WebView2` on Windows, `WKWebView` on macOS, `WebKitGTK 4.1` on Linux):

- **Brave-Powered Dual-Layer Ad Blocker:** Uses Brave's Rust [`adblock`](https://crates.io/crates/adblock) filter engine at the native network layer to cancel telemetry, beacons, and Spotify ad hosts before requests fire—paired with DOM cleanup and audio-ad skipping fallback.
- **Custom Borderless Titlebar:** Displays the rusted Spotify emblem, optional live ad-block shield counter, a per-app volume slider (`0%–100%`), a one-click `spotdl` download button, and a settings popover without stealing player height.

<div align="center">
<img src="docs/assets/controls-showcase.png" alt="RustMySpotify custom titlebar close-up with shield counter, volume control, download trigger, and window buttons" width="840" />
</div>

- **Taskbar Hover & Media Keys:** Native Windows taskbar thumbnail toolbar buttons (**Previous**, **Play/Pause**, **Next**, **Mute**) plus OS hardware media key integration.
- **Per-App Volume Control:** Adjusts the application volume cleanly through Windows Core Audio (`IAudioSessionControl` / `ISimpleAudioVolume`) on Windows or HTML5 media gain on macOS & Linux.
- **One-Click `spotdl` Downloads:** Click **Download** on any open track, album, or playlist, pick a destination folder with your native OS file dialog, and RustMySpotify launches a terminal running `spotdl` into that directory.
- **Artwork Downscaling:** Automatically scales down oversized `i.scdn.co` artwork requests to cut RAM and bandwidth consumption.
- **Automatic GitHub Release Updates:** Checks `releases/latest` in the background, validates the OS-specific binary payload (`MZ` PE / Mach-O / ELF), stages it cleanly, and swaps on exit.

---

## Downloads

Prebuilt binaries and archives for all three desktop operating systems are published automatically on [GitHub Releases](https://github.com/yvs1n/rustmyspotify/releases/latest):

| Platform | Runtime | Release Asset |
| :--- | :--- | :--- |
| **Windows (x64)** | Edge WebView2 (built-in) | [`RustMySpotify-win64.zip`](https://github.com/yvs1n/rustmyspotify/releases/latest/download/RustMySpotify-win64.zip) / [`rustmyspotify.exe`](https://github.com/yvs1n/rustmyspotify/releases/latest/download/rustmyspotify.exe) |
| **macOS (Apple Silicon / ARM64)** | Apple WKWebView (built-in) | [`RustMySpotify-macos-arm64.tar.gz`](https://github.com/yvs1n/rustmyspotify/releases/latest/download/RustMySpotify-macos-arm64.tar.gz) |
| **macOS (Intel / x64)** | Apple WKWebView (built-in) | [`RustMySpotify-macos-x64.tar.gz`](https://github.com/yvs1n/rustmyspotify/releases/latest/download/RustMySpotify-macos-x64.tar.gz) |
| **Linux (x64)** | WebKitGTK 4.1 + GTK3 | [`RustMySpotify-linux-x64.tar.gz`](https://github.com/yvs1n/rustmyspotify/releases/latest/download/RustMySpotify-linux-x64.tar.gz) |

Every release includes `SHA256SUMS.txt` for binary verification.

> **macOS Gatekeeper note:** Builds are ad-hoc code-signed (`codesign --force --deep --sign -`). If your browser marks the archive with `com.apple.quarantine`, clear the quarantine flag once after extracting:
> ```bash
> xattr -cr RustMySpotify.app && open RustMySpotify.app
> ```

### Optional: Enabling `spotdl` Downloads

If you want to use the **Download** button in the top bar:

```bash
pip install spotdl
```

Make sure `spotdl` (and `ffmpeg`) is accessible in your system `PATH` or Python Scripts folder.

---

## Building from Source

Requires the **Rust 2024** toolchain (`rustup`):

### Windows / macOS

```bash
git clone https://github.com/yvs1n/rustmyspotify.git
cd rustmyspotify
cargo build --release --locked
```

### Linux (Ubuntu / Debian)

Install the GTK3 + WebKitGTK 4.1 development dependencies first:

```bash
sudo apt-get update
sudo apt-get install -y \
  libwebkit2gtk-4.1-dev \
  libgtk-3-dev \
  libayatana-appindicator3-dev \
  libsoup-3.0-dev \
  librsvg2-dev \
  libxdo-dev

cargo build --release --locked
```

Run tests locally with:

```bash
cargo test --locked
```

---

## Static Website (`docs/`)

The landing page lives inside `docs/` (`index.html`, `styles.css`, `app.js`, `og-preview.png`, `robots.txt`, `sitemap.xml`, `llms.txt`, `_headers`) and deploys directly on **Cloudflare Pages** (publish directory: `docs`).

---

## Disclaimer

RustMySpotify is an independent open-source project by [yassinr.me](https://yassinr.me) under the [MIT License](LICENSE) and is not affiliated with, endorsed by, or sponsored by Spotify AB. It wraps `open.spotify.com` in your operating system's native webview.
