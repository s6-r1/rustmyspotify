<div align="center">

<img src="docs/assets/logo-rusted.svg" alt="RustMySpotify brushed obsidian and satin copper logo" width="112" height="112" />

# RustMySpotify

**A lightweight, native desktop Spotify client built in Rust for Windows, macOS, and Linux.**  
Zero Electron bloat. Fail-safe Brave ad blocking. 12-column Fusion UI. Windows Taskbar controls. Per-app audio mixer. Atomic GitHub updates.

<p>
<a href="https://github.com/yvs1n/rustmyspotify/releases/latest"><img src="https://img.shields.io/github/v/release/yvs1n/rustmyspotify?style=for-the-badge&color=B56B3B&label=RELEASE" alt="Latest Release"/></a> <a href="https://github.com/yvs1n/rustmyspotify/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/yvs1n/rustmyspotify/ci.yml?branch=main&style=for-the-badge&label=CI" alt="CI Status"/></a> <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-2024-A96136?style=for-the-badge&logo=rust&logoColor=white" alt="Built with Rust 2024"/></a> <img src="https://img.shields.io/badge/Platforms-Windows%20%E2%80%A2%20macOS%20%E2%80%A2%20Linux-1C1A19?style=for-the-badge" alt="Windows, macOS, and Linux"/> <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-4D4D4D?style=for-the-badge" alt="MIT License"/></a>
</p>

<p>
<a href="https://rustmyspotify.yassinr.me/"><strong>Live Website &amp; Interactive Window Preview →</strong></a>
</p>

<img src="docs/assets/app-showcase.png" alt="RustMySpotify Fusion UI Home view running inside a native borderless window" width="900" />

</div>

---

## Interface & Feature Showcase

### 1. Fusion UI Home & 12-Column Responsive Grid
RustMySpotify defaults to **Fusion UI**, reshaping `open.spotify.com` into a tight 12-column layout with real playlist covers in the left rail, clean category filters, Quick Picks, and a centered floating playback dock. You can toggle back to **Classic Spotify** at any time from the bottom-left footer.

### 2. Compact Monochrome Playlists, Albums & Liked Songs
Entity pages keep metadata and playback controls cleanly aligned beside the album/playlist artwork—removing oversized gradient banners and wasted vertical whitespace so your tracklist starts immediately.

<div align="center">
<img src="docs/assets/view-playlist.png" alt="Compact monochrome playlist view with cover-height actions and tracklist" width="880" />
</div>

### 3. Split Now Playing, Lyrics & Queue + Built-In Bug/Feedback Templates
Clicking the active track in the floating dock opens **Now Playing**, **Queue**, and **Lyrics** side-by-side. Hovering over your sidebar profile row reveals **Bug** and **Feedback** buttons that open structured GitHub Issue templates with optional screenshot capture and automatic user-info blur toggles.

<div align="center">
<img src="docs/assets/view-nowplaying.png" alt="Now Playing, synced lyrics, queue split view, and hover-revealed Bug and Feedback sidebar buttons" width="880" />
</div>

### 4. Circular Titlebar Icons, Fail-Safe Brave Adblock & Native OS Hooks
Three subtle circular titlebar icons replace bulky chrome: **Download** (`spotdl`), **Brave Adblock Shield** (live blocked count & toggle on hover/click), and **Per-App Volume** (`0%–100%` slider + mute). On Windows and Linux, the top bar runs in its own separated native WebView cleanly above the Spotify viewport; Classic mode automatically swaps the top-left badge for RustMySpotify's custom emblem and hides upgrade prompts when running a Premium account.

<div align="center">
<img src="docs/assets/controls-showcase.png" alt="Zoomed titlebar showing Download, Shield counter, Per-App Volume, Brave Adblock Engine telemetry, and Windows Shell identity" width="840" />
</div>

---

## Keyboard Controls & Full Keyboard Navigation

Every playback control, view toggle, and list/grid screen is 100% reachable without a mouse. Press **`?`** (or **`Ctrl+/`**) anywhere in the app to open the interactive shortcuts guide:

| Category | Keys | Action |
| :--- | :--- | :--- |
| **Playback** | `Space`, `K` | Play / Pause (outside text fields) |
| **Track Skip** | `N`, `Ctrl+→`, `>` / `P`, `Ctrl+←`, `<` | Next / Previous track |
| **Seek** | `L`, `Shift+→`, `]` / `J`, `Shift+←`, `[` | Seek forward `+10s` / rewind `-10s` |
| **Jump Position** | `0` – `9` | Seek to `0%` – `90%` of current track |
| **Volume & Mute** | `+` / `=`, `Shift+↑` / `-`, `Shift+↓`, `M` | Volume `+5%` / `-5%`, Toggle Mute |
| **Playback Modes** | `S` / `R` / `Enter` | Toggle Shuffle / Repeat / Play focused track row |
| **Views & Tools** | `/` or `Ctrl+K`, `Q`, `Y`, `V`, `D`, `B`, `T` | Search, Queue, Lyrics, Now Playing View, `spotdl`, Ad Shield, Fusion/Classic toggle |
| **Regions & Grid** | `F6` / `Shift+F6`, `F10` / `Alt+T`, `↑ ↓ ← →` | Cycle Sidebar ↔ Main Stage ↔ Player ↔ Top Bar; 2D spatial arrow navigation |
| **Quick Jumps** | `Alt+1`–`9`, `Alt+←` / `→`, `Esc`, `?` | Jump sections (Home, Search, New, Recent, Artists, Albums, Liked, Made for You, Playlists), Back/Fwd, close overlay, shortcuts modal |

---

## Why RustMySpotify?

Instead of bundling a separate copy of Chromium like Electron apps, **RustMySpotify** compiles down to a single native Rust executable powered by your OS's built-in web runtime (`WebView2` on Windows, `WKWebView` on macOS, `WebKitGTK 4.1` on Linux):

- **Fail-Safe Brave Adblock Engine:** Uses Brave's Rust [`adblock`](https://crates.io/crates/adblock) crate serialized as a disk flatbuffer to block telemetry, beacons, and ad hosts while explicitly preserving Widevine EME license negotiation and `audio-fa.scdn.co` playback streams—falling back to clean runtime ad skip/mute if a regional ad slips through.
- **Native Windows Identity & Taskbar Controls:** Embeds Win32 `RT_VERSION` + `RT_STRING` resources (`FileDescription = "RustMySpotify"`), binds `RustMySpotify.Desktop` via `SetCurrentProcessExplicitAppUserModelID` + `SHGetPropertyStoreForWindow`, includes brushed obsidian-copper icons (`16px–256px`), and adds taskbar thumbnail buttons (**Previous**, **Play/Pause**, **Next**, **Mute**).
- **Per-App Volume Control:** Adjusts the application volume cleanly through Windows Core Audio (`IAudioSessionControl` / `ISimpleAudioVolume`) on Windows or media gain on macOS & Linux.
- **One-Click `spotdl` Downloads:** Click **Download** on any track, album, or playlist, pick a destination folder via your native OS dialog, and launch `spotdl` into that directory.
- **Artwork Downscaling & Low Overhead:** Scales down oversized `i.scdn.co` artwork requests (with automatic original fallback) and keeps idle window/tray memory usage minimal.
- **Full Keyboard-Only Control:** Control playback (`Space`/`K`/`N`/`P`), seek (`J`/`L`/`0`–`9`), volume (`+`/`-`/`M`), views (`Q`/`Y`/`V`/`/`), and navigate every sidebar item, card grid, tracklist row, slider, and top-bar button via `Tab`, 2D arrow keys, `F6`, and `Alt+1`–`9`.
- **Separated Native Top Bar (Windows & Linux):** Hosts the window bar in a dedicated top WebView above the Spotify frame so layout boundaries never collide, while Classic skin restores the custom RustMySpotify mark and hides "Explore Premium" on Premium accounts.
- **Automatic GitHub Release Updates:** Checks `releases/latest` at startup, validates OS executable headers (`MZ` PE / Mach-O / ELF), stages updates beside the binary, and swaps cleanly on exit.

---

## Downloads

Prebuilt binaries and archives for Windows, macOS, and Linux are published automatically on [GitHub Releases](https://github.com/yvs1n/rustmyspotify/releases/latest):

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

If you want to use the circular **Download** button in the titlebar:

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

The landing page lives inside `docs/` (`index.html`, `styles.css`, `app.js`, `og-preview.png`, `assets/`, `robots.txt`, `sitemap.xml`, `llms.txt`, `_headers`) and deploys on **Cloudflare Pages** (publish directory: `docs`).

---

## Disclaimer

RustMySpotify is an independent open-source project by [yassinr.me](https://yassinr.me) under the [MIT License](LICENSE) and is not affiliated with, endorsed by, or sponsored by Spotify AB. It wraps `open.spotify.com` in your operating system's native webview.
