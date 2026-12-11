use crate::shortcuts;

pub const SPOTIFY_URL: &str = "https://open.spotify.com";

pub const JS_PLAY_PAUSE: &str =
    "document.querySelector('[data-testid=\"control-button-playpause\"]')?.click();";
pub const JS_NEXT_TRACK: &str =
    "document.querySelector('[data-testid=\"control-button-skip-forward\"]')?.click();";
pub const JS_PREV_TRACK: &str =
    "document.querySelector('[data-testid=\"control-button-skip-back\"]')?.click();";

/// Injected at document initialization before page scripts execute:
/// - Reserves a 38px pure-black top titlebar strip so Spotify's header never overlaps window controls
/// - Hides Spotify web-only "Install App" / "Download" nags
/// - Styles dark scrollbars & suppresses overscroll/beforeunload prompts
/// - Watches play/pause button state for Windows Taskbar thumbnail controls
/// - Mounts the unified custom titlebar (Download with spotdl, Ad Shield, App Volume, Min/Max/Close)
pub const INIT_SCRIPT: &str = r##"
(() => {
    if (window.__rustMySpotifyInit) return;
    window.__rustMySpotifyInit = true;

    const STYLE_ID = 'rustmyspotify-native-polish';
    const CSS = `
        html {
            background-color: #000000 !important;
            margin: 0 !important;
            padding: 0 !important;
            width: 100% !important;
            height: 100% !important;
            overflow: hidden !important;
            overscroll-behavior: none !important;
        }
        body {
            background-color: #000000 !important;
            position: fixed !important;
            top: 38px !important;
            left: 0 !important;
            right: 0 !important;
            bottom: 0 !important;
            width: 100% !important;
            height: calc(100vh - 38px) !important;
            height: calc(100dvh - 38px) !important;
            max-height: calc(100vh - 38px) !important;
            max-height: calc(100dvh - 38px) !important;
            margin: 0 !important;
            padding: 0 !important;
            overflow: auto !important;
            overflow-x: hidden !important;
            transform: translate3d(0, 0, 0) !important;
            overscroll-behavior: none !important;
            overscroll-behavior-x: none !important;
        }
        body > #main,
        body > .Root,
        body > [data-testid="root"],
        .Root__top-container {
            height: 100% !important;
            min-height: 100% !important;
            max-height: 100% !important;
        }
        html[data-rms-os="macos"]:not([data-rms-ui="fusion"]) body {
            top: 52px !important;
            height: calc(100vh - 52px) !important;
            height: calc(100dvh - 52px) !important;
            max-height: calc(100vh - 52px) !important;
            max-height: calc(100dvh - 52px) !important;
        }
        a[href="/download"],
        a[href^="https://www.spotify.com/download"],
        a[href*="open.spotify.com/download"],
        [data-testid="install-app-button"] {
            display: none !important;
        }
        ::-webkit-scrollbar {
            width: 10px;
            height: 0 !important;
        }
        ::-webkit-scrollbar:horizontal {
            display: none !important;
            width: 0 !important;
            height: 0 !important;
        }
        ::-webkit-scrollbar-thumb:horizontal {
            display: none !important;
            background: transparent !important;
        }
        .os-scrollbar-horizontal,
        [data-overlayscrollbars-viewport] ~ .os-scrollbar-horizontal {
            display: none !important;
            height: 0 !important;
            opacity: 0 !important;
            pointer-events: none !important;
        }
        .os-scrollbar-vertical,
        [data-overlayscrollbars-viewport] ~ .os-scrollbar-vertical {
            opacity: 0 !important;
            transition: opacity 180ms ease !important;
        }
        .os-scrollbar-vertical:hover,
        .os-scrollbar-vertical:active,
        [data-overlayscrollbars-viewport] ~ .os-scrollbar-vertical:hover,
        [data-overlayscrollbars-viewport] ~ .os-scrollbar-vertical:active,
        html[data-rms-vscroll="1"] .os-scrollbar-vertical,
        html[data-rms-vscroll="1"] [data-overlayscrollbars-viewport] ~ .os-scrollbar-vertical {
            opacity: 1 !important;
        }
        ::-webkit-scrollbar-track {
            background: transparent;
        }
        ::-webkit-scrollbar-thumb {
            background: transparent !important;
            border-radius: 5px;
        }
        html[data-rms-vscroll="1"] ::-webkit-scrollbar-thumb:vertical {
            background: rgba(255, 255, 255, 0.22) !important;
        }
        ::-webkit-scrollbar-thumb:vertical:hover,
        ::-webkit-scrollbar-thumb:vertical:active {
            background: rgba(255, 255, 255, 0.36) !important;
        }

        /* ==================================================================
           Apple HIG × Velora × Iteration 08 Toggleable Fusion Redesign
           Verified directly against open.spotify.com live grid & testids.
           ================================================================== */
        html[data-rms-ui="fusion"] {
            --rms-canvas: #141414;
            --rms-side: rgb(22 22 24 / 0.94);
            --rms-card: oklch(0.19 0.004 260);
            --rms-elevated: oklch(0.235 0.005 260);
            --rms-active: oklch(0.28 0.006 260);
            --rms-glass: rgb(28 28 31 / 0.84);
            --rms-rule: rgb(255 255 255 / 0.085);
            --rms-rule-hi: rgb(255 255 255 / 0.15);
            --rms-rust: oklch(0.665 0.165 44);
            --rms-green: #1ed760;
            --background-base: #141414 !important;
            --background-highlight: #1d1d20 !important;
            --background-press: #252529 !important;
            --background-elevated-base: #1c1c1f !important;
            --background-elevated-highlight: #26262a !important;
            --essential-bright-accent: #1ed760 !important;
            --panel-gap: 0px !important;
        }

        html[data-rms-os="macos"][data-rms-ui="fusion"],
        html[data-rms-os="macos"][data-rms-ui="fusion"] body {
            background: transparent !important;
            background-color: transparent !important;
        }
        html[data-rms-os="macos"][data-rms-ui="fusion"]::before {
            content: "";
            position: fixed;
            top: 0;
            bottom: 0;
            left: 0;
            right: var(--rms-right-w, 0px);
            background: #141414;
            z-index: -2147483647;
            pointer-events: none;
        }
        html[data-rms-os="macos"][data-rms-ui="fusion"] body {
            padding-left: 0 !important;
        }
        html[data-rms-os="macos"][data-rms-ui="fusion"] #main-view {
            padding-left: 0 !important;
            background: transparent !important;
            background-color: transparent !important;
            position: fixed !important;
            top: 0 !important;
            left: 0 !important;
            bottom: 0 !important;
            right: 0 !important;
            width: auto !important;
            height: auto !important;
            max-width: none !important;
            margin: 0 !important;
            border: 0 !important;
            border-radius: 0 !important;
            box-shadow: none !important;
            z-index: 0 !important;
        }
        html[data-rms-os="macos"][data-rms-ui="fusion"] #main-view .main-view-container,
        html[data-rms-os="macos"][data-rms-ui="fusion"] #main-view .main-view-container__scroll-node-child {
            border: 0 !important;
            margin-right: 0 !important;
            margin-bottom: 0 !important;
        }
        html[data-rms-os="macos"][data-rms-ui="fusion"] #main-view .main-view-container__scroll-node-child {
            padding-left: 220px !important;
            box-sizing: border-box !important;
        }
        html[data-rms-os="macos"][data-rms-ui="fusion"] [data-testid="home-page"] section[data-testid="component-shelf"] {
            margin-left: -220px !important;
            width: calc(100% + 220px) !important;
            box-sizing: border-box !important;
        }
        html[data-rms-os="macos"][data-rms-ui="fusion"] [data-testid="home-page"] section[data-testid="component-shelf"] > div:first-child {
            padding-left: 244px !important;
            padding-right: calc(var(--rms-right-w, 0px) + 24px) !important;
        }
        html[data-rms-os="macos"][data-rms-ui="fusion"] [data-testid="home-page"] section[data-testid="component-shelf"] [role="list"],
        html[data-rms-os="macos"][data-rms-ui="fusion"] [data-testid="home-page"] section[data-testid="component-shelf"] > div:not(:first-child):not(:has([role="list"])) {
            padding-left: 244px !important;
            scroll-padding-left: 244px !important;
        }
        html[data-rms-ui="fusion"] body {
            top: 0 !important;
            height: 100vh !important;
            height: 100dvh !important;
            max-height: 100vh !important;
            max-height: 100dvh !important;
            box-sizing: border-box !important;
            padding-left: 220px !important;
            background: #141414 !important;
            overflow-x: hidden !important;
            transform: none !important;
        }

        /* Take over Spotify's root CSS Grid: collapse stock top/left/bottom tracks */
        html[data-rms-ui="fusion"] [data-testid="root"] > div:first-child {
            grid-template-areas: "main-view main-view right-sidebar" !important;
            grid-template-columns: minmax(0, 1fr) auto !important;
            grid-template-rows: minmax(0, 1fr) !important;
            gap: 0px !important;
            padding: 0 !important;
            margin: 0 !important;
            height: 100vh !important;
            height: 100dvh !important;
            background: transparent !important;
        }

        /* Keep Spotify's nav/sidebar/playback DOM interactive in-viewport behind Fusion shell so React controls, Seek, & Covers stay active */
        html[data-rms-ui="fusion"] #Desktop_LeftSidebar_Id {
            position: fixed !important;
            left: 0 !important;
            top: 0 !important;
            width: 220px !important;
            height: 100vh !important;
            opacity: 0.001 !important;
            pointer-events: none !important;
            overflow: hidden !important;
            z-index: -2 !important;
        }
        html[data-rms-ui="fusion"] #global-nav-bar,
        html[data-rms-ui="fusion"] [data-testid="root"] > div:first-child > div:has([data-testid="now-playing-bar"]),
        html[data-rms-ui="fusion"] [data-testid="root"] > div:first-child > footer[data-testid="now-playing-bar"],
        html[data-rms-ui="fusion"] [data-testid="root"] > div:first-child > aside[data-testid="now-playing-bar"] {
            position: fixed !important;
            left: 220px !important;
            bottom: 0 !important;
            width: min(960px, calc(100vw - 220px)) !important;
            height: 84px !important;
            opacity: 0.001 !important;
            pointer-events: none !important;
            overflow: hidden !important;
            z-index: -2 !important;
        }

        html[data-rms-ui="fusion"] [data-testid="signup-bar"],
        html[data-rms-ui="fusion"] [data-testid="footer-div"],
        html[data-rms-ui="fusion"] [data-testid="upgrade-button"],
        html[data-rms-ui="fusion"] [data-testid="explore-premium-button"],
        html[data-rms-ui="fusion"] [data-testid="billboard-ad"],
        html[data-rms-ui="fusion"] [data-testid="leaderboard-ad"],
        html[data-rms-ui="fusion"] div:has(> [data-testid="billboard-ad"]),
        html[data-rms-ui="fusion"] [data-testid="home-page"] section:has([data-testid="herocard-click-handler"]),
        html[data-rms-ui="fusion"] [data-testid="home-page"] [data-testid="herocard-click-handler"],
        html[data-rms-ui="fusion"] [data-testid="home-page"] [data-testid="merch-shelf"],
        html[data-rms-ui="fusion"] section[data-testid="component-shelf"]:empty {
            display: none !important;
        }

        /* Hide empty right sidebar placeholder gutter completely */
        html[data-rms-ui="fusion"] [data-rms-empty-right="1"] {
            display: none !important;
            width: 0 !important;
        }
        html[data-rms-ui="fusion"] #main-view + div:not([data-rms-empty-right="1"]) {
            background: var(--rms-side) !important;
            border-left: 1px solid var(--rms-rule) !important;
            border-radius: 0 !important;
            padding-bottom: 84px !important;
        }
        html[data-rms-os="macos"][data-rms-ui="fusion"] #main-view + div:not([data-rms-empty-right="1"]) {
            background: transparent !important;
            background-color: transparent !important;
            border-left: 0 !important;
            padding-bottom: 0 !important;
        }
        @media (prefers-color-scheme: light) {
            html[data-rms-os="macos"][data-rms-ui="fusion"] #main-view + div:not([data-rms-empty-right="1"]) {
                --rms-rule: rgb(0 0 0 / 0.12);
                color: #141416 !important;
                --text-base: #141416 !important;
                --text-subdued: #52525b !important;
                --background-elevated-base: rgb(255 255 255 / 0.45) !important;
                --background-elevated-highlight: rgb(255 255 255 / 0.65) !important;
            }
        }
        html[data-rms-ui="fusion"] #main-view + div:not([data-rms-empty-right="1"]) [data-overlayscrollbars-viewport] {
            padding-bottom: 84px !important;
        }

        /* Main Stage fills body cleanly beside 220px body padding */
        html[data-rms-ui="fusion"] #main-view {
            margin-left: 0 !important;
            width: 100% !important;
            max-width: 100% !important;
            height: 100% !important;
            background: #141414 !important;
            background-image: none !important;
            border-radius: 0 !important;
            padding-top: 50px !important;
            box-sizing: border-box !important;
            overflow-x: hidden !important;
            overscroll-behavior-x: none !important;
        }
        html[data-rms-ui="fusion"] #main-view > div,
        html[data-rms-ui="fusion"] .main-view-container,
        html[data-rms-ui="fusion"] #main-view [data-overlayscrollbars-viewport],
        html[data-rms-ui="fusion"] .main-view-container__scroll-node-child,
        html[data-rms-ui="fusion"] [data-testid="home-page"],
        html[data-rms-ui="fusion"] [data-testid="home-page"] > div {
            background-color: #141414 !important;
            background-image: none !important;
            border-radius: 0 !important;
            overflow-x: hidden !important;
            overscroll-behavior-x: none !important;
        }
        /* Non-scroller wrappers must not become nested scroll boxes (they clipped albums short of the window edge) */
        html[data-rms-ui="fusion"] #main-view,
        html[data-rms-ui="fusion"] #main-view * {
            clip-path: none !important;
            mask: none !important;
            -webkit-mask: none !important;
            contain: none !important;
        }
        html[data-rms-ui="fusion"] #main-view .os-host,
        html[data-rms-ui="fusion"] #main-view .os-padding,
        html[data-rms-ui="fusion"] #main-view .main-view-container__scroll-node,
        html[data-rms-ui="fusion"] #main-view [data-overlayscrollbars],
        html[data-rms-ui="fusion"] #main-view [data-overlayscrollbars-viewport] {
            position: absolute !important;
            inset: 0 !important;
            width: auto !important;
            height: auto !important;
            max-height: none !important;
            margin: 0 !important;
            border: 0 !important;
            overflow-y: auto !important;
            overflow-x: clip !important;
            scrollbar-width: none !important;
        }
        html[data-rms-ui="fusion"] #main-view [data-overlayscrollbars-viewport]::-webkit-scrollbar {
            display: none !important;
        }
        html[data-rms-ui="fusion"] #main-view .main-view-container__scroll-node-child {
            padding-top: 50px !important;
        }
        html[data-rms-ui="fusion"][data-rms-route="search"] #main-view .main-view-container__scroll-node-child {
            padding-top: 100px !important;
        }
        html[data-rms-ui="fusion"] #main-view,
        html[data-rms-ui="fusion"][data-rms-route="search"] #main-view {
            padding-top: 0 !important;
        }
        /* Root cause of the bottom cut: padding on the outer viewport shrank the inner scroller (height:100%) by 112px */
        html[data-rms-ui="fusion"] #main-view [data-overlayscrollbars-viewport],
        html[data-rms-ui="fusion"] #main-view .main-view-container__scroll-node {
            padding-bottom: 0 !important;
        }
        html[data-rms-ui="fusion"] #main-view .main-view-container__scroll-node-child {
            height: 100% !important;
            box-sizing: border-box !important;
        }
        html[data-rms-ui="fusion"] .main-view-container,
        html[data-rms-ui="fusion"] [data-testid="home-page"],
        html[data-rms-ui="fusion"] [data-testid="home-page"] > div {
            overflow-x: clip !important;
            overflow-y: visible !important;
            height: auto !important;
            max-height: none !important;
            padding-right: 0 !important;
            margin-right: 0 !important;
        }
        html[data-rms-os="macos"][data-rms-ui="fusion"] .main-view-container,
        html[data-rms-os="macos"][data-rms-ui="fusion"] #main-view .main-view-container__scroll-node-child,
        html[data-rms-os="macos"][data-rms-ui="fusion"] [data-testid="home-page"],
        html[data-rms-os="macos"][data-rms-ui="fusion"] [data-testid="home-page"] > div {
            overflow-x: visible !important;
        }
        html[data-rms-ui="fusion"] #main-view > div,
        html[data-rms-ui="fusion"] .main-view-container {
            height: 100% !important;
        }
        /* Neutralize Spotify's ambient top linear-gradient/header tint seam behind window controls */
        html[data-rms-ui="fusion"] #main-view div[style*="background-color"]:empty:not(button *):not(a *) {
            background: transparent !important;
            background-color: transparent !important;
            background-image: none !important;
        }
        html[data-rms-ui="fusion"] #main-view div[style*="background-color"]:has(~ main),
        html[data-rms-ui="fusion"] #main-view main ~ div[style*="background-color"]:empty,
        html[data-rms-ui="fusion"] #main-view div:has(main) > div[style*="background-color"]:empty,
        html[data-rms-ui="fusion"] #main-view div:has(> main) > div:first-child:not(:has(button, a, img, h1, h2, section)) {
            display: none !important;
        }
        html[data-rms-ui="fusion"] #main-view main > div[style*="background"]:empty,
        html[data-rms-ui="fusion"] #main-view [data-testid="home-page"] > div[style*="background"]:empty,
        html[data-rms-ui="fusion"] #main-view [data-testid="home-page"] [style*="linear-gradient"]:empty {
            background: transparent !important;
            background-color: transparent !important;
            background-image: none !important;
            opacity: 0 !important;
        }
        html[data-rms-ui="fusion"] #main-view [data-testid="lyrics-page"],
        html[data-rms-ui="fusion"] #main-view main > div:has([data-testid="fullscreen-lyric"], [data-testid="lyrics-line"]) {
            opacity: 1 !important;
            padding-bottom: 112px !important;
        }
        html[data-rms-ui="fusion"] #main-view div:has(> [data-testid="chip"]),
        html[data-rms-ui="fusion"] #main-view div:has(> div > [data-testid="chip"]),
        html[data-rms-ui="fusion"] [data-testid="home-page"] > div > div:first-child {
            background-color: #141414 !important;
            background-image: none !important;
            box-shadow: none !important;
        }
        html[data-rms-ui="fusion"] [data-testid="home-page"] > div > div:first-child {
            padding-top: 12px !important;
        }
        html[data-rms-ui="fusion"] [data-rms-hidden-chips="1"],
        html[data-rms-ui="fusion"] #main-view [data-testid="topbar-content-wrapper"]:has([role="checkbox"], [data-testid="chip"]),
        html[data-rms-ui="fusion"] #main-view header[data-testid="topbar"]:has([role="checkbox"], [data-testid="chip"]),
        html[data-rms-ui="fusion"] [data-testid="home-page"] > div > div:first-child:not(:has(section, [data-testid="component-shelf"], img)),
        html[data-rms-ui="fusion"] [data-testid="home-page"] div:has(> [data-testid="chip"]),
        html[data-rms-ui="fusion"] [data-testid="home-page"] div:has(> div > [data-testid="chip"]) {
            display: none !important;
        }

        /* Let carousels run to the window's right edge instead of stopping at Spotify's 32px inline padding */
        html[data-rms-ui="fusion"] #main-view .main-view-container__scroll-node-child {
            padding-right: 0 !important;
        }
        html[data-rms-ui="fusion"] #main-view div:has(> [data-testid="carousel-scroller"]) {
            margin-right: -40px !important;
            margin-left: -252px !important;
        }
        html[data-rms-ui="fusion"] #main-view [data-testid="carousel-scroller"] {
            padding-left: 252px !important;
            scroll-padding-left: 252px !important;
            padding-right: calc(40px + var(--rms-right-w, 0px)) !important;
            box-sizing: content-box !important;
        }
        @media (max-width: 640px) {
            html[data-rms-ui="fusion"] #main-view div:has(> [data-testid="carousel-scroller"]) {
                margin-left: -8px !important;
            }
            html[data-rms-ui="fusion"] #main-view [data-testid="carousel-scroller"] {
                padding-left: 0 !important;
                scroll-padding-left: 0 !important;
            }
        }
        /* Right sidebar: translucent liquid glass over the full-bleed main view */
        html[data-rms-os="macos"][data-rms-ui="fusion"] #main-view + div:not([data-rms-empty-right="1"]) {
            --background-base: rgb(20 20 20 / 0.42) !important;
            --background-elevated-base: rgb(255 255 255 / 0.07) !important;
            --background-elevated-highlight: rgb(255 255 255 / 0.12) !important;
            backdrop-filter: blur(40px) saturate(1.6) !important;
            -webkit-backdrop-filter: blur(40px) saturate(1.6) !important;
        }
        html[data-rms-os="macos"][data-rms-ui="fusion"] #main-view + div:not([data-rms-empty-right="1"]) aside,
        html[data-rms-os="macos"][data-rms-ui="fusion"] #main-view + div:not([data-rms-empty-right="1"]) #Desktop_PanelContainer_Id {
            background-color: transparent !important;
        }
        /* Leave generous scroll clearance under Spotify scroll viewports for floating capsule + inline search */
        html[data-rms-ui="fusion"] .main-view-container__scroll-node-child,
        html[data-rms-ui="fusion"] [data-testid="lyrics-page"] {
            padding-bottom: 112px !important;
        }
        html[data-rms-ui="fusion"][data-rms-route="search"] #main-view {
            padding-top: 100px !important;
        }

        /* Aligned Home Header, Customized Rust/Apple Filter Chips & Balanced Shelf Rhythm */
        html[data-rms-ui="fusion"] [data-testid="home-page"]::before {
            content: "Home";
            display: block;
            font-size: 28px;
            font-weight: 800;
            letter-spacing: -0.03em;
            line-height: 1.12;
            color: #ffffff;
            margin: 14px 0 12px var(--content-spacing, 24px) !important;
        }
        html[data-rms-ui="fusion"] #main-view [role="list"][aria-label] > div,
        html[data-rms-ui="fusion"] [data-testid="home-page"] > div > div:first-child {
            padding-inline: var(--content-spacing, 24px) !important;
        }
        html[data-rms-ui="fusion"] [data-testid="home-page"] [role="list"] button,
        html[data-rms-ui="fusion"] [data-testid="home-page"] button[role="checkbox"],
        html[data-rms-ui="fusion"] #main-view [data-testid="chip"] {
            background: rgb(255 255 255 / 0.065) !important;
            border: 1px solid rgb(255 255 255 / 0.10) !important;
            color: oklch(0.84 0 0) !important;
            border-radius: 9999px !important;
            transition: background-color 140ms ease, border-color 140ms ease, color 140ms ease !important;
        }
        html[data-rms-ui="fusion"] [data-testid="home-page"] [aria-checked="true"],
        html[data-rms-ui="fusion"] [data-testid="home-page"] [aria-selected="true"],
        html[data-rms-ui="fusion"] [data-testid="home-page"] [aria-pressed="true"],
        html[data-rms-ui="fusion"] [data-testid="home-page"] .encore-inverted-light-set > *,
        html[data-rms-ui="fusion"] #main-view [data-testid="chip"][aria-checked="true"] {
            background: rgb(255 255 255 / 0.16) !important;
            border: 1px solid rgb(255 255 255 / 0.28) !important;
            color: #ffffff !important;
        }
        /* Strict 12-Column Designer Grid across Home Quick-Picks, Shelves, Search & Library */
        html[data-rms-ui="fusion"] {
            --rms-grid-cols: 12;
            --rms-grid-gap: 16px;
        }
        html[data-rms-ui="fusion"] #main-view [data-testid="grid-container"] {
            display: grid !important;
            grid-template-columns: repeat(4, minmax(0, 1fr)) !important;
            gap: var(--rms-grid-gap) !important;
            margin: 0 !important;
            padding-inline: 24px !important;
            width: 100% !important;
            box-sizing: border-box !important;
        }
        @media (min-width: 1340px) {
            html[data-rms-ui="fusion"] #main-view [data-testid="grid-container"]:not(:has(a[href*="/genre/"])) {
                grid-template-columns: repeat(6, minmax(0, 1fr)) !important;
            }
        }
        @media (max-width: 960px) {
            html[data-rms-ui="fusion"] #main-view [data-testid="grid-container"] {
                grid-template-columns: repeat(3, minmax(0, 1fr)) !important;
            }
        }
        @media (max-width: 640px) {
            html[data-rms-ui="fusion"] #main-view [data-testid="grid-container"] {
                grid-template-columns: repeat(2, minmax(0, 1fr)) !important;
                gap: 12px !important;
                padding-inline: 16px !important;
            }
        }

        /* Uniform #141414 monochrome across EVERY page — strip Spotify's dynamic playlist/album/liked/artist/search accent washes */
        html[data-rms-ui="fusion"] #main-view [style*="--background-base"] {
            --background-base: #141414 !important;
            --background-highlight: #1d1d20 !important;
            --background-elevated-base: #1c1c1f !important;
        }
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [style*="--background-base"]:not(button):not(button *):not([data-testid="play-button"] *) {
            background-color: transparent !important;
            background-image: none !important;
        }
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [data-testid="entity-header"],
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [data-testid="entity-header"] > div {
            background-color: transparent !important;
            background-image: none !important;
        }
        html[data-rms-ui="fusion"] #main-view [data-testid="playlist-page"] div:empty[style*="--background-base"],
        html[data-rms-ui="fusion"] #main-view [data-testid="album-page"] div:empty[style*="--background-base"],
        html[data-rms-ui="fusion"] #main-view [data-testid="show-page"] div:empty[style*="--background-base"],
        html[data-rms-ui="fusion"] #main-view [data-testid="artist-page"] div:empty[style*="--background-base"],
        html[data-rms-ui="fusion"] #main-view [data-testid="playlist-page"] > div:empty,
        html[data-rms-ui="fusion"] #main-view [data-testid="album-page"] > div:empty {
            display: none !important;
        }
        /* Make Browse / Search genre tiles uniform monochrome charcoal instead of competing accent squares */
        html[data-rms-ui="fusion"] [data-testid="search-page"] [data-testid="browse-card"],
        html[data-rms-ui="fusion"] [data-testid="search-page"] a[href*="/genre/"],
        html[data-rms-ui="fusion"] #main-view [data-testid="grid-container"] > div [style*="background-color"],
        html[data-rms-ui="fusion"] #main-view [data-testid="grid-container"] a[href*="/genre/"] > div,
        html[data-rms-ui="fusion"] #main-view a[href*="/genre/"][style*="background-color"],
        html[data-rms-ui="fusion"] #main-view a[href*="/genre/"] [style*="background-color"] {
            background-color: #1c1c20 !important;
            background-image: none !important;
            border-radius: 14px !important;
            border: 1px solid var(--rms-rule) !important;
            box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.08) !important;
        }
        html[data-rms-ui="fusion"] #main-view [data-testid="grid-container"] > div:hover [style*="background-color"],
        html[data-rms-ui="fusion"] #main-view [data-testid="grid-container"] a[href*="/genre/"]:hover > div,
        html[data-rms-ui="fusion"] #main-view a[href*="/genre/"][style*="background-color"]:hover {
            background-color: #242429 !important;
        }
        html[data-rms-ui="fusion"] #main-view [data-testid="grid-container"] a span,
        html[data-rms-ui="fusion"] #main-view [data-testid="browse-card"] span {
            font-size: 0.96rem !important;
            line-height: 1.2 !important;
            word-break: normal !important;
            overflow-wrap: normal !important;
            hyphens: none !important;
        }

        html[data-rms-ui="fusion"] [data-testid="home-page"] > div,
        html[data-rms-ui="fusion"] [data-testid="home-page"] > section > div {
            row-gap: 16px !important;
            gap: 16px !important;
        }
        html[data-rms-ui="fusion"] [data-testid="home-page"] section,
        html[data-rms-ui="fusion"] [data-testid="home-page"] section[data-testid="component-shelf"] {
            margin-block: 0 !important;
            padding-block: 8px 14px !important;
        }
        html[data-rms-ui="fusion"] [data-testid="rich-title-row-shelf-header"] h2 a::after,
        html[data-rms-ui="fusion"] [data-testid="component-shelf"] h2 a::after {
            content: " ›";
            opacity: 0.55;
            font-weight: 500;
        }
        html[data-rms-ui="fusion"] [data-testid="home-page"] section[data-testid="component-shelf"] a[data-testid="see-all-link"] {
            font-size: 0.78rem !important;
            opacity: 0.72 !important;
        }
        html[data-rms-ui="fusion"] [data-testid="card-image"],
        html[data-rms-ui="fusion"] [data-testid="home-page"] img {
            border-radius: 10px !important;
        }
        html[data-rms-ui="fusion"] [data-testid="home-page"] [data-testid="component-shelf"] > div > div > div {
            border-radius: 12px !important;
            transition: background-color 150ms ease, transform 150ms ease !important;
        }
        html[data-rms-ui="fusion"] [data-testid="top-result-card"] {
            border-radius: 14px !important;
            border: 1px solid var(--rms-rule) !important;
            background: #1c1c20 !important;
        }
        html[data-rms-ui="fusion"] [data-testid="playlist-page"] [data-testid="entity-image"],
        html[data-rms-ui="fusion"] [data-testid="album-page"] [data-testid="entity-image"],
        html[data-rms-ui="fusion"] [data-testid="show-page"] [data-testid="entity-image"],
        html[data-rms-ui="fusion"] [data-testid="episode-page"] [data-testid="entity-image"],
        html[data-rms-ui="fusion"] [data-testid="playlist-image"] {
            border-radius: 14px !important;
            border: 1px solid var(--rms-rule-hi) !important;
            box-shadow: 0 12px 28px rgb(0 0 0 / 0.54) !important;
        }

        /* Hide Spotify's duplicate sticky mini-header playbar that overlaps the cover on compact entity heroes */
        html[data-rms-ui="fusion"] #main-view [data-testid="topbar-content-wrapper"]:has([data-testid="play-button"]),
        html[data-rms-ui="fusion"] #main-view header[data-testid="topbar"]:has([data-testid="play-button"]) {
            display: none !important;
        }
        /* Clean Entity Hero without clipping cover art */
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) [data-testid="entity-header"] {
            position: relative !important;
            z-index: 1 !important;
            min-height: 196px !important;
            height: auto !important;
            padding: 16px 24px !important;
            align-items: flex-end !important;
        }
        html[data-rms-ui="fusion"] #main-view [data-testid="entity-header"] h1 {
            font-size: clamp(1.3rem, 2.3vw, 2.05rem) !important;
            line-height: 1.08 !important;
            margin-block: 3px 5px !important;
        }
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) div:has(> [data-testid="action-bar-row"]) {
            padding: 10px 24px 8px !important;
            background: transparent !important;
            background-image: none !important;
        }
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) [data-testid="action-bar-row"] {
            margin: 0 !important;
            padding: 0 !important;
            align-items: center !important;
            gap: 10px !important;
        }
        /* Artist page: keep hero portrait/backdrop clean monochrome fade & compact spacing */
        html[data-rms-ui="fusion"] [data-testid="artist-page"] [data-testid="entity-header"] {
            min-height: 210px !important;
            max-height: 240px !important;
            padding: 16px 24px !important;
        }
        html[data-rms-ui="fusion"] [data-testid="artist-page"] [data-testid="background-image"] {
            border-radius: 0 0 22px 22px !important;
            max-height: 240px !important;
        }
        html[data-rms-ui="fusion"] [data-testid="artist-page"] div[style*="--background-base"] {
            background: linear-gradient(180deg, rgb(20 20 20 / 0.15) 0%, #141414 100%) !important;
            background-color: transparent !important;
        }
        html[data-rms-ui="fusion"] [data-testid="artist-page"] div:has(> [data-testid="action-bar-row"]) {
            padding: 8px 24px 6px !important;
            min-height: 0 !important;
            height: auto !important;
        }
        html[data-rms-ui="fusion"] [data-testid="artist-page"] [data-testid="action-bar-row"] {
            margin: 0 !important;
            padding: 0 !important;
        }

        /* Hide playlist add collaborators & playlist option buttons (keep Play button & tracklist rows) */
        html[data-rms-ui="fusion"] [data-testid="playlist-page"] [data-testid="add-collaborators-button"],
        html[data-rms-ui="fusion"] [data-testid="playlist-page"] button[aria-label*="collaborator" i],
        html[data-rms-ui="fusion"] [data-testid="playlist-page"] button[aria-label*="Invite" i],
        html[data-rms-ui="fusion"] [data-testid="playlist-page"] [data-testid="entity-header"] button:not(:has(h1, img)),
        html[data-rms-ui="fusion"] [data-testid="playlist-page"] [data-testid="action-bar-row"] button:not([data-testid="play-button"]),
        html[data-rms-ui="fusion"] [data-testid="playlist-page"] [data-testid="more-button"]:not([data-testid="tracklist-row"] *) {
            display: none !important;
        }

        /* Remove sticky tracklist column header bar (# | Title | Album | Date added) and its sticky wrapper */
        html[data-rms-ui="fusion"] [data-testid="tracklist-header"],
        html[data-rms-ui="fusion"] [data-testid="tracklist"] div:has([data-testid="tracklist-header"]):not(:has([data-testid="tracklist-row"])),
        html[data-rms-ui="fusion"] [data-testid="tracklist"] div:has([role="columnheader"]):not(:has([data-testid="tracklist-row"])),
        html[data-rms-ui="fusion"] [data-testid="playlist-page"] div:has([data-testid="tracklist-header"]):not(:has([data-testid="tracklist-row"])),
        html[data-rms-ui="fusion"] [data-testid="playlist-page"] div:has([role="columnheader"]):not(:has([data-testid="tracklist-row"])),
        html[data-rms-ui="fusion"] [data-testid="playlist-page"] [role="row"]:has([role="columnheader"]) {
            display: none !important;
        }
        html[data-rms-ui="fusion"] [data-testid="tracklist-row"] {
            border-radius: 10px !important;
            border-bottom: 1px solid rgb(255 255 255 / 0.05) !important;
            transition: background-color 120ms ease !important;
        }
        html[data-rms-ui="fusion"] [data-testid="tracklist-row"]:hover {
            background: rgb(255 255 255 / 0.06) !important;
        }
        html[data-rms-ui="fusion"] [data-testid="duration"] {
            font-variant-numeric: tabular-nums !important;
        }

        /* Artist Banner + Frosted Popovers/Context Menus/Dialogs */
        html[data-rms-ui="fusion"] [data-testid="artist-page"] [data-testid="background-image"] {
            border-radius: 0 0 22px 22px !important;
        }
        html[data-rms-ui="fusion"] #context-menu ul,
        html[data-rms-ui="fusion"] [role="menu"],
        html[data-rms-ui="fusion"] [data-tippy-root] .tippy-box {
            background: #1c1d22 !important;
            border: 1px solid var(--rms-rule-hi) !important;
            border-radius: 14px !important;
            box-shadow: 0 18px 46px rgb(0 0 0 / 0.64) !important;
        }
        html[data-rms-ui="fusion"] [role="dialog"]:empty,
        html[data-rms-ui="fusion"] [role="dialog"]:not(:has(button, a, input, [role="button"], img, svg)),
        html[data-rms-ui="fusion"] .ReactModal__Overlay:not(:has([role="dialog"], [role="alertdialog"], [aria-modal="true"])),
        html[data-rms-ui="fusion"] [class*="GenericModal__overlay"]:not(:has([role="dialog"], [role="alertdialog"], [aria-modal="true"])),
        html[data-rms-ui="fusion"] [data-testid="modal-overlay"]:not(:has([role="dialog"], [role="alertdialog"], [aria-modal="true"])) {
            display: none !important;
            pointer-events: none !important;
        }

        /* Privacy blur for optional bug report screenshots */
        html[data-rms-privacy-blur="1"] [data-testid="user-widget-link"],
        html[data-rms-privacy-blur="1"] #Desktop_LeftSidebar_Id,
        html[data-rms-privacy-blur="1"] [data-testid="home-page"] [data-testid="component-shelf"],
        html[data-rms-privacy-blur="1"] [data-testid="tracklist"],
        html[data-rms-privacy-blur="1"] [data-testid="now-playing-widget"] {
            filter: blur(8px) !important;
        }

        /* Responsive Split (<= 900px) & Compact Mini-Player (<= 640px) */
        @media (max-width: 900px) {
            html[data-rms-ui="fusion"] #main-view + div {
                display: none !important;
            }
            html[data-rms-ui="fusion"] [data-testid="tracklist-row"] [aria-colindex="4"],
            html[data-rms-ui="fusion"] [data-testid="tracklist"] [role="columnheader"][aria-colindex="4"] {
                display: none !important;
            }
        }
        @media (max-width: 640px) {
            html[data-rms-os="macos"][data-rms-ui="fusion"]::before {
                left: 0 !important;
            }
            html[data-rms-os="macos"][data-rms-ui="fusion"] body {
                padding-left: 0 !important;
            }
            html[data-rms-os="macos"][data-rms-ui="fusion"] #main-view,
            html[data-rms-os="macos"][data-rms-ui="fusion"] #main-view .main-view-container__scroll-node-child {
                padding-left: 0 !important;
            }
            html[data-rms-os="macos"][data-rms-ui="fusion"] [data-testid="home-page"] section[data-testid="component-shelf"] {
                margin-left: 0 !important;
                width: 100% !important;
            }
            html[data-rms-os="macos"][data-rms-ui="fusion"] [data-testid="home-page"] section[data-testid="component-shelf"] > div:first-child,
            html[data-rms-os="macos"][data-rms-ui="fusion"] [data-testid="home-page"] section[data-testid="component-shelf"] [role="list"],
            html[data-rms-os="macos"][data-rms-ui="fusion"] [data-testid="home-page"] section[data-testid="component-shelf"] > div:not(:first-child) {
                padding-left: 0 !important;
                scroll-padding-left: 0 !important;
            }
        html[data-rms-ui="fusion"] body {
                padding-left: 0 !important;
            }
            html[data-rms-ui="fusion"] #main-view {
                margin-left: 0 !important;
                width: 100% !important;
                max-width: 100% !important;
                padding-top: 46px !important;
            }
            html[data-rms-ui="fusion"][data-rms-route="search"] #main-view {
                padding-top: 96px !important;
            }
            html[data-rms-ui="fusion"] [data-testid="tracklist-row"] [aria-colindex="3"],
            html[data-rms-ui="fusion"] [data-testid="tracklist"] [role="columnheader"][aria-colindex="3"] {
                display: none !important;
            }
        }
    `;

    const injectStyle = () => {
        if (document.getElementById(STYLE_ID)) return;
        const parent = document.head || document.documentElement;
        if (!parent) return;
        const style = document.createElement('style');
        style.id = STYLE_ID;
        style.textContent = CSS;
        parent.appendChild(style);
    };

    try {
        Object.defineProperty(window, 'onbeforeunload', {
            configurable: true,
            get: () => null,
            set: () => {}
        });
    } catch (_) {}

    const detectNavigatorOs = () => {
        const hint = `${navigator.platform || ''} ${navigator.userAgent || ''}`.toLowerCase();
        if (hint.includes('mac')) return 'macos';
        if (hint.includes('win')) return 'windows';
        return 'linux';
    };

    const state = {
        shield: true,
        blocked: 0,
        volume: 100,
        muted: false,
        maximized: false,
        playing: null,
        updateVersion: '',
        nativeMixer: true,
        spotdlEnabled: true,
        spotdlAvailable: true,
        accountTier: 'unknown',
        redesign: detectNavigatorOs() === 'macos',
        nativeSettings: true,
        platformOs: detectNavigatorOs(),
        searchMode: location.pathname.startsWith('/search'),
        lastPathname: location.pathname
    };

    const applyUiMode = () => {
        if (!document.documentElement) return;
        document.documentElement.dataset.rmsOs = state.platformOs;
        const isWebPlayer = location.hostname === 'open.spotify.com';
        const isFusion = Boolean(state.redesign && isWebPlayer && state.platformOs === 'macos');
        document.documentElement.dataset.rmsUi = isFusion ? 'fusion' : 'default';
        if (location.pathname !== state.lastPathname) {
            const wasSearch = state.lastPathname.startsWith('/search');
            state.lastPathname = location.pathname;
            if (location.pathname.startsWith('/search')) {
                state.searchMode = true;
            } else if (wasSearch) {
                state.searchMode = false;
            }
        }
        const isSearchRoute = Boolean(state.searchMode || location.pathname.startsWith('/search'));
        document.documentElement.dataset.rmsRoute = isSearchRoute ? 'search' : 'stage';
        if (isFusion) {
            const rightSidebar = document.querySelector('#main-view + div');
            if (rightSidebar) {
                const hasPanel =
                    Boolean(
                        rightSidebar.querySelector(
                            '[data-testid="NPV"], [data-testid="queue-page"], [aria-label*="Queue" i], [aria-label*="Next in queue" i], aside, section, h1, h2, [data-testid="tracklist-row"]'
                        )
                    ) && (rightSidebar.textContent || '').trim().length > 0;
                if (hasPanel) {
                    rightSidebar.removeAttribute('data-rms-empty-right');
                } else {
                    rightSidebar.setAttribute('data-rms-empty-right', '1');
                }
            }
            const chipCandidates = document.querySelectorAll(
                '#main-view [role="list"], #main-view [data-testid="topbar-content-wrapper"], #main-view header, #main-view [data-testid="home-page"] > div > div:first-child'
            );
            for (const el of chipCandidates) {
                if (el.closest('[data-testid="component-shelf"], [data-testid="grid-container"]')) continue;
                const chips = el.querySelectorAll('button, [role="checkbox"], [data-testid="chip"]');
                if (chips.length < 2 || chips.length > 8) continue;
                const labels = Array.from(chips).map((c) => (c.textContent || '').trim().toLowerCase());
                if (
                    labels.includes('all') &&
                    labels.some((l) => l === 'music' || l === 'podcasts' || l === 'audiobooks')
                ) {
                    let target = el.closest('[data-testid="topbar-content-wrapper"], header[data-testid="topbar"], header');
                    if (
                        !target ||
                        !target.closest('#main-view') ||
                        target.querySelector('section, [data-testid="component-shelf"], [data-testid="grid-container"], img')
                    ) {
                        target = el;
                        while (
                            target.parentElement &&
                            target.parentElement.closest('#main-view') &&
                            target.parentElement.id !== 'main-view' &&
                            target.parentElement.getAttribute('data-testid') !== 'home-page' &&
                            !target.parentElement.classList.contains('main-view-container__scroll-node-child') &&
                            !target.parentElement.querySelector('section, [data-testid="component-shelf"], [data-testid="grid-container"], img')
                        ) {
                            target = target.parentElement;
                        }
                    }
                    if (target.getAttribute('data-rms-hidden-chips') !== '1') {
                        target.setAttribute('data-rms-hidden-chips', '1');
                        target.style.setProperty('display', 'none', 'important');
                    }
                }
            }

            // Hide playlist collaborator & option buttons and sticky tracklist header on playlist pages
            const playlistPage = document.querySelector('[data-testid="playlist-page"]');
            if (playlistPage) {
                for (const btn of playlistPage.querySelectorAll('button')) {
                    if (
                        btn.getAttribute('data-testid') === 'play-button' ||
                        btn.closest('[data-testid="play-button"], [data-testid="tracklist"], [data-testid="tracklist-row"]') ||
                        btn.querySelector('h1, img')
                    ) continue;
                    const tid = btn.getAttribute('data-testid') || '';
                    const lbl = `${btn.textContent || ''} ${btn.getAttribute('aria-label') || ''}`.trim();
                    if (
                        tid === 'more-button' ||
                        tid === 'add-collaborators-button' ||
                        btn.closest('[data-testid="entity-header"], [data-testid="action-bar-row"]') ||
                        /^(add|\+?\s*add|name\s*&\s*details|edit details|invite collaborators|add collaborators|collaborators)$/i.test(lbl) ||
                        /collaborator|invite|more options|edit details|enhance|smart shuffle|add to this playlist/i.test(lbl)
                    ) {
                        btn.style.setProperty('display', 'none', 'important');
                    }
                }
                for (const hdr of playlistPage.querySelectorAll('[data-testid="tracklist-header"], [role="row"]:has([role="columnheader"]), [role="columnheader"]')) {
                    let target = hdr;
                    while (
                        target.parentElement &&
                        target.parentElement.closest('[data-testid="playlist-page"], [data-testid="tracklist"]') &&
                        !target.parentElement.matches('[data-testid="playlist-page"], [data-testid="tracklist"], [data-testid="entity-header"], [data-testid="action-bar-row"]') &&
                        !target.parentElement.querySelector('[data-testid="tracklist-row"], [data-testid="play-button"], h1')
                    ) {
                        target = target.parentElement;
                    }
                    target.style.setProperty('display', 'none', 'important');
                }
                for (const stickyEl of playlistPage.querySelectorAll('div')) {
                    if (
                        stickyEl.closest('[data-testid="tracklist-row"], [data-testid="entity-header"]') ||
                        stickyEl.querySelector('[data-testid="tracklist-row"], [data-testid="play-button"], h1, img')
                    ) continue;
                    const pos = getComputedStyle(stickyEl).position;
                    if (pos === 'sticky' || pos === '-webkit-sticky') {
                        stickyEl.style.setProperty('display', 'none', 'important');
                    }
                }
            }

            // Guard against stuck/empty fullscreen modal overlays and inert lockouts
            const overlays = document.querySelectorAll(
                'body > div, .ReactModalPortal > div, [data-floating-ui-portal] > div, .ReactModal__Overlay, [class*="GenericModal__overlay"], [data-testid="modal-overlay"]'
            );
            for (const el of overlays) {
                if (
                    el.id === 'rms-titlebar-host' ||
                    el.id === 'rms-fusion-host' ||
                    el.id === 'rms-report-host' ||
                    el.id === 'main' ||
                    el.getAttribute('data-testid') === 'root' ||
                    el.closest('#main-view')
                ) continue;
                const cs = getComputedStyle(el);
                if (cs.position !== 'fixed' || cs.display === 'none') continue;
                const r = el.getBoundingClientRect();
                if (r.width < window.innerWidth * 0.8 || r.height < window.innerHeight * 0.8) continue;
                const dialogs = el.querySelectorAll('[role="dialog"], [role="alertdialog"], [aria-modal="true"], [role="menu"]');
                let hasVisibleDialog = false;
                for (const d of dialogs) {
                    const dcs = getComputedStyle(d);
                    const dr = d.getBoundingClientRect();
                    if (dcs.display !== 'none' && dcs.visibility !== 'hidden' && dr.width > 40 && dr.height > 40) {
                        hasVisibleDialog = true;
                        break;
                    }
                }
                if (!hasVisibleDialog) {
                    el.style.setProperty('display', 'none', 'important');
                    el.style.setProperty('pointer-events', 'none', 'important');
                }
            }
            let anyModalOpen = false;
            for (const d of document.querySelectorAll('[role="dialog"], [role="alertdialog"], [aria-modal="true"]')) {
                const dcs = getComputedStyle(d);
                const dr = d.getBoundingClientRect();
                if (dcs.display !== 'none' && dcs.visibility !== 'hidden' && dr.width > 40 && dr.height > 40) {
                    anyModalOpen = true;
                    break;
                }
            }
            if (!anyModalOpen) {
                for (const rootEl of [document.body, document.getElementById('main'), document.querySelector('[data-testid="root"]')]) {
                    if (rootEl && rootEl.hasAttribute('inert')) {
                        rootEl.removeAttribute('inert');
                    }
                }
                if (document.body && document.body.style.pointerEvents === 'none') {
                    document.body.style.removeProperty('pointer-events');
                }
            }
        }
        window.__rmsSyncFusionShell?.();
    };

    // === Image downscaling & lazy decoding to slash RAM/VRAM ===
    const shrinkSpotifyImageUrl = (raw) => {
        if (typeof raw !== 'string' || !raw.includes('scdn.co') && !raw.includes('spotifycdn.com')) {
            return raw;
        }
        return raw
            .replace('ab67616d0000b273', 'ab67616d00001e02')
            .replace('ab6761610000e5eb', 'ab67616100005174')
            .replace('ab67706f00000003', 'ab67706f00000002')
            .replace('mosaic.scdn.co/640/', 'mosaic.scdn.co/300/');
    };

    const optimizeImgElement = (img) => {
        if (!img || img.tagName !== 'IMG') return;
        if (!img.dataset.rmsOpt) {
            img.dataset.rmsOpt = '1';
            img.decoding = 'async';
            if (!img.loading) img.loading = 'lazy';
            img.addEventListener('error', () => {
                const orig = img.dataset.rmsOrigSrc;
                if (orig && img.src !== orig) {
                    img.dataset.rmsOrigSrc = '';
                    img.src = orig;
                }
            });
        }
        const curSrc = img.getAttribute('src');
        if (curSrc) {
            const shrunk = shrinkSpotifyImageUrl(curSrc);
            if (shrunk !== curSrc) {
                if (!img.dataset.rmsOrigSrc) img.dataset.rmsOrigSrc = curSrc;
                img.setAttribute('src', shrunk);
            }
        }
        const curSrcset = img.getAttribute('srcset');
        if (curSrcset && curSrcset.includes('640w')) {
            const trimmed = curSrcset
                .split(',')
                .filter((part) => !/\s640w\b/.test(part))
                .join(',');
            if (trimmed && trimmed !== curSrcset) {
                img.setAttribute('srcset', trimmed);
            }
        }
    };

    try {
        const srcDesc = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, 'src');
        if (srcDesc && srcDesc.set && srcDesc.get) {
            Object.defineProperty(HTMLImageElement.prototype, 'src', {
                configurable: true,
                enumerable: true,
                get() { return srcDesc.get.call(this); },
                set(val) {
                    const next = shrinkSpotifyImageUrl(val);
                    if (next !== val && !this.dataset.rmsOrigSrc) {
                        this.dataset.rmsOrigSrc = val;
                    }
                    return srcDesc.set.call(this, next);
                }
            });
        }
    } catch (_) {}

    // === Brave-style ad-endpoint fetch pruner & active ad-break skipper ===
    const trackedMedia = new Set();
    let adSkipReported = false;
    let inAdBreak = false;

    const registerMedia = (el) => {
        if (el && (el.tagName === 'AUDIO' || el.tagName === 'VIDEO')) {
            trackedMedia.add(el);
            if (!state.nativeMixer) {
                el.volume = Math.max(0, Math.min(1, state.volume / 100));
                if (!inAdBreak) el.muted = state.muted;
            }
        }
    };

    try {
        const origCreateElement = document.createElement.bind(document);
        document.createElement = function(tagName, options) {
            const el = origCreateElement(tagName, options);
            if (typeof tagName === 'string') {
                const low = tagName.toLowerCase();
                if (low === 'audio' || low === 'video') registerMedia(el);
            }
            return el;
        };
    } catch (_) {}

    // === Spotify account tier auto-detection (Free vs Premium) ===
    let reportedTier = '';
    const reportAccountTier = (tier) => {
        if ((tier !== 'premium' && tier !== 'free') || tier === reportedTier) return;
        reportedTier = tier;
        state.accountTier = tier;
        window.ipc?.postMessage(`account:${tier}`);
    };

    let settledTimer = null;
    const inspectAccountDom = () => {
        const upgrade = document.querySelector(
            '[data-testid="upgrade-button"], [data-testid="explore-premium-button"], a[href*="/premium"]'
        );
        if (upgrade) {
            const text = (upgrade.textContent || '').trim().toLowerCase();
            if (!text || text.includes('premium') || text.includes('upgrade')) {
                if (settledTimer) { clearTimeout(settledTimer); settledTimer = null; }
                reportAccountTier('free');
                return;
            }
        }
        const buttons = document.querySelectorAll('header button, header a, nav button, nav a');
        for (const el of buttons) {
            const txt = (el.textContent || '').trim();
            if (/^(Explore Premium|Upgrade)$/i.test(txt)) {
                if (settledTimer) { clearTimeout(settledTimer); settledTimer = null; }
                reportAccountTier('free');
                return;
            }
        }
        const userWidget = document.querySelector('[data-testid="user-widget-link"]');
        if (userWidget && !reportedTier && !settledTimer) {
            settledTimer = setTimeout(() => {
                settledTimer = null;
                if (!reportedTier) {
                    const stillHasUpgrade = Boolean(
                        document.querySelector('[data-testid="upgrade-button"], [data-testid="explore-premium-button"]')
                    );
                    reportAccountTier(stillHasUpgrade ? 'free' : 'premium');
                }
            }, 2200);
        }
    };

    try {
        const origFetch = window.fetch.bind(window);
        const adEndpointRe = /\/(gabo-receiver-service|sponsored-content)\b|adeventtracker\.spotify\.com/i;
        window.fetch = async function(input, init) {
            const url = typeof input === 'string' ? input : (input && input.url) || '';
            if (state.shield && adEndpointRe.test(url)) {
                window.ipc?.postMessage('ad:skipped');
                return new Response('{}', {
                    status: 200,
                    headers: { 'Content-Type': 'application/json' }
                });
            }
            return origFetch(input, init);
        };
    } catch (_) {}

    const isAdPlaying = () => {
        if (/^Advertisement\b/i.test((document.title || '').trim())) return true;
        return Boolean(
            document.querySelector(
                '[data-testid="context-item-info-ad"], [data-testid="ad-title"], [data-testid="ad-link"]'
            )
        );
    };

    const handleAdPlayback = () => {
        document.querySelectorAll('audio, video').forEach(registerMedia);
        const adNow = state.shield && isAdPlaying();
        if (adNow) {
            inAdBreak = true;
            if (!adSkipReported) {
                adSkipReported = true;
                window.ipc?.postMessage('ad:skipped');
            }
            // Mute audio cleanly during ad breaks without touching MSE currentTime
            // so encrypted Spotify song playback never stalls or errors.
            trackedMedia.forEach((el) => {
                if (el.__rmsSavedMute === undefined) {
                    el.__rmsSavedMute = el.muted;
                }
                el.muted = true;
            });
        } else if (inAdBreak) {
            inAdBreak = false;
            adSkipReported = false;
            trackedMedia.forEach((el) => {
                if (!state.nativeMixer) {
                    el.muted = state.muted;
                    delete el.__rmsSavedMute;
                } else if (el.__rmsSavedMute !== undefined) {
                    el.muted = el.__rmsSavedMute;
                    delete el.__rmsSavedMute;
                }
            });
        }
        if (!state.nativeMixer && !inAdBreak) {
            trackedMedia.forEach((el) => {
                const targetVol = Math.max(0, Math.min(1, state.volume / 100));
                if (Math.abs(el.volume - targetVol) > 0.01) el.volume = targetVol;
                if (el.muted !== state.muted) el.muted = state.muted;
            });
        }
    };

    const detectPlaying = () => {
        if (navigator.mediaSession && navigator.mediaSession.playbackState) {
            if (navigator.mediaSession.playbackState === 'playing') return true;
            if (navigator.mediaSession.playbackState === 'paused') return false;
        }
        const btn = document.querySelector('[data-testid="control-button-playpause"]');
        if (!btn) return null;
        const label = (btn.getAttribute('aria-label') || '').toLowerCase();
        return /pause|pausar|pausieren|pausa|mettre en pause/.test(label);
    };

    const syncPlaybackState = () => {
        const playing = detectPlaying();
        if (playing !== null && playing !== state.playing) {
            state.playing = playing;
            window.ipc?.postMessage(playing ? 'state:playing' : 'state:paused');
        }
    };

    const findDownloadableUrl = () => {
        const mediaRe = /^https:\/\/open\.spotify\.com\/(track|playlist|album|artist|episode|show)\/[A-Za-z0-9_-]+/;
        const pageMatch = location.href.match(mediaRe);
        if (pageMatch) return pageMatch[0];
        const nowPlayingLink = document.querySelector('a[data-testid="context-item-link"]');
        if (nowPlayingLink && nowPlayingLink.href) {
            const trackMatch = nowPlayingLink.href.match(mediaRe);
            if (trackMatch) return trackMatch[0];
        }
        return null;
    };

    const mountTitlebar = () => {
        const existing = document.getElementById('rms-titlebar-host');
        if (existing) {
            if (document.documentElement && existing.parentElement !== document.documentElement) {
                document.documentElement.appendChild(existing);
            }
            return;
        }
        const rootParent = document.documentElement || document.body;
        if (!rootParent) return;

        const host = document.createElement('div');
        host.id = 'rms-titlebar-host';
        host.style.cssText = 'position:fixed;top:0;left:0;right:0;height:38px;z-index:2147483647;pointer-events:auto;';

        const shadow = host.attachShadow({ mode: 'open' });
        shadow.innerHTML = `
            <style>
                :host {
                    --rms-bg: #000000;
                    --rms-pill: oklch(0.18 0.006 250);
                    --rms-popover: oklch(0.22 0.01 250);
                    --rms-border: rgb(255 255 255 / 0.11);
                    --rms-text: oklch(0.95 0 0);
                    --rms-muted: oklch(0.68 0 0);
                    --rms-green: #1ed760;
                    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
                }
                .titlebar {
                    height: 38px;
                    display: flex;
                    align-items: center;
                    justify-content: space-between;
                    gap: 8px;
                    background: var(--rms-bg);
                    border-bottom: 1px solid rgb(255 255 255 / 0.06);
                    padding-left: 12px;
                    user-select: none;
                    box-sizing: border-box;
                }
                .titlebar[data-fusion="1"] {
                    background: transparent;
                    border-bottom: 0;
                    height: 38px;
                    padding: 0 8px 0 14px;
                    pointer-events: none;
                }
                .titlebar[data-fusion="1"] .mac-controls,
                .titlebar[data-fusion="1"] .right {
                    pointer-events: auto;
                }
                .titlebar[data-fusion="1"] .drag-zone {
                    align-self: flex-start;
                    height: 24px;
                    pointer-events: auto;
                }
                .titlebar[data-fusion="1"] .brand-icon,
                .titlebar[data-fusion="1"] .app-title,
                .titlebar[data-fusion="1"] .divider,
                .titlebar[data-fusion="1"] #layout-btn {
                    display: none;
                }
                .titlebar[data-fusion="1"] .tools {
                    display: none;
                }
                @media (max-width: 640px) {
                    .titlebar[data-fusion="1"] #layout-btn {
                        display: inline-flex;
                    }
                }
                .mac-controls {
                    display: none;
                    align-items: center;
                    gap: 8px;
                    height: 100%;
                    padding-right: 6px;
                    flex-shrink: 0;
                }
                .titlebar[data-os="macos"]:not([data-fusion="1"]) {
                    height: 52px;
                    padding-left: 96px;
                }
                .titlebar[data-os="macos"] .mac-controls,
                .titlebar[data-os="macos"] .divider,
                .titlebar[data-os="macos"] .win-controls {
                    display: none !important;
                }
                .mac-dot {
                    appearance: none;
                    border: 0;
                    padding: 0;
                    width: 12px;
                    height: 12px;
                    border-radius: 50%;
                    display: inline-flex;
                    align-items: center;
                    justify-content: center;
                    cursor: default;
                    color: rgba(0, 0, 0, 0.65);
                    box-shadow: inset 0 0 0 0.5px rgba(0, 0, 0, 0.25);
                }
                .mac-dot.close { background: #ff5f57; }
                .mac-dot.min { background: #febc2e; }
                .mac-dot.max { background: #28c840; }
                .mac-dot svg {
                    width: 8px;
                    height: 8px;
                    stroke: currentColor;
                    stroke-width: 1.8;
                    stroke-linecap: round;
                    fill: none;
                    opacity: 0;
                    transition: opacity 110ms ease;
                }
                .mac-controls:hover .mac-dot svg {
                    opacity: 1;
                }
                .titlebar[data-os="linux"] .win-controls {
                    gap: 6px;
                    padding: 0 10px 0 6px;
                    align-items: center;
                }
                .titlebar[data-os="linux"] .win-btn {
                    width: 24px;
                    height: 24px;
                    border-radius: 50%;
                    background: rgb(255 255 255 / 0.07);
                }
                .titlebar[data-os="linux"] .win-btn:hover {
                    background: rgb(255 255 255 / 0.16);
                }
                .titlebar[data-os="linux"] .win-btn.close:hover {
                    background: #e04f44;
                }
                .drag-zone {
                    flex: 1;
                    min-width: 0;
                    height: 100%;
                    display: flex;
                    align-items: center;
                    gap: 9px;
                    cursor: default;
                    overflow: hidden;
                }
                @media (max-width: 620px) {
                    .app-title { display: none; }
                    #layout-label { display: none; }
                }
                .brand-icon {
                    width: 18px;
                    height: 18px;
                    flex-shrink: 0;
                }
                .app-title {
                    font-size: 12.5px;
                    font-weight: 600;
                    color: var(--rms-muted);
                    white-space: nowrap;
                    overflow: hidden;
                    text-overflow: ellipsis;
                }
                .toast {
                    position: fixed;
                    top: 10px;
                    left: 50%;
                    transform: translate(-50%, -4px);
                    padding: 4px 12px;
                    border-radius: 999px;
                    background: oklch(0.20 0.008 260 / 0.94);
                    box-shadow: 0 0 0 1px rgb(255 255 255 / 0.14), 0 8px 20px rgb(0 0 0 / 0.45);
                    font-size: 11.5px;
                    font-weight: 600;
                    color: var(--rms-green);
                    opacity: 0;
                    pointer-events: none;
                    transition: opacity 160ms ease, transform 160ms ease;
                    white-space: nowrap;
                    z-index: 2147483647;
                }
                .toast.visible { opacity: 1; transform: translate(-50%, 0); }
                .right {
                    display: flex;
                    align-items: center;
                    height: 100%;
                    flex-shrink: 0;
                }
                .tools {
                    display: inline-flex;
                    align-items: center;
                    gap: 6px;
                    padding: 0;
                    margin-right: 10px;
                    position: relative;
                }
                .pill {
                    position: relative;
                    appearance: none;
                    border: 0;
                    background: rgb(255 255 255 / 0.06);
                    box-shadow: 0 0 0 1px rgb(255 255 255 / 0.11);
                    backdrop-filter: blur(18px) saturate(1.4);
                    -webkit-backdrop-filter: blur(18px) saturate(1.4);
                    color: var(--rms-text);
                    display: inline-flex;
                    align-items: center;
                    justify-content: center;
                    width: 28px;
                    height: 28px;
                    padding: 0;
                    border-radius: 50%;
                    font-size: 11px;
                    font-weight: 600;
                    cursor: pointer;
                    transition: background-color 140ms ease, color 140ms ease, opacity 140ms ease, box-shadow 140ms ease;
                }
                .pill:hover {
                    background: rgb(255 255 255 / 0.12);
                    box-shadow: 0 0 0 1px rgb(255 255 255 / 0.20);
                }
                .pill:active { background: rgb(255 255 255 / 0.18); }
                .pill.off { color: var(--rms-muted); }
                .pill.dim { opacity: 0.50; }
                .pill.disabled-dl {
                    opacity: 0.34;
                    color: var(--rms-muted);
                }
                .pill.active-shield svg { color: var(--rms-green); }
                .pill.ready-dl svg { color: #de722b; }
                .pill[data-hover-info]::after {
                    content: attr(data-hover-info);
                    position: absolute;
                    top: calc(100% + 7px);
                    right: 0;
                    padding: 4px 9px;
                    border-radius: 8px;
                    background: oklch(0.20 0.008 260 / 0.96);
                    box-shadow: 0 0 0 1px rgb(255 255 255 / 0.14), 0 8px 20px rgb(0 0 0 / 0.55);
                    color: var(--rms-text);
                    font-size: 11px;
                    font-weight: 600;
                    font-variant-numeric: tabular-nums;
                    white-space: nowrap;
                    opacity: 0;
                    pointer-events: none;
                    transform: translateY(-2px);
                    transition: opacity 130ms ease, transform 130ms ease;
                    z-index: 2147483647;
                }
                .pill[data-hover-info]:hover::after {
                    opacity: 1;
                    transform: translateY(0);
                }
                .pill.update-pill {
                    display: none;
                    width: auto;
                    padding: 0 10px;
                    gap: 5px;
                    border-radius: 999px;
                    background: rgb(30 215 96 / 0.16);
                    color: var(--rms-green);
                }
                .pill.update-pill.visible { display: inline-flex; }
                .pill.update-pill:hover { background: rgb(30 215 96 / 0.28); }
                .pill svg {
                    width: 14px;
                    height: 14px;
                    stroke: currentColor;
                    fill: none;
                    stroke-width: 1.85;
                    stroke-linecap: round;
                    stroke-linejoin: round;
                }
                .divider {
                    width: 1px;
                    height: 16px;
                    background: rgb(255 255 255 / 0.12);
                }
                .win-controls {
                    display: inline-flex;
                    align-items: stretch;
                    height: 100%;
                }
                .win-btn {
                    appearance: none;
                    border: 0;
                    background: transparent;
                    color: oklch(0.86 0 0);
                    width: 44px;
                    height: 100%;
                    display: inline-flex;
                    align-items: center;
                    justify-content: center;
                    cursor: default;
                    transition: background-color 120ms ease, color 120ms ease;
                }
                .win-btn:hover { background: rgb(255 255 255 / 0.10); color: #ffffff; }
                .win-btn.close:hover { background: #c42b1c; color: #ffffff; }
                .win-btn svg {
                    width: 12px;
                    height: 12px;
                    stroke: currentColor;
                    fill: none;
                    stroke-width: 1.4;
                    stroke-linecap: round;
                }
                .popover {
                    position: absolute;
                    top: calc(100% + 8px);
                    right: 0;
                    width: 248px;
                    padding: 12px;
                    border-radius: 14px;
                    background: #1c1d22;
                    backdrop-filter: none;
                    -webkit-backdrop-filter: none;
                    box-shadow: 0 0 0 1px var(--rms-border), 0 16px 36px rgb(0 0 0 / 0.65);
                    color: var(--rms-text);
                    display: none;
                    flex-direction: column;
                    gap: 10px;
                    z-index: 2147483647;
                }
                .pop-sep {
                    height: 1px;
                    background: rgb(255 255 255 / 0.1);
                }
                .pop-btn {
                    appearance: none;
                    border: 1px solid rgb(255 255 255 / 0.12);
                    border-radius: 8px;
                    background: rgb(255 255 255 / 0.06);
                    color: var(--rms-text);
                    font-size: 11.5px;
                    font-weight: 600;
                    padding: 7px 10px;
                    cursor: pointer;
                    text-align: left;
                    display: flex;
                    align-items: center;
                    justify-content: space-between;
                    gap: 6px;
                }
                .pop-btn:hover { background: rgb(255 255 255 / 0.12); }
                .pop-btn.warn {
                    border-color: rgb(222 114 43 / 0.45);
                    color: #f3a46b;
                }
                .spotdl-setup {
                    display: none;
                    flex-direction: column;
                    gap: 8px;
                    padding: 9px;
                    border-radius: 10px;
                    background: rgb(0 0 0 / 0.35);
                    border: 1px solid rgb(255 255 255 / 0.1);
                    font-size: 11px;
                    line-height: 1.4;
                    color: var(--rms-muted);
                }
                .spotdl-setup.open { display: flex; }
                .spotdl-setup code {
                    background: rgb(255 255 255 / 0.08);
                    padding: 2px 5px;
                    border-radius: 4px;
                    color: var(--rms-green);
                    font-size: 10.5px;
                }
                .popover.open { display: flex; }
                .row {
                    display: flex;
                    align-items: center;
                    justify-content: space-between;
                    gap: 8px;
                }
                .label { font-size: 12px; font-weight: 600; color: var(--rms-text); }
                .pct {
                    font-size: 12px;
                    font-weight: 700;
                    font-variant-numeric: tabular-nums;
                    color: var(--rms-green);
                }
                input[type="range"] {
                    -webkit-appearance: none;
                    width: 100%;
                    height: 6px;
                    border-radius: 999px;
                    background: rgb(255 255 255 / 0.16);
                    outline: none;
                    cursor: pointer;
                }
                input[type="range"]::-webkit-slider-thumb {
                    -webkit-appearance: none;
                    width: 14px;
                    height: 14px;
                    border-radius: 50%;
                    background: #ffffff;
                    box-shadow: 0 1px 4px rgb(0 0 0 / 0.5);
                    cursor: pointer;
                }
                .mute-btn {
                    appearance: none;
                    border: 0;
                    border-radius: 8px;
                    padding: 6px 10px;
                    font-size: 11.5px;
                    font-weight: 600;
                    color: var(--rms-text);
                    background: rgb(255 255 255 / 0.08);
                    box-shadow: 0 0 0 1px rgb(255 255 255 / 0.08);
                    cursor: pointer;
                }
                .mute-btn:hover { background: rgb(255 255 255 / 0.14); }
                .mute-btn.muted {
                    background: rgb(239 68 68 / 0.20);
                    color: oklch(0.88 0.08 25);
                }
                .sub { font-size: 10.5px; color: var(--rms-muted); text-align: center; }
            </style>
            <div class="titlebar" id="titlebar" data-os="windows">
                <div class="mac-controls" id="mac-controls">
                    <button class="mac-dot close" id="mac-close" title="Close" aria-label="Close window">
                        <svg viewBox="0 0 10 10"><line x1="2.2" y1="2.2" x2="7.8" y2="7.8"/><line x1="7.8" y1="2.2" x2="2.2" y2="7.8"/></svg>
                    </button>
                    <button class="mac-dot min" id="mac-min" title="Minimize" aria-label="Minimize window">
                        <svg viewBox="0 0 10 10"><line x1="2" y1="5" x2="8" y2="5"/></svg>
                    </button>
                    <button class="mac-dot max" id="mac-max" title="Zoom" aria-label="Maximize window">
                        <svg viewBox="0 0 10 10"><polyline points="5.5 2 8 2 8 4.5"/><polyline points="4.5 8 2 8 2 5.5"/></svg>
                    </button>
                </div>
                <div class="drag-zone" id="drag-zone">
                    <svg class="brand-icon" viewBox="0 0 24 24">
                        <defs>
                            <radialGradient id="rms-rust-grad" cx="34%" cy="28%" r="76%">
                                <stop offset="0%" stop-color="#2c2624"/>
                                <stop offset="56%" stop-color="#1b1817"/>
                                <stop offset="86%" stop-color="#6e3e22"/>
                                <stop offset="100%" stop-color="#3a2013"/>
                            </radialGradient>
                            <linearGradient id="rms-rim-grad" x1="15%" y1="12%" x2="85%" y2="88%">
                                <stop offset="0%" stop-color="#d18752" stop-opacity="0.82"/>
                                <stop offset="55%" stop-color="#a96136" stop-opacity="0.38"/>
                                <stop offset="100%" stop-color="#6e3e22" stop-opacity="0.88"/>
                            </linearGradient>
                        </defs>
                        <circle cx="12" cy="12" r="10.8" fill="url(#rms-rust-grad)" stroke="url(#rms-rim-grad)" stroke-width="0.9"/>
                        <path d="M2.6 9.3c1.8-2.7 4.4-4 6.9-3-2 1.3-3.5 3.6-4.5 6.5-.9-.8-1.9-2-2.4-3.5z" fill="#a96136" opacity="0.48"/>
                        <path d="M16.1 18.6c2.1-1.3 3.7-3.5 4.2-5.8-1.7 1.8-3.6 2.7-6.3 3.3.7 1 1.3 1.8 2.1 2.5z" fill="#d18752" opacity="0.42"/>
                        <path d="M6.8 9.2c3.5-1.1 7.6-.8 10.6.9M7.6 12.6c2.9-.8 6.2-.6 8.7.8M8.4 15.8c2.3-.6 4.9-.4 6.9.6"
                              stroke="#ece0d6" stroke-width="1.85" stroke-linecap="round" fill="none"/>
                    </svg>
                    <span class="app-title" id="app-title">Spotify</span>
                    <span class="toast" id="toast"></span>
                </div>
                <div class="right">
                    <div class="tools">
                        <button class="pill update-pill" id="upd-btn" title="New version downloaded — click to restart & update">
                            <svg viewBox="0 0 24 24"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><polyline points="21 3 21 9 15 9"/></svg>
                            <span id="upd-label">Update</span>
                        </button>
                        <button class="pill" id="dl-btn" title="Download song / playlist / album with spotdl">
                            <svg viewBox="0 0 24 24"><path d="M12 3v12"/><polyline points="7 10 12 15 17 10"/><path d="M5 20h14"/></svg>
                        </button>
                        <button class="pill active-shield" id="shield-btn" data-hover-info="Ad Shield On • 0 blocked" aria-label="Toggle Brave Ad Shield">
                            <svg viewBox="0 0 24 24"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
                        </button>
                        <button class="pill active-shield" id="layout-btn" data-hover-info="UI Layout: Fusion" aria-label="Toggle UI Layout">
                            <svg viewBox="0 0 24 24"><rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/></svg>
                        </button>
                        <button class="pill" id="vol-btn" data-hover-info="Volume: 100%" aria-label="App Volume">
                            <svg id="vol-icon" viewBox="0 0 24 24"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/></svg>
                        </button>
                        <div class="popover" id="vol-pop">
                            <div class="row">
                                <span class="label">App Volume</span>
                                <span class="pct" id="pop-pct">100%</span>
                            </div>
                            <input id="vol-range" type="range" min="0" max="100" value="100" />
                            <button class="mute-btn" id="mute-btn">Mute App</button>
                            <div class="pop-sep"></div>
                            <div class="row">
                                <span class="label" style="font-size:11px;color:var(--rms-muted)">Spotify Tier</span>
                                <span class="pct" style="font-size:11px" id="tier-label">Detecting</span>
                            </div>
                            <button class="pop-btn" id="layout-toggle-btn">
                                <span>UI Layout</span>
                                <span id="layout-state-label">Fusion</span>
                            </button>
                            <button class="pop-btn" id="spotdl-toggle-btn">
                                <span>spotdl Downloads</span>
                                <span id="spotdl-state-label">Enabled</span>
                            </button>
                            <div class="spotdl-setup" id="spotdl-setup-card">
                                <div><strong>spotdl wasn't found in PATH.</strong> Install via <code>pip install spotdl</code> or decline to hide downloads cleanly.</div>
                                <button class="pop-btn" id="spotdl-proceed-btn">Try Download Anyway</button>
                                <button class="pop-btn warn" id="spotdl-decline-btn">Decline &amp; Disable Button</button>
                            </div>
                            <button class="pop-btn" id="feedback-btn">
                                <span>Feature Request / Feedback</span>
                                <span>↗</span>
                            </button>
                            <div class="sub">RustMySpotify • v0.2.4</div>
                        </div>
                    </div>
                    <div class="divider"></div>
                    <div class="win-controls">
                        <button class="win-btn" id="min-btn" title="Minimize">
                            <svg viewBox="0 0 12 12"><line x1="1" y1="6" x2="11" y2="6"/></svg>
                        </button>
                        <button class="win-btn" id="max-btn" title="Maximize">
                            <svg id="max-icon" viewBox="0 0 12 12"><rect x="1.5" y="1.5" width="9" height="9" rx="1"/></svg>
                        </button>
                        <button class="win-btn close" id="close-btn" title="Close">
                            <svg viewBox="0 0 12 12"><line x1="2" y1="2" x2="10" y2="10"/><line x1="10" y1="2" x2="2" y2="10"/></svg>
                        </button>
                    </div>
                </div>
            </div>
        `;

        const titlebar = shadow.getElementById('titlebar');
        const macClose = shadow.getElementById('mac-close');
        const macMin = shadow.getElementById('mac-min');
        const macMax = shadow.getElementById('mac-max');
        const dragZone = shadow.getElementById('drag-zone');
        const appTitle = shadow.getElementById('app-title');
        const toast = shadow.getElementById('toast');
        const updBtn = shadow.getElementById('upd-btn');
        const updLabel = shadow.getElementById('upd-label');
        const dlBtn = shadow.getElementById('dl-btn');
        const shieldBtn = shadow.getElementById('shield-btn');
        const layoutBtn = shadow.getElementById('layout-btn');
        const layoutToggleBtn = shadow.getElementById('layout-toggle-btn');
        const layoutStateLabel = shadow.getElementById('layout-state-label');
        const volBtn = shadow.getElementById('vol-btn');
        const volIcon = shadow.getElementById('vol-icon');
        const pop = shadow.getElementById('vol-pop');
        const popPct = shadow.getElementById('pop-pct');
        const range = shadow.getElementById('vol-range');
        const muteBtn = shadow.getElementById('mute-btn');
        const tierLabel = shadow.getElementById('tier-label');
        const spotdlToggleBtn = shadow.getElementById('spotdl-toggle-btn');
        const spotdlStateLabel = shadow.getElementById('spotdl-state-label');
        const spotdlSetupCard = shadow.getElementById('spotdl-setup-card');
        const spotdlProceedBtn = shadow.getElementById('spotdl-proceed-btn');
        const spotdlDeclineBtn = shadow.getElementById('spotdl-decline-btn');
        const feedbackBtn = shadow.getElementById('feedback-btn');
        const minBtn = shadow.getElementById('min-btn');
        const maxBtn = shadow.getElementById('max-btn');
        const maxIcon = shadow.getElementById('max-icon');
        const closeBtn = shadow.getElementById('close-btn');

        let toastTimer = null;
        const showToast = (msg) => {
            toast.textContent = msg;
            toast.classList.add('visible');
            if (toastTimer) clearTimeout(toastTimer);
            toastTimer = setTimeout(() => toast.classList.remove('visible'), 2600);
        };

        const render = () => {
            const isFusion = document.documentElement?.dataset.rmsUi === 'fusion';
            host.style.pointerEvents = isFusion ? 'none' : 'auto';
            host.style.height = (!isFusion && state.platformOs === 'macos') ? '52px' : '38px';
            titlebar.dataset.os = state.platformOs;
            titlebar.dataset.fusion = isFusion ? '1' : '0';
            const rawTitle = (document.title || '').trim();
            appTitle.textContent = !rawTitle || /Spotify\s*[–-]\s*Web Player/i.test(rawTitle)
                ? 'Spotify'
                : rawTitle;

            const hasDl = state.spotdlEnabled && Boolean(findDownloadableUrl());
            dlBtn.classList.toggle('ready-dl', hasDl);
            dlBtn.classList.toggle('dim', state.spotdlEnabled && !hasDl);
            dlBtn.classList.toggle('disabled-dl', !state.spotdlEnabled);
            dlBtn.title = state.spotdlEnabled
                ? (state.spotdlAvailable
                    ? 'Download song / playlist / album with spotdl'
                    : 'spotdl not found in PATH — click to set up or decline')
                : 'Downloads disabled (re-enable in settings)';

            spotdlStateLabel.textContent = state.spotdlEnabled ? 'Enabled' : 'Disabled';
            if (!state.spotdlEnabled) spotdlSetupCard.classList.remove('open');

            if (state.accountTier === 'premium') {
                tierLabel.textContent = 'Premium (Shield Auto-Off)';
            } else if (state.accountTier === 'free') {
                tierLabel.textContent = 'Free (Shield Auto-On)';
            } else {
                tierLabel.textContent = 'Detecting';
            }

            if (state.updateVersion) {
                updBtn.classList.add('visible');
                updLabel.textContent = `Update v${state.updateVersion}`;
            } else {
                updBtn.classList.remove('visible');
            }

            shieldBtn.classList.toggle('active-shield', state.shield);
            shieldBtn.classList.toggle('off', !state.shield);
            shieldBtn.dataset.hoverInfo = state.shield
                ? `Ad Shield On • ${state.blocked} blocked`
                : 'Ad Shield Off • Click to enable';
            shieldBtn.title = shieldBtn.dataset.hoverInfo;

            const canFusion = state.platformOs === 'macos';
            layoutBtn.style.display = canFusion ? '' : 'none';
            layoutToggleBtn.style.display = canFusion ? 'flex' : 'none';
            layoutBtn.classList.toggle('active-shield', state.redesign && canFusion);
            layoutBtn.classList.toggle('off', !(state.redesign && canFusion));
            layoutStateLabel.textContent = (state.redesign && canFusion) ? 'Fusion' : 'Classic';
            layoutBtn.dataset.hoverInfo = (state.redesign && canFusion)
                ? 'Switch to Classic Spotify UI'
                : 'Switch to Fusion Redesign';
            layoutBtn.title = layoutBtn.dataset.hoverInfo;
            applyUiMode();

            range.value = String(state.volume);
            const pctText = state.muted ? 'Muted' : `${state.volume}%`;
            popPct.textContent = pctText;
            volBtn.classList.toggle('off', state.muted || state.volume === 0);
            volBtn.dataset.hoverInfo = state.muted ? 'Audio Muted' : `App Volume: ${state.volume}%`;
            volBtn.title = `${volBtn.dataset.hoverInfo} (Click for mixer & settings)`;
            muteBtn.classList.toggle('muted', state.muted);
            muteBtn.textContent = state.muted ? 'Unmute App' : 'Mute App';
            volIcon.innerHTML = state.muted || state.volume === 0
                ? '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><line x1="23" y1="9" x2="17" y2="15"/><line x1="17" y1="9" x2="23" y2="15"/>'
                : '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/>';

            maxBtn.title = state.maximized ? 'Restore' : 'Maximize';
            maxIcon.innerHTML = state.maximized
                ? '<rect x="1.5" y="3.5" width="7" height="7" rx="0.8"/><path d="M3.5 3.5V2a.5.5 0 0 1 .5-.5h6a.5.5 0 0 1 .5.5v6a.5.5 0 0 1-.5.5H8.5"/>'
                : '<rect x="1.5" y="1.5" width="9" height="9" rx="1"/>';
        };

        dragZone.addEventListener('mousedown', (e) => {
            if (e.button === 0 && e.detail === 1) {
                window.ipc?.postMessage('win:drag');
            }
        });
        dragZone.addEventListener('dblclick', (e) => {
            if (e.button === 0) {
                window.ipc?.postMessage('win:maximize');
            }
        });

        minBtn.addEventListener('click', () => window.ipc?.postMessage('win:minimize'));
        maxBtn.addEventListener('click', () => window.ipc?.postMessage('win:maximize'));
        closeBtn.addEventListener('click', () => window.ipc?.postMessage('win:close'));
        macMin.addEventListener('click', () => window.ipc?.postMessage('win:minimize'));
        macMax.addEventListener('click', () => window.ipc?.postMessage('win:maximize'));
        macClose.addEventListener('click', () => window.ipc?.postMessage('win:close'));

        updBtn.addEventListener('click', (e) => {
            e.stopPropagation();
            window.ipc?.postMessage('update:apply');
        });

        dlBtn.addEventListener('click', (e) => {
            e.stopPropagation();
            if (!state.spotdlEnabled) {
                pop.classList.add('open');
                showToast('Downloads disabled — re-enable in menu');
                return;
            }
            const target = findDownloadableUrl();
            if (!target) {
                showToast('Open a song, playlist, or album first');
                return;
            }
            if (!state.spotdlAvailable) {
                pop.classList.add('open');
                spotdlSetupCard.classList.add('open');
                return;
            }
            window.ipc?.postMessage(`spotdl:${target}`);
        });

        spotdlToggleBtn.addEventListener('click', () => {
            window.ipc?.postMessage('spotdl:toggle');
        });

        spotdlProceedBtn.addEventListener('click', () => {
            spotdlSetupCard.classList.remove('open');
            pop.classList.remove('open');
            const target = findDownloadableUrl();
            if (!target) {
                showToast('Open a song, playlist, or album first');
                return;
            }
            window.ipc?.postMessage(`spotdl:${target}`);
        });

        spotdlDeclineBtn.addEventListener('click', () => {
            spotdlSetupCard.classList.remove('open');
            pop.classList.remove('open');
            window.ipc?.postMessage('spotdl:disable');
        });

        feedbackBtn.addEventListener('click', () => {
            pop.classList.remove('open');
            window.__rmsOpenReportModal?.('feature');
        });

        shieldBtn.addEventListener('click', (e) => {
            e.stopPropagation();
            window.ipc?.postMessage('shield:toggle');
        });

        layoutBtn.addEventListener('click', (e) => {
            e.stopPropagation();
            window.ipc?.postMessage('layout:toggle');
        });

        layoutToggleBtn.addEventListener('click', () => {
            window.ipc?.postMessage('layout:toggle');
        });

        volBtn.addEventListener('click', (e) => {
            e.stopPropagation();
            pop.classList.toggle('open');
        });

        pop.addEventListener('click', (e) => e.stopPropagation());
        document.addEventListener('click', () => pop.classList.remove('open'));

        let rafPending = false;
        range.addEventListener('input', () => {
            state.volume = Number(range.value);
            if (state.volume > 0 && state.muted) state.muted = false;
            render();
            if (!rafPending) {
                rafPending = true;
                requestAnimationFrame(() => {
                    rafPending = false;
                    window.ipc?.postMessage(`volume:${state.volume}`);
                });
            }
        });

        muteBtn.addEventListener('click', () => {
            window.ipc?.postMessage('mute:toggle');
        });

        window.__rmsSync = (next) => {
            if (typeof next.shield === 'boolean') state.shield = next.shield;
            if (typeof next.blocked === 'number') state.blocked = next.blocked;
            if (typeof next.volume === 'number') state.volume = next.volume;
            if (typeof next.muted === 'boolean') state.muted = next.muted;
            if (typeof next.maximized === 'boolean') state.maximized = next.maximized;
            if (typeof next.updateVersion === 'string') state.updateVersion = next.updateVersion;
            if (typeof next.nativeMixer === 'boolean') state.nativeMixer = next.nativeMixer;
            if (typeof next.spotdlEnabled === 'boolean') state.spotdlEnabled = next.spotdlEnabled;
            if (typeof next.spotdlAvailable === 'boolean') state.spotdlAvailable = next.spotdlAvailable;
            if (typeof next.accountTier === 'string' && next.accountTier) state.accountTier = next.accountTier;
            if (typeof next.redesign === 'boolean') state.redesign = next.redesign && state.platformOs === 'macos';
            if (typeof next.nativeSettings === 'boolean') state.nativeSettings = next.nativeSettings;
            if (typeof next.platformOs === 'string' && next.platformOs) state.platformOs = next.platformOs;
            if (typeof next.toast === 'string' && next.toast) showToast(next.toast);
            applyUiMode();
            if (!state.nativeMixer && !inAdBreak) {
                trackedMedia.forEach((el) => {
                    el.volume = Math.max(0, Math.min(1, state.volume / 100));
                    el.muted = state.muted;
                });
            }
            render();
        };

        window.__rmsSyncFusionShell = () => {};

        const mountFusionShell = () => {
            if (document.getElementById('rms-fusion-host')) return;
            const fusionHost = document.createElement('div');
            fusionHost.id = 'rms-fusion-host';
            fusionHost.style.cssText = 'position:fixed;inset:0;pointer-events:none;z-index:2147483645;display:none;';
            const fShadow = fusionHost.attachShadow({ mode: 'open' });
            fShadow.innerHTML = `
                <style>
                    :host {
                        --f-side: rgb(22 22 24 / 0.96);
                        --f-glass: rgb(28 28 32 / 0.86);
                        --f-rule: rgb(255 255 255 / 0.085);
                        --f-rule-hi: rgb(255 255 255 / 0.16);
                        --f-hover: rgb(255 255 255 / 0.08);
                        --f-active: rgb(255 255 255 / 0.13);
                        --f-green: #1ed760;
                        --f-rust: #de722b;
                        --f-ink: oklch(0.96 0 0);
                        --f-dim: oklch(0.75 0 0);
                        --f-mute: oklch(0.55 0 0);
                        font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", Roboto, sans-serif;
                    }
                    @media (prefers-color-scheme: light) {
                        :host-context(html[data-rms-os="macos"]) {
                            --f-side: transparent;
                            --f-glass: rgb(246 246 248 / 0.78);
                            --f-rule: rgb(0 0 0 / 0.10);
                            --f-rule-hi: rgb(0 0 0 / 0.18);
                            --f-hover: rgb(0 0 0 / 0.06);
                            --f-active: rgb(0 0 0 / 0.11);
                            --f-ink: oklch(0.16 0 0);
                            --f-dim: oklch(0.36 0 0);
                            --f-mute: oklch(0.48 0 0);
                        }
                    }
                    * { box-sizing: border-box; }
                    button { font: inherit; color: inherit; background: none; border: 0; cursor: pointer; }

                    /* Mobile / Mini-Player Sidebar Opener */
                    .mob-menu-btn {
                        display: none;
                        position: fixed;
                        top: 8px;
                        left: 10px;
                        width: 30px;
                        height: 30px;
                        border-radius: 999px;
                        background: rgb(28 28 32 / 0.85);
                        border: 1px solid var(--f-rule-hi);
                        backdrop-filter: blur(18px);
                        color: var(--f-ink);
                        align-items: center;
                        justify-content: center;
                        pointer-events: auto;
                        z-index: 4;
                    }

                    /* Left Apple HIG Sidebar */
                    .sidebar {
                        position: fixed;
                        top: 0;
                        left: 0;
                        bottom: 0;
                        width: 220px;
                        background: var(--f-side);
                        border-right: 1px solid var(--f-rule);
                        display: flex;
                        flex-direction: column;
                        pointer-events: auto;
                        user-select: none;
                        z-index: 3;
                    }
                    .side-drag {
                        height: 44px;
                        flex-shrink: 0;
                        display: flex;
                        align-items: center;
                        padding: 0 14px;
                        gap: 8px;
                    }
                    .side-logo {
                        width: 18px;
                        height: 18px;
                        flex-shrink: 0;
                    }
                    .side-brand {
                        font-size: 12.5px;
                        font-weight: 700;
                        color: oklch(0.84 0.02 44);
                        letter-spacing: -0.015em;
                    }
                    .sidebar[data-os="macos"] {
                        background: transparent;
                        backdrop-filter: blur(48px) saturate(1.8);
                        -webkit-backdrop-filter: blur(48px) saturate(1.8);
                        border-right: 0;
                    }
                    .sidebar[data-os="macos"] .side-drag {
                        height: 52px;
                        padding-left: 96px;
                    }
                    .sidebar[data-os="macos"] .side-logo,
                    .sidebar[data-os="macos"] .side-brand {
                        display: none;
                    }
                    .nav-item .pl-cov {
                        width: 18px;
                        height: 18px;
                        border-radius: 4px;
                        object-fit: cover;
                        flex-shrink: 0;
                        box-shadow: 0 0 0 1px rgb(255 255 255 / 0.12);
                    }
                    .side-bottom {
                        position: relative;
                        border-top: 1px solid var(--f-rule);
                        padding: 8px 12px 11px;
                        display: flex;
                        flex-direction: column;
                        gap: 8px;
                        flex-shrink: 0;
                    }
                    .side-settings-btn {
                        width: 100%;
                        height: 30px;
                        padding: 0 10px;
                        border-radius: 8px;
                        background: rgb(255 255 255 / 0.055);
                        border: 1px solid rgb(255 255 255 / 0.09);
                        font-size: 12px;
                        font-weight: 600;
                        color: var(--f-dim);
                        display: flex;
                        align-items: center;
                        justify-content: space-between;
                        gap: 8px;
                        transition: background-color 120ms ease, color 120ms ease;
                    }
                    .side-settings-btn:hover,
                    .side-settings-btn.open {
                        background: rgb(255 255 255 / 0.11);
                        color: var(--f-ink);
                    }
                    .side-settings-left {
                        display: inline-flex;
                        align-items: center;
                        gap: 8px;
                    }
                    .side-settings-left svg {
                        width: 14px;
                        height: 14px;
                        stroke: var(--f-green);
                        fill: none;
                        stroke-width: 1.9;
                        stroke-linecap: round;
                        stroke-linejoin: round;
                        flex-shrink: 0;
                    }
                    .side-settings-badge {
                        display: none;
                        width: 7px;
                        height: 7px;
                        border-radius: 50%;
                        background: var(--f-green);
                        flex-shrink: 0;
                    }
                    .side-settings-badge.visible { display: inline-block; }
                    .settings-pop {
                        display: none;
                        position: fixed;
                        left: 12px;
                        bottom: 92px;
                        width: 264px;
                        max-height: calc(100vh - 120px);
                        overflow-y: auto;
                        padding: 12px;
                        border-radius: 16px;
                        background: rgb(32 32 38 / 0.80);
                        backdrop-filter: blur(28px) saturate(1.8);
                        -webkit-backdrop-filter: blur(28px) saturate(1.8);
                        border: 0.5px solid rgb(255 255 255 / 0.18);
                        box-shadow: 0 20px 50px rgb(0 0 0 / 0.65);
                        color: var(--f-ink);
                        flex-direction: column;
                        gap: 8px;
                        pointer-events: auto;
                        z-index: 8;
                    }
                    .settings-pop.open { display: flex; }
                    .set-row {
                        display: flex;
                        align-items: center;
                        justify-content: space-between;
                        gap: 8px;
                        font-size: 11.5px;
                    }
                    .set-lbl { font-weight: 600; color: var(--f-ink); }
                    .set-val { font-weight: 600; color: var(--f-green); font-variant-numeric: tabular-nums; }
                    .set-sep { height: 1px; background: rgb(255 255 255 / 0.10); margin: 2px 0; }
                    .set-btn {
                        width: 100%;
                        padding: 7px 10px;
                        border-radius: 9px;
                        background: rgb(255 255 255 / 0.07);
                        border: 0.5px solid rgb(255 255 255 / 0.12);
                        color: var(--f-ink);
                        font-size: 11.5px;
                        font-weight: 600;
                        display: flex;
                        align-items: center;
                        justify-content: space-between;
                        gap: 8px;
                        text-align: left;
                    }
                    .set-btn:hover { background: rgb(255 255 255 / 0.14); }
                    .set-btn.accent {
                        background: rgb(30 215 96 / 0.18);
                        border-color: rgb(30 215 96 / 0.38);
                        color: var(--f-green);
                    }
                    .set-btn.warn {
                        border-color: rgb(222 114 43 / 0.45);
                        color: #f3a46b;
                    }
                    .set-btn-group {
                        display: grid;
                        grid-template-columns: 1fr 1fr;
                        gap: 6px;
                    }
                    .set-setup {
                        display: none;
                        flex-direction: column;
                        gap: 6px;
                        padding: 8px;
                        border-radius: 10px;
                        background: rgb(0 0 0 / 0.30);
                        border: 0.5px solid rgb(255 255 255 / 0.12);
                        font-size: 11px;
                        color: var(--f-dim);
                        line-height: 1.4;
                    }
                    .set-setup.open { display: flex; }
                    .set-setup code {
                        background: rgb(255 255 255 / 0.10);
                        padding: 1px 4px;
                        border-radius: 4px;
                        color: var(--f-green);
                    }
                    .set-sub {
                        font-size: 10.5px;
                        color: var(--f-mute);
                        text-align: center;
                        padding-top: 2px;
                    }
                    .side-scroll {
                        flex: 1;
                        min-height: 0;
                        overflow-y: auto;
                        padding: 4px 10px 18px;
                        display: flex;
                        flex-direction: column;
                        gap: 14px;
                        mask-image: linear-gradient(180deg, black 0%, black calc(100% - 14px), transparent 100%);
                        -webkit-mask-image: linear-gradient(180deg, black 0%, black calc(100% - 14px), transparent 100%);
                    }
                    .side-scroll::-webkit-scrollbar { width: 4px; }
                    .side-scroll::-webkit-scrollbar-thumb { background: rgb(255 255 255 / 0.14); border-radius: 4px; }
                    .nav-sec { display: flex; flex-direction: column; gap: 2px; }
                    .sec-cap {
                        padding: 4px 10px 3px;
                        font-size: 10.5px;
                        font-weight: 600;
                        color: var(--f-mute);
                    }
                    .nav-item {
                        width: 100%;
                        padding: 6px 10px;
                        border-radius: 8px;
                        display: flex;
                        align-items: center;
                        gap: 9px;
                        font-size: 13px;
                        font-weight: 500;
                        color: var(--f-dim);
                        text-align: left;
                        transition: background-color 120ms ease, color 120ms ease;
                    }
                    .nav-item:hover { background: rgb(255 255 255 / 0.055); color: var(--f-ink); }
                    .nav-item.active {
                        background: rgb(255 255 255 / 0.10);
                        color: var(--f-ink);
                        font-weight: 600;
                    }
                    .nav-item svg {
                        width: 15px;
                        height: 15px;
                        stroke: var(--f-green);
                        fill: none;
                        stroke-width: 1.85;
                        stroke-linecap: round;
                        stroke-linejoin: round;
                        flex-shrink: 0;
                    }
                    .nav-item span {
                        white-space: nowrap;
                        overflow: hidden;
                        text-overflow: ellipsis;
                    }

                    /* Bottom Sidebar User + Classic Pill Footer */
                    .side-foot {
                        padding: 2px 0;
                        display: flex;
                        align-items: center;
                        justify-content: space-between;
                        gap: 8px;
                        flex-shrink: 0;
                    }
                    .user-pill {
                        display: flex;
                        align-items: center;
                        gap: 8px;
                        min-width: 0;
                        flex: 1;
                        text-align: left;
                    }
                    .user-ava {
                        width: 24px;
                        height: 24px;
                        border-radius: 50%;
                        background: rgb(255 255 255 / 0.12);
                        color: var(--f-ink);
                        font-size: 11px;
                        font-weight: 700;
                        display: grid;
                        place-items: center;
                        overflow: hidden;
                        flex-shrink: 0;
                    }
                    .user-ava img { width: 100%; height: 100%; object-fit: cover; display: block; }
                    .user-name {
                        font-size: 12px;
                        font-weight: 600;
                        color: var(--f-ink);
                        white-space: nowrap;
                        overflow: hidden;
                        text-overflow: ellipsis;
                    }
                    .classic-btn {
                        padding: 4px 10px;
                        border-radius: 999px;
                        background: rgb(255 255 255 / 0.08);
                        border: 1px solid rgb(255 255 255 / 0.12);
                        font-size: 11px;
                        font-weight: 600;
                        color: var(--f-dim);
                        flex-shrink: 0;
                    }
                    .classic-btn:hover { background: rgb(255 255 255 / 0.15); color: var(--f-ink); }

                    /* Full-Width Apple Music Search Bar on /search */
                    .search-wrap {
                        display: none;
                        position: fixed;
                        top: 52px;
                        left: 244px;
                        right: 24px;
                        width: auto;
                        height: 40px;
                        padding: 0 14px;
                        border-radius: 10px;
                        background: #1f2025;
                        border: 1px solid rgb(255 255 255 / 0.12);
                        box-shadow: 0 6px 20px rgb(0 0 0 / 0.32);
                        align-items: center;
                        gap: 10px;
                        pointer-events: auto;
                        z-index: 4;
                    }
                    .search-wrap:focus-within {
                        border-color: var(--f-green);
                        box-shadow: 0 0 0 2px rgb(30 215 96 / 0.22), 0 6px 20px rgb(0 0 0 / 0.36);
                    }
                    .search-wrap.open { display: flex; }
                    .search-wrap svg { width: 15px; height: 15px; stroke: var(--f-mute); fill: none; stroke-width: 2; flex-shrink: 0; }
                    .search-wrap input {
                        flex: 1;
                        width: 100%;
                        min-width: 0;
                        background: transparent;
                        border: 0;
                        outline: none;
                        color: var(--f-ink);
                        font: inherit;
                        font-size: 13.5px;
                        caret-color: var(--f-green);
                    }
                    .search-wrap input::-webkit-search-cancel-button,
                    .search-wrap input::-webkit-search-decoration,
                    .search-wrap input::-webkit-search-results-button,
                    .search-wrap input::-webkit-search-results-decoration {
                        -webkit-appearance: none;
                        appearance: none;
                        display: none;
                    }
                    .search-clear {
                        display: none;
                        width: 20px;
                        height: 20px;
                        border-radius: 50%;
                        background: rgb(255 255 255 / 0.12);
                        color: var(--f-dim);
                        font-size: 11px;
                        align-items: center;
                        justify-content: center;
                        flex-shrink: 0;
                    }
                    .search-clear.visible { display: inline-flex; }

                    /* Native macOS Liquid Glass Now-Playing Pill (Apple HIG Regular Material) */
                    .player {
                        position: fixed;
                        bottom: 14px;
                        left: calc(220px + (100vw - 220px) / 2);
                        transform: translateX(-50%);
                        width: min(688px, calc(100vw - 252px));
                        height: 52px;
                        padding: 0 14px;
                        border-radius: 9999px;
                        background: rgb(30 30 36 / 0.52);
                        backdrop-filter: blur(36px) saturate(2.0) contrast(1.04);
                        -webkit-backdrop-filter: blur(36px) saturate(2.0) contrast(1.04);
                        border: 0.5px solid rgb(255 255 255 / 0.16);
                        box-shadow: 0 16px 40px rgb(0 0 0 / 0.45);
                        display: grid;
                        grid-template-columns: auto minmax(0, 1fr) auto;
                        align-items: center;
                        gap: 12px;
                        pointer-events: auto;
                        z-index: 3;
                    }
                    .p-right { position: relative; }

                    /* Liquid Glass Volume Rocker Popover above Now Playing Bar */
                    .vol-pop {
                        display: none;
                        position: absolute;
                        bottom: calc(100% + 14px);
                        right: 0;
                        width: 224px;
                        padding: 12px 14px;
                        border-radius: 16px;
                        background: rgb(30 30 36 / 0.60);
                        backdrop-filter: blur(36px) saturate(2.0);
                        -webkit-backdrop-filter: blur(36px) saturate(2.0);
                        border: 0.5px solid rgb(255 255 255 / 0.18);
                        box-shadow: 0 18px 46px rgb(0 0 0 / 0.52);
                        color: var(--f-ink);
                        flex-direction: column;
                        gap: 10px;
                        pointer-events: auto;
                        z-index: 6;
                    }
                    @media (prefers-reduced-transparency: reduce) {
                        .player, .vol-pop, .settings-pop {
                            background: #202127;
                            backdrop-filter: none;
                            -webkit-backdrop-filter: none;
                        }
                    }
                    .vol-pop.open { display: flex; }
                    .vol-head {
                        display: flex;
                        align-items: center;
                        justify-content: space-between;
                        font-size: 12px;
                        font-weight: 600;
                    }
                    .vol-pct {
                        color: var(--f-green);
                        font-variant-numeric: tabular-nums;
                    }
                    :host([data-native-np="1"]) .sidebar,
                    :host([data-native-np="1"]) .player,
                    :host([data-native-np="1"]) .np-sheet {
                        display: none !important;
                    }
                    .vol-slider {
                        -webkit-appearance: none;
                        appearance: none;
                        width: 100%;
                        height: 6px;
                        border-radius: 999px;
                        background: linear-gradient(90deg, var(--f-green) var(--vol-pct, 100%), rgb(255 255 255 / 0.18) var(--vol-pct, 100%));
                        outline: none;
                        cursor: pointer;
                    }
                    .vol-slider::-webkit-slider-thumb {
                        -webkit-appearance: none;
                        width: 24px;
                        height: 15px;
                        border-radius: 999px;
                        background: #ffffff;
                        border: 1px solid rgb(255 255 255 / 0.9);
                        box-shadow: 0 2px 6px rgb(0 0 0 / 0.42);
                        cursor: pointer;
                        transition: background-color 110ms ease, transform 110ms ease, box-shadow 110ms ease;
                    }
                    .vol-slider:active::-webkit-slider-thumb {
                        background: rgb(255 255 255 / 0.14);
                        border: 1px solid rgb(255 255 255 / 0.72);
                        box-shadow: inset 0 1px 2px rgb(255 255 255 / 0.55), 0 4px 12px rgb(0 0 0 / 0.36);
                        transform: scale(1.12);
                    }
                    .vol-mute-btn {
                        padding: 6px 10px;
                        border-radius: 10px;
                        background: rgb(255 255 255 / 0.10);
                        border: 0.5px solid rgb(255 255 255 / 0.14);
                        font-size: 11.5px;
                        font-weight: 600;
                        color: var(--f-ink);
                        text-align: center;
                    }
                    .vol-mute-btn:hover { background: rgb(255 255 255 / 0.18); }
                    .vol-mute-btn.muted {
                        background: rgb(239 68 68 / 0.24);
                        border-color: rgb(239 68 68 / 0.45);
                        color: #fca5a5;
                    }
                    .p-controls, .p-right { display: inline-flex; align-items: center; gap: 3px; }
                    .p-btn {
                        width: 28px;
                        height: 28px;
                        border-radius: 50%;
                        display: grid;
                        place-items: center;
                        color: rgb(255 255 255 / 0.80);
                        transition: background-color 120ms ease, color 120ms ease, transform 100ms ease;
                    }
                    .p-btn:hover { background: rgb(255 255 255 / 0.11); color: #ffffff; }
                    .p-btn:active { transform: scale(0.93); }
                    .p-btn.on { color: var(--f-green); }
                    .p-btn svg {
                        width: 15px;
                        height: 15px;
                        stroke: currentColor;
                        fill: none;
                        stroke-width: 1.9;
                        stroke-linecap: round;
                        stroke-linejoin: round;
                    }
                    .p-btn.fill-ico svg,
                    .p-btn.play svg { fill: currentColor; stroke: none; }
                    .p-btn.play svg { width: 17px; height: 17px; }

                    .lcd {
                        position: relative;
                        min-width: 0;
                        height: 44px;
                        padding: 0 6px 4px;
                        border-radius: 10px;
                        background: transparent;
                        border: 0;
                        display: flex;
                        align-items: center;
                        gap: 10px;
                        overflow: hidden;
                        cursor: pointer;
                        text-align: left;
                    }
                    .lcd:hover {
                        background: rgb(255 255 255 / 0.05);
                    }
                    /* Now Playing Queue & Lyrics Drawer Popover above Capsule */
                    .np-sheet {
                        display: none;
                        position: fixed;
                        bottom: 78px;
                        left: calc(220px + (100vw - 220px) / 2);
                        transform: translateX(-50%);
                        width: min(440px, calc(100vw - 260px));
                        padding: 14px;
                        border-radius: 18px;
                        background: oklch(0.18 0.008 260 / 0.94);
                        backdrop-filter: blur(26px) saturate(1.5);
                        -webkit-backdrop-filter: blur(26px) saturate(1.5);
                        border: 1px solid rgb(255 255 255 / 0.16);
                        box-shadow: 0 22px 54px rgb(0 0 0 / 0.72);
                        pointer-events: auto;
                        z-index: 4;
                        color: var(--f-ink);
                        gap: 12px;
                        flex-direction: column;
                    }
                    .np-sheet.open { display: flex; }
                    .np-head {
                        display: flex;
                        align-items: center;
                        gap: 12px;
                    }
                    .np-cover {
                        width: 50px;
                        height: 50px;
                        border-radius: 9px;
                        background: rgb(255 255 255 / 0.08);
                        overflow: hidden;
                        flex-shrink: 0;
                        display: grid;
                        place-items: center;
                    }
                    .np-cover img { width: 100%; height: 100%; object-fit: cover; display: block; }
                    .np-meta { min-width: 0; flex: 1; }
                    .np-meta strong { display: block; font-size: 13.5px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
                    .np-meta small { display: block; font-size: 11.5px; color: var(--f-mute); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
                    .np-close {
                        width: 26px; height: 26px; border-radius: 50%;
                        background: rgb(255 255 255 / 0.08);
                        color: var(--f-dim); font-size: 12px;
                        display: grid; place-items: center;
                    }
                    .np-actions {
                        display: grid;
                        grid-template-columns: repeat(3, minmax(0, 1fr));
                        gap: 7px;
                    }
                    .np-action-btn {
                        padding: 8px 10px;
                        border-radius: 10px;
                        background: rgb(255 255 255 / 0.06);
                        border: 1px solid rgb(255 255 255 / 0.10);
                        font-size: 11.5px;
                        font-weight: 600;
                        color: var(--f-dim);
                        text-align: center;
                    }
                    .np-action-btn:hover { background: rgb(255 255 255 / 0.12); color: var(--f-ink); }
                    .np-action-btn.primary {
                        background: rgb(30 215 96 / 0.16);
                        border-color: rgb(30 215 96 / 0.36);
                        color: var(--f-green);
                    }
                    :host-context(html[data-rms-privacy-blur="1"]) .user-pill,
                    :host-context(html[data-rms-privacy-blur="1"]) #f-playlists,
                    :host-context(html[data-rms-privacy-blur="1"]) .lcd-meta {
                        filter: blur(7px);
                    }
                    .lcd-art {
                        width: 36px;
                        height: 36px;
                        border-radius: 8px;
                        background: rgb(255 255 255 / 0.08);
                        display: grid;
                        place-items: center;
                        overflow: hidden;
                        flex-shrink: 0;
                        color: var(--f-mute);
                    }
                    .lcd-art img { width: 100%; height: 100%; object-fit: cover; display: block; }
                    .lcd-meta { min-width: 0; flex: 1; }
                    .lcd-title {
                        font-size: 12px;
                        font-weight: 600;
                        color: var(--f-ink);
                        white-space: nowrap;
                        overflow: hidden;
                        text-overflow: ellipsis;
                    }
                    .lcd-artist {
                        font-size: 10.5px;
                        color: var(--f-mute);
                        white-space: nowrap;
                        overflow: hidden;
                        text-overflow: ellipsis;
                    }
                    .lcd-time {
                        font-size: 10.5px;
                        font-weight: 500;
                        font-variant-numeric: tabular-nums;
                        color: var(--f-mute);
                        flex-shrink: 0;
                        white-space: nowrap;
                    }
                    .lcd-scrub {
                        position: absolute;
                        left: 0;
                        right: 0;
                        bottom: 0;
                        height: 10px;
                        display: flex;
                        align-items: flex-end;
                        cursor: pointer;
                    }
                    .lcd-track {
                        width: 100%;
                        height: 3px;
                        background: rgb(255 255 255 / 0.12);
                        overflow: hidden;
                    }
                    .lcd-scrub:hover .lcd-track {
                        background: rgb(255 255 255 / 0.20);
                    }
                    .lcd-fill {
                        width: 0%;
                        height: 100%;
                        background: var(--f-green);
                        transition: width 180ms linear;
                    }

                    @media (max-width: 640px) {
                        .mob-menu-btn { display: inline-flex; }
                        .sidebar {
                            transform: translateX(-100%);
                            transition: transform 180ms ease;
                            box-shadow: 12px 0 36px rgb(0 0 0 / 0.65);
                        }
                        .sidebar.open { transform: translateX(0); }
                        .search-wrap {
                            left: 16px;
                            right: 16px;
                            top: 46px;
                            width: calc(100vw - 32px);
                        }
                        .player {
                            left: 50%;
                            bottom: 10px;
                            width: calc(100vw - 20px);
                            gap: 6px;
                        }
                        .p-btn.hide-mini { display: none; }
                    }
                </style>

                <button class="mob-menu-btn" id="f-mob-menu" title="Menu" aria-label="Open Library Menu">
                    <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="4" y1="7" x2="20" y2="7"/><line x1="4" y1="12" x2="20" y2="12"/><line x1="4" y1="17" x2="20" y2="17"/></svg>
                </button>

                <aside class="sidebar" id="f-sidebar">
                    <div class="side-drag" id="f-side-drag">
                        <svg class="side-logo" viewBox="0 0 24 24">
                            <defs>
                                <radialGradient id="rms-side-rust" cx="34%" cy="28%" r="76%">
                                    <stop offset="0%" stop-color="#2c2624"/>
                                    <stop offset="56%" stop-color="#1b1817"/>
                                    <stop offset="86%" stop-color="#6e3e22"/>
                                    <stop offset="100%" stop-color="#3a2013"/>
                                </radialGradient>
                                <linearGradient id="rms-side-rim" x1="15%" y1="12%" x2="85%" y2="88%">
                                    <stop offset="0%" stop-color="#d18752" stop-opacity="0.82"/>
                                    <stop offset="55%" stop-color="#a96136" stop-opacity="0.38"/>
                                    <stop offset="100%" stop-color="#6e3e22" stop-opacity="0.88"/>
                                </linearGradient>
                            </defs>
                            <circle cx="12" cy="12" r="10.8" fill="url(#rms-side-rust)" stroke="url(#rms-side-rim)" stroke-width="0.9"/>
                            <path d="M2.6 9.3c1.8-2.7 4.4-4 6.9-3-2 1.3-3.5 3.6-4.5 6.5-.9-.8-1.9-2-2.4-3.5z" fill="#a96136" opacity="0.48"/>
                            <path d="M16.1 18.6c2.1-1.3 3.7-3.5 4.2-5.8-1.7 1.8-3.6 2.7-6.3 3.3.7 1 1.3 1.8 2.1 2.5z" fill="#d18752" opacity="0.42"/>
                            <path d="M6.8 9.2c3.5-1.1 7.6-.8 10.6.9M7.6 12.6c2.9-.8 6.2-.6 8.7.8M8.4 15.8c2.3-.6 4.9-.4 6.9.6"
                                  stroke="#ece0d6" stroke-width="1.85" stroke-linecap="round" fill="none"/>
                        </svg>
                        <span class="side-brand">RustMySpotify</span>
                    </div>
                    <div class="side-scroll">
                        <div class="nav-sec">
                            <button class="nav-item" data-nav="search">
                                <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><line x1="20" y1="20" x2="16.2" y2="16.2"/></svg>
                                <span>Search</span>
                            </button>
                            <button class="nav-item active" data-nav="home">
                                <svg viewBox="0 0 24 24"><path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z"/></svg>
                                <span>Home</span>
                            </button>
                            <button class="nav-item" data-nav="new">
                                <svg viewBox="0 0 24 24"><rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/></svg>
                                <span>New</span>
                            </button>
                        </div>

                        <div class="nav-sec">
                            <div class="sec-cap">Library</div>
                            <button class="nav-item" data-nav="recent">
                                <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><polyline points="12 7 12 12 15.5 14"/></svg>
                                <span>Recently Played</span>
                            </button>
                            <button class="nav-item" data-nav="artists">
                                <svg viewBox="0 0 24 24"><path d="M12 14a4 4 0 0 0 4-4V6a4 4 0 0 0-8 0v4a4 4 0 0 0 4 4z"/><path d="M19 10v1a7 7 0 0 1-14 0v-1"/><line x1="12" y1="18" x2="12" y2="22"/></svg>
                                <span>Artists</span>
                            </button>
                            <button class="nav-item" data-nav="albums">
                                <svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><circle cx="12" cy="12" r="3"/></svg>
                                <span>Albums</span>
                            </button>
                            <button class="nav-item" data-nav="liked">
                                <svg viewBox="0 0 24 24"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>
                                <span>Liked Songs</span>
                            </button>
                            <button class="nav-item" data-nav="madeforyou">
                                <svg viewBox="0 0 24 24"><rect x="4" y="4" width="16" height="16" rx="3"/><circle cx="12" cy="10" r="2.5"/><path d="M8 17c.8-2 2.2-3 4-3s3.2 1 4 3"/></svg>
                                <span>Made for You</span>
                            </button>
                        </div>

                        <div class="nav-sec">
                            <div class="sec-cap">Playlists</div>
                            <button class="nav-item" data-nav="playlists">
                                <svg viewBox="0 0 24 24"><line x1="8" y1="6" x2="21" y2="6"/><line x1="8" y1="12" x2="21" y2="12"/><line x1="8" y1="18" x2="21" y2="18"/><circle cx="4" cy="6" r="1"/><circle cx="4" cy="12" r="1"/><circle cx="4" cy="18" r="1"/></svg>
                                <span>All Playlists</span>
                            </button>
                            <div id="f-playlists"></div>
                        </div>
                    </div>

                    <div class="side-bottom" id="f-side-bottom">
                        <div class="settings-pop" id="f-settings-pop" role="dialog" aria-label="RustMySpotify Settings">
                            <button class="set-btn accent" id="f-set-upd" style="display:none;">
                                <span id="f-set-upd-lbl">Restart &amp; Update</span>
                                <span>↻</span>
                            </button>
                            <button class="set-btn" id="f-set-dl">
                                <span>Download Current Media</span>
                                <span id="f-set-dl-badge" style="color:var(--f-mute);">spotdl</span>
                            </button>
                            <div class="set-setup" id="f-set-spotdl-card">
                                <div><strong>spotdl wasn't found in PATH.</strong> Install via <code>pip install spotdl</code> or decline to disable.</div>
                                <button class="set-btn" id="f-set-spotdl-proceed"><span>Try Download Anyway</span><span>↗</span></button>
                                <button class="set-btn warn" id="f-set-spotdl-decline"><span>Disable Downloads</span><span>✕</span></button>
                            </div>
                            <button class="set-btn" id="f-set-shield">
                                <span>Ad Shield</span>
                                <span class="set-val" id="f-set-shield-lbl">On</span>
                            </button>
                            <div class="set-row">
                                <span style="color:var(--f-dim);">Spotify Tier</span>
                                <span class="set-val" id="f-set-tier-lbl">Detecting</span>
                            </div>
                            <div class="set-sep"></div>
                            <div class="set-row">
                                <span class="set-lbl">App Volume</span>
                                <span class="set-val" id="f-set-vol-pct">100%</span>
                            </div>
                            <input class="vol-slider" id="f-set-vol-range" type="range" min="0" max="100" value="100" />
                            <button class="vol-mute-btn" id="f-set-vol-mute">Mute App</button>
                            <div class="set-sep"></div>
                            <button class="set-btn" id="f-set-layout">
                                <span>UI Layout</span>
                                <span id="f-set-layout-lbl">Fusion</span>
                            </button>
                            <button class="set-btn" id="f-set-settings-mode">
                                <span>Settings Style</span>
                                <span id="f-set-settings-mode-lbl">Legacy Web</span>
                            </button>
                            <button class="set-btn" id="f-set-spotdl-tog">
                                <span>spotdl Downloads</span>
                                <span id="f-set-spotdl-lbl">Enabled</span>
                            </button>
                            <div class="set-btn-group">
                                <button class="set-btn" id="f-bug-btn" title="Report a Bug with Optional Screenshot"><span>Report Bug</span></button>
                                <button class="set-btn" id="f-fb-btn" title="Send Feature Request or Feedback"><span>Feedback</span></button>
                            </div>
                            <div class="set-sub">RustMySpotify • v0.2.7</div>
                        </div>

                        <button class="side-settings-btn" id="f-settings-btn" title="Settings &amp; Controls">
                            <span class="side-settings-left">
                                <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.77 1 1.41 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
                                <span>Settings</span>
                            </span>
                            <span class="side-settings-badge" id="f-settings-badge"></span>
                        </button>

                        <div class="side-foot">
                            <button class="user-pill" id="f-user-btn" title="Account Profile">
                                <span class="user-ava" id="f-user-ava">S</span>
                                <span class="user-name" id="f-user-name">Spotify</span>
                            </button>
                            <button class="classic-btn" id="f-classic-btn" title="Switch back to Classic Spotify layout">Classic</button>
                        </div>
                    </div>
                </aside>

                <div class="search-wrap" id="f-search-wrap">
                    <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><line x1="20" y1="20" x2="16.2" y2="16.2"/></svg>
                    <input id="f-search-input" type="search" placeholder="Search songs, artists, albums, playlists..." autocomplete="off" spellcheck="false" />
                    <button class="search-clear" id="f-search-clear" title="Clear search" aria-label="Clear search">✕</button>
                </div>

                <!-- Playing Song Queue & Lyrics Quick Drawer -->
                <div class="np-sheet" id="f-np-sheet" role="dialog" aria-label="Now Playing Options">
                    <div class="np-head">
                        <div class="np-cover" id="f-sheet-art">
                            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>
                        </div>
                        <div class="np-meta">
                            <strong id="f-sheet-title">Not Playing</strong>
                            <small id="f-sheet-artist">Spotify</small>
                        </div>
                        <button class="np-close" id="f-sheet-close" aria-label="Close">✕</button>
                    </div>
                    <div class="np-actions" style="grid-template-columns: repeat(2, minmax(0, 1fr));">
                        <button class="np-action-btn primary" id="f-sheet-queue">Queue / Up Next</button>
                        <button class="np-action-btn" id="f-sheet-lyrics">Synced Lyrics</button>
                    </div>
                </div>

                <div class="player" id="f-player">
                    <div class="p-controls">
                        <button class="p-btn hide-mini" id="f-shuf" title="Shuffle">
                            <svg viewBox="0 0 24 24"><polyline points="16 3 21 3 21 8"/><line x1="4" y1="20" x2="21" y2="3"/><polyline points="21 16 21 21 16 21"/><line x1="15" y1="15" x2="21" y2="21"/><line x1="4" y1="4" x2="9" y2="9"/></svg>
                        </button>
                        <button class="p-btn fill-ico" id="f-prev" title="Previous">
                            <svg viewBox="0 0 24 24"><polygon points="11 19 2 12 11 5 11 19"/><polygon points="22 19 13 12 22 5 22 19"/></svg>
                        </button>
                        <button class="p-btn play" id="f-play" title="Play / Pause">
                            <svg id="f-play-ico" viewBox="0 0 24 24"><polygon points="6 4 20 12 6 20 6 4"/></svg>
                        </button>
                        <button class="p-btn fill-ico" id="f-next" title="Next">
                            <svg viewBox="0 0 24 24"><polygon points="13 19 22 12 13 5 13 19"/><polygon points="2 19 11 12 2 5 2 19"/></svg>
                        </button>
                        <button class="p-btn hide-mini" id="f-rep" title="Repeat">
                            <svg viewBox="0 0 24 24"><polyline points="17 1 21 5 17 9"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><polyline points="7 23 3 19 7 15"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/></svg>
                        </button>
                    </div>

                    <div class="lcd" id="f-lcd" role="button" tabindex="0" title="Click for Queue & Lyrics options">
                        <div class="lcd-art" id="f-lcd-art">
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>
                        </div>
                        <div class="lcd-meta">
                            <div class="lcd-title" id="f-lcd-title">Not Playing</div>
                            <div class="lcd-artist" id="f-lcd-artist">Spotify</div>
                        </div>
                        <span class="lcd-time" id="f-lcd-time"></span>
                        <div class="lcd-scrub" id="f-scrub" title="Seek">
                            <div class="lcd-track">
                                <div class="lcd-fill" id="f-fill"></div>
                            </div>
                        </div>
                    </div>

                    <div class="p-right">
                        <button class="p-btn hide-mini" id="f-que-btn" title="Toggle Queue">
                            <svg viewBox="0 0 24 24"><line x1="8" y1="6" x2="21" y2="6"/><line x1="8" y1="12" x2="21" y2="12"/><line x1="8" y1="18" x2="21" y2="18"/><line x1="3" y1="6" x2="3.01" y2="6"/><line x1="3" y1="12" x2="3.01" y2="12"/><line x1="3" y1="18" x2="3.01" y2="18"/></svg>
                        </button>
                        <button class="p-btn" id="f-vol" title="Volume">
                            <svg id="f-vol-ico" viewBox="0 0 24 24"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/></svg>
                        </button>
                        <div class="vol-pop" id="f-vol-pop">
                            <div class="vol-head">
                                <span>Volume</span>
                                <span class="vol-pct" id="f-vol-pct">100%</span>
                            </div>
                            <input class="vol-slider" id="f-vol-range" type="range" min="0" max="100" value="100" />
                            <button class="vol-mute-btn" id="f-vol-mute-btn">Mute</button>
                        </div>
                    </div>
                </div>
            `;

            const sidebar = fShadow.getElementById('f-sidebar');
            const mobMenu = fShadow.getElementById('f-mob-menu');
            const sideDrag = fShadow.getElementById('f-side-drag');
            const plWrap = fShadow.getElementById('f-playlists');
            const settingsBtn = fShadow.getElementById('f-settings-btn');
            const settingsBadge = fShadow.getElementById('f-settings-badge');
            const settingsPop = fShadow.getElementById('f-settings-pop');
            const setUpdBtn = fShadow.getElementById('f-set-upd');
            const setUpdLbl = fShadow.getElementById('f-set-upd-lbl');
            const setDlBtn = fShadow.getElementById('f-set-dl');
            const setDlBadge = fShadow.getElementById('f-set-dl-badge');
            const setSpotdlCard = fShadow.getElementById('f-set-spotdl-card');
            const setSpotdlProceed = fShadow.getElementById('f-set-spotdl-proceed');
            const setSpotdlDecline = fShadow.getElementById('f-set-spotdl-decline');
            const setShieldBtn = fShadow.getElementById('f-set-shield');
            const setShieldLbl = fShadow.getElementById('f-set-shield-lbl');
            const setTierLbl = fShadow.getElementById('f-set-tier-lbl');
            const setVolPct = fShadow.getElementById('f-set-vol-pct');
            const setVolRange = fShadow.getElementById('f-set-vol-range');
            const setVolMute = fShadow.getElementById('f-set-vol-mute');
            const setLayoutBtn = fShadow.getElementById('f-set-layout');
            const setLayoutLbl = fShadow.getElementById('f-set-layout-lbl');
            const setSettingsModeBtn = fShadow.getElementById('f-set-settings-mode');
            const setSettingsModeLbl = fShadow.getElementById('f-set-settings-mode-lbl');
            const setSpotdlTog = fShadow.getElementById('f-set-spotdl-tog');
            const setSpotdlLbl = fShadow.getElementById('f-set-spotdl-lbl');
            const bugBtn = fShadow.getElementById('f-bug-btn');
            const fbBtn = fShadow.getElementById('f-fb-btn');
            const userBtn = fShadow.getElementById('f-user-btn');
            const userAva = fShadow.getElementById('f-user-ava');
            const userName = fShadow.getElementById('f-user-name');
            const classicBtn = fShadow.getElementById('f-classic-btn');
            const searchWrap = fShadow.getElementById('f-search-wrap');
            const searchInput = fShadow.getElementById('f-search-input');
            const searchClear = fShadow.getElementById('f-search-clear');
            const npSheet = fShadow.getElementById('f-np-sheet');
            const sheetArt = fShadow.getElementById('f-sheet-art');
            const sheetTitle = fShadow.getElementById('f-sheet-title');
            const sheetArtist = fShadow.getElementById('f-sheet-artist');
            const sheetClose = fShadow.getElementById('f-sheet-close');
            const sheetQueue = fShadow.getElementById('f-sheet-queue');
            const sheetLyrics = fShadow.getElementById('f-sheet-lyrics');
            const shufBtn = fShadow.getElementById('f-shuf');
            const prevBtn = fShadow.getElementById('f-prev');
            const playBtn = fShadow.getElementById('f-play');
            const playIco = fShadow.getElementById('f-play-ico');
            const nextBtn = fShadow.getElementById('f-next');
            const repBtn = fShadow.getElementById('f-rep');
            const lcdBtn = fShadow.getElementById('f-lcd');
            const lcdArt = fShadow.getElementById('f-lcd-art');
            const lcdTitle = fShadow.getElementById('f-lcd-title');
            const lcdArtist = fShadow.getElementById('f-lcd-artist');
            const lcdTime = fShadow.getElementById('f-lcd-time');
            const scrubBar = fShadow.getElementById('f-scrub');
            const scrubFill = fShadow.getElementById('f-fill');
            const queBtn = fShadow.getElementById('f-que-btn');
            const volMute = fShadow.getElementById('f-vol');
            const volIco = fShadow.getElementById('f-vol-ico');
            const fVolPop = fShadow.getElementById('f-vol-pop');
            const fVolPct = fShadow.getElementById('f-vol-pct');
            const fVolRange = fShadow.getElementById('f-vol-range');
            const fVolMuteBtn = fShadow.getElementById('f-vol-mute-btn');

            const triggerControl = (selectors) => {
                for (const sel of selectors) {
                    const el = document.querySelector(sel);
                    if (el) {
                        el.click();
                        [50, 200, 500].forEach((ms) => setTimeout(() => window.__rmsSyncFusionShell?.(), ms));
                        return true;
                    }
                }
                return false;
            };

            const spaNavigate = (path, selector) => {
                const targetEl = selector ? document.querySelector(selector) : null;
                if (targetEl) {
                    targetEl.click();
                } else if (location.pathname !== path) {
                    window.history.pushState({}, '', path);
                    window.dispatchEvent(new PopStateEvent('popstate'));
                }
                sidebar.classList.remove('open');
                setTimeout(() => window.__rmsSyncFusionShell?.(), 80);
            };

            mobMenu.addEventListener('click', (e) => {
                e.stopPropagation();
                sidebar.classList.toggle('open');
            });
            sideDrag.addEventListener('mousedown', (e) => {
                if (e.button === 0 && e.detail === 1) window.ipc?.postMessage('win:drag');
            });
            classicBtn.addEventListener('click', () => window.ipc?.postMessage('layout:toggle'));

            const findLibraryItemClick = (regex) => {
                const els = Array.from(document.querySelectorAll('#Desktop_LeftSidebar_Id [role="listitem"], #Desktop_LeftSidebar_Id [role="row"], #Desktop_LeftSidebar_Id li, #Desktop_LeftSidebar_Id a, #Desktop_LeftSidebar_Id button'));
                for (const el of els) {
                    const txt = (el.textContent || '').trim();
                    if (regex.test(txt)) {
                        const target = el.querySelector('[role="button"], a, button') || el;
                        target.click();
                        return true;
                    }
                }
                return false;
            };

            const runSpotifySearch = (rawQuery) => {
                const q = (rawQuery || '').trim();
                searchClear.classList.toggle('visible', q.length > 0);
                const liveInput = document.querySelector(
                    '#global-nav-bar [data-testid="search-input"], [data-testid="search-input"], input[type="search"]'
                );
                if (liveInput) {
                    const prev = liveInput.value;
                    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')?.set;
                    if (setter) setter.call(liveInput, rawQuery);
                    else liveInput.value = rawQuery;
                    liveInput._valueTracker?.setValue(prev);
                    liveInput.dispatchEvent(new Event('input', { bubbles: true }));
                    liveInput.dispatchEvent(new Event('change', { bubbles: true }));
                }
                const targetPath = q ? `/search/${encodeURIComponent(q)}` : '/search';
                if (location.pathname !== targetPath) {
                    window.history.pushState({}, '', targetPath);
                    window.dispatchEvent(new PopStateEvent('popstate'));
                }
            };

            let searchDebounce = null;
            searchInput.addEventListener('input', () => {
                const val = searchInput.value;
                searchClear.classList.toggle('visible', val.trim().length > 0);
                if (searchDebounce) clearTimeout(searchDebounce);
                searchDebounce = setTimeout(() => runSpotifySearch(val), 200);
            });
            searchInput.addEventListener('keydown', (e) => {
                if (e.key === 'Enter') {
                    e.preventDefault();
                    if (searchDebounce) clearTimeout(searchDebounce);
                    runSpotifySearch(searchInput.value);
                } else if (e.key === 'Escape') {
                    searchInput.value = '';
                    runSpotifySearch('');
                }
            });
            searchClear.addEventListener('click', () => {
                searchInput.value = '';
                runSpotifySearch('');
                searchInput.focus();
            });

            const activateNativeSearch = () => {
                state.searchMode = true;
                sidebar.classList.remove('open');
                applyUiMode();
                if (!location.pathname.startsWith('/search')) {
                    window.history.pushState({}, '', '/search');
                    window.dispatchEvent(new PopStateEvent('popstate'));
                }
                setTimeout(() => {
                    searchInput.focus();
                    searchInput.select();
                }, 40);
            };
            window.__rmsOpenSearch = activateNativeSearch;

            const handleSidebarNav = (nav) => {
                if (nav === 'search') {
                    activateNativeSearch();
                    return;
                }
                state.searchMode = false;
                applyUiMode();
                if (nav === 'home') spaNavigate('/', '[data-testid="home-button"], a[href="/"]');
                else if (nav === 'new') spaNavigate('/genre/0JQ5DAqbMKFz6FAsUtgAab');
                else if (nav === 'recent') {
                    const jumpLink = Array.from(document.querySelectorAll('a[data-testid="see-all-link"], a[href*="/section/"]')).find((a) => /jump back|recently/i.test(a.closest('section')?.textContent || ''));
                    if (jumpLink) { jumpLink.click(); sidebar.classList.remove('open'); }
                    else spaNavigate('/genre/recently-played');
                }
                else if (nav === 'artists') {
                    if (!findLibraryItemClick(/^Artists$/i)) spaNavigate('/collection/artists');
                }
                else if (nav === 'albums') {
                    if (!findLibraryItemClick(/^Albums$/i)) spaNavigate('/collection/albums');
                }
                else if (nav === 'liked') {
                    if (!findLibraryItemClick(/^Liked Songs/i)) spaNavigate('/collection/tracks', 'a[href="/collection/tracks"]');
                }
                else if (nav === 'madeforyou') {
                    const mfy = Array.from(document.querySelectorAll('a[data-testid="see-all-link"], a[href*="/section/"]')).find((a) => /made for you/i.test(a.closest('section')?.textContent || ''));
                    if (mfy) { mfy.click(); sidebar.classList.remove('open'); }
                    else spaNavigate('/genre/0JQ5DAt0tbjZptfcdMSKl3');
                }
                else if (nav === 'playlists') spaNavigate('/collection/playlists');
            };
            window.__rmsSidebarNav = handleSidebarNav;

            fShadow.querySelectorAll('[data-nav]').forEach((btn) => {
                btn.addEventListener('click', () => handleSidebarNav(btn.dataset.nav));
            });

            const syncSpotifyDomVolume = (volPct, muted) => {
                const eff = muted ? 0 : Math.max(0, Math.min(1, volPct / 100));
                trackedMedia.forEach((el) => {
                    el.volume = eff;
                    if (!inAdBreak) el.muted = muted;
                });
                const spVolInput = document.querySelector('[data-testid="volume-bar"] input[type="range"]');
                if (spVolInput) {
                    const max = parseFloat(spVolInput.max) || 1;
                    const target = String(max <= 1 ? eff : Math.round(eff * max));
                    const prev = spVolInput.value;
                    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')?.set;
                    if (setter) setter.call(spVolInput, target);
                    else spVolInput.value = target;
                    spVolInput._valueTracker?.setValue(prev);
                    spVolInput.dispatchEvent(new Event('input', { bubbles: true }));
                    spVolInput.dispatchEvent(new Event('change', { bubbles: true }));
                }
            };

            window.__rmsSetDomVolume = syncSpotifyDomVolume;
            window.__rmsTriggerDownload = () => {
                const target = findDownloadableUrl();
                if (!target) {
                    window.ipc?.postMessage('toast:Open a song, playlist, or album first');
                    return;
                }
                window.ipc?.postMessage(`spotdl:${target}`);
            };
            window.__rmsToggleShuffle = () => triggerControl(['[data-testid="control-button-shuffle"]', '[data-testid="now-playing-bar"] button[aria-label*="Shuffle" i]']);
            window.__rmsToggleRepeat = () => triggerControl(['[data-testid="control-button-repeat"]', '[data-testid="now-playing-bar"] button[aria-label*="Repeat" i]']);

            shufBtn.addEventListener('click', () => window.__rmsToggleShuffle());
            prevBtn.addEventListener('click', () => triggerControl(['[data-testid="control-button-skip-back"]', '[data-testid="now-playing-bar"] button[aria-label*="Previous" i]']));
            playBtn.addEventListener('click', () => triggerControl(['[data-testid="control-button-playpause"]', '[data-testid="now-playing-bar"] button[aria-label*="Play" i]', '[data-testid="now-playing-bar"] button[aria-label*="Pause" i]']));
            nextBtn.addEventListener('click', () => triggerControl(['[data-testid="control-button-skip-forward"]', '[data-testid="now-playing-bar"] button[aria-label*="Next" i]']));
            repBtn.addEventListener('click', () => window.__rmsToggleRepeat());
            volMute.addEventListener('click', (e) => {
                e.stopPropagation();
                if (e.shiftKey) {
                    window.ipc?.postMessage('mute:toggle');
                } else {
                    fVolPop.classList.toggle('open');
                }
            });
            fVolPop.addEventListener('click', (e) => e.stopPropagation());
            settingsPop.addEventListener('click', (e) => e.stopPropagation());
            settingsBtn.addEventListener('click', (e) => {
                e.stopPropagation();
                fVolPop.classList.remove('open');
                if (state.platformOs === 'macos' && state.nativeSettings) {
                    settingsPop.classList.remove('open');
                    settingsBtn.classList.remove('open');
                    window.ipc?.postMessage('ui:toggle_settings');
                    return;
                }
                const open = settingsPop.classList.toggle('open');
                settingsBtn.classList.toggle('open', open);
            });
            window.__rmsOpenWebSettings = () => {
                if (document.documentElement?.dataset.rmsUi === 'fusion') {
                    fVolPop.classList.remove('open');
                    settingsPop.classList.add('open');
                    settingsBtn.classList.add('open');
                } else {
                    const popEl = document.getElementById('rms-titlebar-host')?.shadowRoot?.getElementById('vol-pop');
                    popEl?.classList.add('open');
                }
            };
            document.addEventListener('pointerdown', () => {
                if (state.platformOs === 'macos') {
                    window.ipc?.postMessage('ui:dismiss_popovers');
                }
            }, { passive: true });
            document.addEventListener('click', () => {
                fVolPop.classList.remove('open');
                settingsPop.classList.remove('open');
                settingsBtn.classList.remove('open');
            });

            setUpdBtn.addEventListener('click', () => window.ipc?.postMessage('update:apply'));
            setShieldBtn.addEventListener('click', () => window.ipc?.postMessage('shield:toggle'));
            setLayoutBtn.addEventListener('click', () => {
                settingsPop.classList.remove('open');
                settingsBtn.classList.remove('open');
                window.ipc?.postMessage('layout:toggle');
            });
            setSettingsModeBtn.addEventListener('click', () => {
                settingsPop.classList.remove('open');
                settingsBtn.classList.remove('open');
                window.ipc?.postMessage('settings_mode:toggle');
            });
            setSpotdlTog.addEventListener('click', () => window.ipc?.postMessage('spotdl:toggle'));
            setDlBtn.addEventListener('click', () => {
                if (!state.spotdlEnabled) {
                    window.ipc?.postMessage('spotdl:toggle');
                    return;
                }
                const target = findDownloadableUrl();
                if (!target) {
                    setDlBadge.textContent = 'Open media';
                    setTimeout(() => window.__rmsSyncFusionShell?.(), 1600);
                    return;
                }
                if (!state.spotdlAvailable) {
                    setSpotdlCard.classList.toggle('open');
                    return;
                }
                settingsPop.classList.remove('open');
                settingsBtn.classList.remove('open');
                window.ipc?.postMessage(`spotdl:${target}`);
            });
            setSpotdlProceed.addEventListener('click', () => {
                setSpotdlCard.classList.remove('open');
                const target = findDownloadableUrl();
                if (target) window.ipc?.postMessage(`spotdl:${target}`);
            });
            setSpotdlDecline.addEventListener('click', () => {
                setSpotdlCard.classList.remove('open');
                window.ipc?.postMessage('spotdl:disable');
            });
            let setVolRaf = false;
            setVolRange.addEventListener('input', () => {
                state.volume = Number(setVolRange.value);
                if (state.volume > 0 && state.muted) state.muted = false;
                syncSpotifyDomVolume(state.volume, state.muted);
                window.__rmsSyncFusionShell?.();
                if (!setVolRaf) {
                    setVolRaf = true;
                    requestAnimationFrame(() => {
                        setVolRaf = false;
                        window.ipc?.postMessage(`volume:${state.volume}`);
                    });
                }
            });
            setVolMute.addEventListener('click', () => {
                syncSpotifyDomVolume(state.volume, !state.muted);
                window.ipc?.postMessage('mute:toggle');
            });
            let fVolRaf = false;
            fVolRange.addEventListener('input', () => {
                state.volume = Number(fVolRange.value);
                if (state.volume > 0 && state.muted) state.muted = false;
                syncSpotifyDomVolume(state.volume, state.muted);
                window.__rmsSyncFusionShell?.();
                if (!fVolRaf) {
                    fVolRaf = true;
                    requestAnimationFrame(() => {
                        fVolRaf = false;
                        window.ipc?.postMessage(`volume:${state.volume}`);
                    });
                }
            });
            fVolMuteBtn.addEventListener('click', () => {
                const nextMuted = !state.muted;
                syncSpotifyDomVolume(state.volume, nextMuted);
                window.ipc?.postMessage('mute:toggle');
            });
            userBtn.addEventListener('click', () => document.querySelector('[data-testid="user-widget-link"]')?.click());
            bugBtn.addEventListener('click', () => {
                settingsPop.classList.remove('open');
                settingsBtn.classList.remove('open');
                window.__rmsOpenReportModal?.('bug');
            });
            fbBtn.addEventListener('click', () => {
                settingsPop.classList.remove('open');
                settingsBtn.classList.remove('open');
                window.__rmsOpenReportModal?.('feature');
            });
            lcdBtn.addEventListener('click', (e) => {
                if (e.target.closest('#f-scrub')) return;
                npSheet.classList.toggle('open');
            });
            sheetClose.addEventListener('click', () => npSheet.classList.remove('open'));
            const toggleQueueView = () => {
                const btn = document.querySelector(
                    '[data-testid="control-button-queue"]:not([disabled]):not([aria-disabled="true"]), [data-testid="now-playing-bar"] button[aria-label*="Queue" i]:not([disabled])'
                );
                if (btn) {
                    btn.click();
                    [40, 160, 420].forEach((ms) => setTimeout(() => applyUiMode(), ms));
                }
            };
            const toggleLyricsView = () => {
                const btn = document.querySelector(
                    '[data-testid="lyrics-button"]:not([disabled]):not([aria-disabled="true"]), [data-testid="now-playing-bar"] button[aria-label*="Lyrics" i]:not([disabled])'
                );
                if (btn) {
                    btn.click();
                    [40, 160, 420].forEach((ms) => setTimeout(() => applyUiMode(), ms));
                }
            };
            window.__rmsToggleQueue = toggleQueueView;
            window.__rmsToggleLyrics = toggleLyricsView;

            sheetQueue.addEventListener('click', () => {
                npSheet.classList.remove('open');
                toggleQueueView();
            });
            sheetLyrics.addEventListener('click', () => {
                npSheet.classList.remove('open');
                toggleLyricsView();
            });
            queBtn.addEventListener('click', toggleQueueView);

            const seekToRatio = (rawRatio) => {
                const ratio = Math.max(0, Math.min(1, Number(rawRatio) || 0));
                scrubFill.style.width = `${(ratio * 100).toFixed(2)}%`;

                const rangeEl = document.querySelector('[data-testid="playback-progressbar"] input[type="range"]');
                if (rangeEl) {
                    const min = parseFloat(rangeEl.min) || 0;
                    const max = parseFloat(rangeEl.max) || 100;
                    const step = parseFloat(rangeEl.step) || 1;
                    const rawVal = min + (max - min) * ratio;
                    const snapped = Math.round(rawVal / step) * step;
                    const nextVal = String(Math.max(min, Math.min(max, snapped)));
                    const prevVal = rangeEl.value;
                    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')?.set;
                    if (setter) setter.call(rangeEl, nextVal);
                    else rangeEl.value = nextVal;
                    rangeEl._valueTracker?.setValue(prevVal);
                    rangeEl.dispatchEvent(new Event('input', { bubbles: true }));
                    rangeEl.dispatchEvent(new Event('change', { bubbles: true }));
                    return;
                }

                const liveBar = document.querySelector('[data-testid="playback-progressbar"] [data-testid="progress-bar"]') || document.querySelector('[data-testid="progress-bar"]');
                if (!liveBar) return;
                const lr = liveBar.getBoundingClientRect();
                const cx = lr.left + lr.width * ratio;
                const cy = lr.top + lr.height / 2;
                try {
                    liveBar.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, clientX: cx, clientY: cy, pointerId: 1 }));
                    liveBar.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, clientX: cx, clientY: cy }));
                    liveBar.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, clientX: cx, clientY: cy, pointerId: 1 }));
                    liveBar.dispatchEvent(new MouseEvent('mouseup', { bubbles: true, clientX: cx, clientY: cy }));
                    liveBar.dispatchEvent(new MouseEvent('click', { bubbles: true, clientX: cx, clientY: cy }));
                } catch (_) {
                    ['mousedown', 'mouseup', 'click'].forEach((type) => {
                        liveBar.dispatchEvent(new MouseEvent(type, { bubbles: true, clientX: cx, clientY: cy }));
                    });
                }
            };
            window.__rmsSeekRatio = seekToRatio;

            const seekToClientX = (clientX) => {
                const r = scrubBar.getBoundingClientRect();
                const ratio = Math.max(0, Math.min(1, (clientX - r.left) / Math.max(1, r.width)));
                seekToRatio(ratio);
            };

            let isScrubbing = false;
            scrubBar.addEventListener('pointerdown', (e) => {
                e.stopPropagation();
                e.preventDefault();
                isScrubbing = true;
                try { scrubBar.setPointerCapture(e.pointerId); } catch (_) {}
                seekToClientX(e.clientX);
            });
            scrubBar.addEventListener('pointermove', (e) => {
                if (!isScrubbing) return;
                e.stopPropagation();
                seekToClientX(e.clientX);
            });
            scrubBar.addEventListener('pointerup', (e) => {
                if (!isScrubbing) return;
                e.stopPropagation();
                isScrubbing = false;
                try { scrubBar.releasePointerCapture(e.pointerId); } catch (_) {}
                seekToClientX(e.clientX);
            });
            scrubBar.addEventListener('click', (e) => e.stopPropagation());

            let lastPlSig = '';
            let lastArtSrc = '';
            let lastNativeNpSig = '';
            let lastNativeSidebarSig = '';
            let lastRightW = -1;
            let latestParsedPls = [];
            window.__rmsClickPlaylist = (idx) => {
                const pl = latestParsedPls[idx];
                if (pl) {
                    state.searchMode = false;
                    applyUiMode();
                    pl.node.click();
                    sidebar.classList.remove('open');
                }
            };
            window.__rmsSyncFusionShell = () => {
                const active = document.documentElement?.dataset.rmsUi === 'fusion';
                const useNativeNp = state.platformOs === 'macos';
                if (useNativeNp) {
                    fusionHost.setAttribute('data-native-np', '1');
                } else {
                    fusionHost.removeAttribute('data-native-np');
                }
                fusionHost.style.display = active ? 'block' : 'none';
                if (!active) {
                    document.documentElement?.style.removeProperty('--rms-right-w');
                    lastNativeSidebarSig = '';
                    if (useNativeNp && lastNativeNpSig !== 'vis=0') {
                        lastNativeNpSig = 'vis=0';
                        window.ipc?.postMessage('np:vis=0');
                    }
                    if (useNativeNp && lastRightW !== 0) {
                        lastRightW = 0;
                        window.ipc?.postMessage('ui:right_sidebar=0');
                    }
                    return;
                }

                sidebar.dataset.os = state.platformOs;
                const p = location.pathname;
                const isSearchActive = Boolean(state.searchMode || p.startsWith('/search'));
                searchWrap.classList.toggle('open', isSearchActive);
                const rightPanel = document.querySelector('#main-view + div:not([data-rms-empty-right="1"])');
                const rightW = rightPanel ? Math.round(rightPanel.getBoundingClientRect().width) : 0;
                document.documentElement?.style.setProperty('--rms-right-w', `${rightW}px`);
                if (useNativeNp && rightW !== lastRightW) {
                    lastRightW = rightW;
                    window.ipc?.postMessage(`ui:right_sidebar=${rightW}`);
                }
                searchWrap.style.right = `${rightW + 24}px`;
                fShadow.querySelectorAll('[data-nav]').forEach((b) => {
                    const n = b.dataset.nav;
                    const on =
                        (n === 'search' && isSearchActive) ||
                        (!isSearchActive && (
                            (n === 'home' && p === '/') ||
                            (n === 'liked' && p === '/collection/tracks') ||
                            (n === 'albums' && p === '/collection/albums') ||
                            (n === 'artists' && p === '/collection/artists') ||
                            (n === 'playlists' && p === '/collection/playlists')
                        ));
                    b.classList.toggle('active', on);
                });

                // Sync user avatar & handle
                let sidebarUserName = 'Sign In';
                let sidebarUserAva = '';
                const userEl = document.querySelector('[data-testid="user-widget-link"], [data-testid="user-widget-avatar"]');
                if (userEl) {
                    const avaImg = userEl.querySelector('img') || document.querySelector('[data-testid="user-widget-avatar"] img, [data-testid="user-widget-link"] img');
                    const rawName =
                        userEl.getAttribute('aria-label') ||
                        userEl.getAttribute('title') ||
                        avaImg?.getAttribute('alt') ||
                        (userEl.textContent || '').trim() ||
                        'Account';
                    const name = rawName.replace(/^(Profile|Account)\s*[-–:]\s*/i, '').trim() || 'Account';
                    sidebarUserName = name;
                    userName.textContent = name;
                    const imgSrc = avaImg ? (avaImg.currentSrc || avaImg.getAttribute('src') || '') : '';
                    if (imgSrc) {
                        sidebarUserAva = imgSrc;
                        if (userAva.dataset.src !== imgSrc) {
                            userAva.dataset.src = imgSrc;
                            userAva.innerHTML = `<img src="${imgSrc}" alt="" />`;
                        }
                    } else {
                        userAva.dataset.src = '';
                        userAva.textContent = name.slice(0, 1).toUpperCase();
                    }
                } else {
                    userName.textContent = 'Sign In';
                    userAva.dataset.src = '';
                    userAva.textContent = 'S';
                }

                // Sync live playlist items & actual playlist covers from Spotify sidebar
                const plNodes = Array.from(document.querySelectorAll('#Desktop_LeftSidebar_Id [role="listitem"], #Desktop_LeftSidebar_Id [role="row"], #Desktop_LeftSidebar_Id li, #Desktop_LeftSidebar_Id a[href*="/playlist/"]'));
                const parsedPls = [];
                const seen = new Set();
                for (const node of plNodes) {
                    const labelEl = node.querySelector('[data-testid="rootlist-item"], [role="button"], a[href*="/playlist/"]') || node;
                    const txt = (node.innerText || '').split('\n').map(s => s.trim()).filter(Boolean);
                    if (!txt.length) continue;
                    const title = txt[0];
                    const sub = (txt[1] || '').toLowerCase();
                    if (/^(Liked Songs|Your Episodes|Podcasts|Artists|Albums|Downloaded|Create playlist|Playlists|Recents|Your Library)$/i.test(title)) continue;
                    if (sub && (sub.includes('artist') || sub.includes('podcast')) && !sub.includes('playlist')) continue;
                    if (seen.has(title)) continue;
                    seen.add(title);
                    const imgEl = node.querySelector('img');
                    const artUrl = imgEl ? (imgEl.currentSrc || imgEl.getAttribute('src') || '') : '';
                    parsedPls.push({ title, artUrl, node: labelEl });
                    if (parsedPls.length >= 16) break;
                }
                latestParsedPls = parsedPls;
                if (useNativeNp) {
                    const cleanLine = (s) => String(s || '').replace(/[\r\n\t]+/g, ' ').trim();
                    const activeNav = isSearchActive
                        ? 'search'
                        : (p === '/' ? 'home'
                            : (p === '/collection/tracks' ? 'liked'
                                : (p === '/collection/albums' ? 'albums'
                                    : (p === '/collection/artists' ? 'artists'
                                        : (p === '/collection/playlists' ? 'playlists' : '')))));
                    const plLines = parsedPls.map((pl) => `pl=${cleanLine(pl.title)}\t${cleanLine(pl.artUrl)}`);
                    const sidePayload = [
                        `nav=${activeNav}`,
                        `user=${cleanLine(sidebarUserName)}`,
                        `ava=${cleanLine(sidebarUserAva)}`,
                        `upd=${state.updateVersion ? '1' : '0'}`,
                        ...plLines,
                    ].join('\n');
                    if (sidePayload !== lastNativeSidebarSig) {
                        lastNativeSidebarSig = sidePayload;
                        window.ipc?.postMessage(`sidebar:${sidePayload}`);
                    }
                }
                const sig = parsedPls.map(x => `${x.title}::${x.artUrl}`).join('|');
                if (sig !== lastPlSig) {
                    lastPlSig = sig;
                    plWrap.innerHTML = '';
                    parsedPls.forEach((pl) => {
                        const b = document.createElement('button');
                        b.className = 'nav-item';
                        if (pl.artUrl) {
                            const img = document.createElement('img');
                            img.className = 'pl-cov';
                            img.src = pl.artUrl;
                            img.alt = '';
                            b.appendChild(img);
                        } else {
                            b.innerHTML = '<svg viewBox="0 0 24 24"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>';
                        }
                        const sp = document.createElement('span');
                        sp.textContent = pl.title;
                        b.appendChild(sp);
                        b.addEventListener('click', () => {
                            state.searchMode = false;
                            applyUiMode();
                            pl.node.click();
                            sidebar.classList.remove('open');
                        });
                        plWrap.appendChild(b);
                    });
                }

                // Sync live Now-Playing widget + MediaSession + Sheet metadata
                const npRoot = document.querySelector('[data-testid="now-playing-widget"], aside[data-testid="now-playing-bar"], footer[data-testid="now-playing-bar"]');
                const trackEl = npRoot?.querySelector('[data-testid="context-item-info-title"] a, [data-testid="context-item-info-title"], a[data-testid="context-item-link"], a[href*="/track/"], a[href*="/episode/"]') || document.querySelector('[data-testid="context-item-info-title"]');
                const artistEl = npRoot?.querySelector('[data-testid="context-item-info-subtitles"], [data-testid="context-item-info-artist"], a[href*="/artist/"], a[href*="/show/"]') || document.querySelector('[data-testid="context-item-info-subtitles"], [data-testid="context-item-info-artist"]');
                const coverEl = npRoot?.querySelector('img') || document.querySelector('[data-testid="now-playing-widget"] img, [data-testid="cover-art-image"]');
                const msMeta = navigator.mediaSession?.metadata;
                const docParts = (document.title || '').includes(' • ') ? document.title.split(' • ') : [];
                const liveTitle = (trackEl && trackEl.textContent?.trim()) || msMeta?.title || (docParts[0] && !/^Spotify/i.test(docParts[0]) ? docParts[0].trim() : '');
                const liveArtist = (artistEl && artistEl.textContent?.trim()) || msMeta?.artist || (docParts[1] ? docParts[1].trim() : '');
                lcdTitle.textContent = liveTitle || 'Not Playing';
                lcdArtist.textContent = liveArtist || 'Spotify';
                sheetTitle.textContent = liveTitle || 'Not Playing';
                sheetArtist.textContent = liveArtist || 'Spotify';
                const coverSrc = coverEl?.currentSrc || coverEl?.src || (msMeta?.artwork?.[0]?.src || '');
                if (coverSrc && coverSrc !== lastArtSrc) {
                    lastArtSrc = coverSrc;
                    lcdArt.innerHTML = `<img src="${coverSrc}" alt="" />`;
                    sheetArt.innerHTML = `<img src="${coverSrc}" alt="" />`;
                } else if (!coverSrc && lastArtSrc) {
                    lastArtSrc = '';
                    const noteSvg = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>';
                    lcdArt.innerHTML = noteSvg;
                    sheetArt.innerHTML = noteSvg;
                }

                const ppBtn =
                    document.querySelector('[data-testid="control-button-playpause"]') ||
                    document.querySelector('[data-testid="now-playing-bar"] button[aria-label="Pause"], [data-testid="now-playing-bar"] button[aria-label="Play"]');
                const ppLabel = (ppBtn?.getAttribute('aria-label') || '').toLowerCase();
                const playNow = Boolean(liveTitle) && (/pause|pausar|pausieren|pausa|mettre en pause/.test(ppLabel) || navigator.mediaSession?.playbackState === 'playing');
                playIco.innerHTML = playNow
                    ? '<rect x="6" y="4" width="4" height="16" rx="1"/><rect x="14" y="4" width="4" height="16" rx="1"/>'
                    : '<polygon points="6 4 20 12 6 20 6 4"/>';

                const shuf = document.querySelector('[data-testid="control-button-shuffle"]');
                const rep = document.querySelector('[data-testid="control-button-repeat"]');
                shufBtn.classList.toggle('on', shuf?.getAttribute('aria-checked') === 'true');
                repBtn.classList.toggle('on', rep && rep.getAttribute('aria-checked') !== 'false' && rep.getAttribute('aria-checked') !== null);

                const posT = (document.querySelector('[data-testid="playback-position"]')?.textContent || '').trim();
                const durT = (document.querySelector('[data-testid="playback-duration"]')?.textContent || '').trim();
                const timeStr = liveTitle && posT && durT ? `${posT} / ${durT}` : '';
                lcdTime.textContent = timeStr;

                let progressRatio = 0;
                const progRange = document.querySelector('[data-testid="playback-progressbar"] input[type="range"]');
                if (progRange) {
                    const rMin = parseFloat(progRange.min) || 0;
                    const rMax = parseFloat(progRange.max) || 0;
                    const rVal = parseFloat(progRange.value) || 0;
                    if (rMax > rMin) {
                        progressRatio = Math.max(0, Math.min(1, (rVal - rMin) / (rMax - rMin)));
                    }
                } else {
                    const progStyle =
                        document.querySelector('[data-testid="playback-progressbar"] [data-testid="progress-bar"]')?.getAttribute('style') ||
                        document.querySelector('[data-testid="playback-progressbar"] [data-testid="progress-bar-indicator"]')?.getAttribute('style') ||
                        '';
                    const pm = progStyle.match(/--progress-bar-transform:\s*([0-9.]+)%/);
                    if (pm) {
                        progressRatio = Math.max(0, Math.min(1, (parseFloat(pm[1]) || 0) / 100));
                    } else {
                        const toSec = (s) => (s || '0:00').split(':').reduce((a, v) => a * 60 + (parseInt(v, 10) || 0), 0);
                        const ps = toSec(posT), ds = toSec(durT);
                        progressRatio = ds > 0 ? Math.max(0, Math.min(1, ps / ds)) : 0;
                    }
                }
                if (!isScrubbing) {
                    scrubFill.style.width = `${(progressRatio * 100).toFixed(2)}%`;
                }

                const lyrDom = document.querySelector('[data-testid="lyrics-button"], [data-testid="now-playing-bar"] button[aria-label*="Lyrics" i]');
                const queDom = document.querySelector('[data-testid="control-button-queue"], [data-testid="now-playing-bar"] button[aria-label*="Queue" i]');
                const lyrAvail = Boolean(lyrDom && !lyrDom.disabled && lyrDom.getAttribute('aria-disabled') !== 'true');
                const queAvail = Boolean(queDom && !queDom.disabled && queDom.getAttribute('aria-disabled') !== 'true');
                const lyrOn = Boolean(
                    lyrAvail && (
                        p.startsWith('/lyrics') ||
                        lyrDom?.getAttribute('aria-pressed') === 'true' ||
                        lyrDom?.getAttribute('data-active') === 'true' ||
                        document.querySelector('#main-view [data-testid="lyrics-page"], #main-view [data-testid="fullscreen-lyric"]')
                    )
                );
                const queOn = Boolean(
                    queAvail && (
                        p.startsWith('/queue') ||
                        queDom?.getAttribute('aria-pressed') === 'true' ||
                        queDom?.getAttribute('data-active') === 'true' ||
                        document.querySelector('#main-view + div:not([data-rms-empty-right="1"]) [data-testid="queue-page"], #main-view + div:not([data-rms-empty-right="1"]) [aria-label*="Queue" i]')
                    )
                );
                queBtn.style.display = queAvail ? '' : 'none';
                queBtn.classList.toggle('on', queOn);

                if (useNativeNp) {
                    const shufOn = shuf?.getAttribute('aria-checked') === 'true';
                    const repChecked = rep?.getAttribute('aria-checked');
                    const repLabel = (rep?.getAttribute('aria-label') || '').toLowerCase();
                    let repMode = 0;
                    if (repChecked && repChecked !== 'false') {
                        repMode = (repChecked === 'mixed' || /one|1|track/.test(repLabel)) ? 2 : 1;
                    }
                    const cleanLine = (s) => String(s || '').replace(/[\r\n]+/g, ' ').trim();
                    const npPayload = [
                        'vis=1',
                        `t=${cleanLine(liveTitle || 'Not Playing')}`,
                        `a=${cleanLine(liveArtist || 'Spotify')}`,
                        `tm=${cleanLine(timeStr)}`,
                        `p=${progressRatio.toFixed(3)}`,
                        `pl=${playNow ? 1 : 0}`,
                        `sh=${shufOn ? 1 : 0}`,
                        `rp=${repMode}`,
                        `art=${cleanLine(coverSrc)}`,
                        `la=${lyrAvail ? 1 : 0}`,
                        `lo=${lyrOn ? 1 : 0}`,
                        `qa=${queAvail ? 1 : 0}`,
                        `qo=${queOn ? 1 : 0}`,
                    ].join('\n');
                    if (npPayload !== lastNativeNpSig) {
                        lastNativeNpSig = npPayload;
                        window.ipc?.postMessage(`np:${npPayload}`);
                    }
                }

                const effVol = state.muted ? 0 : state.volume;
                fVolRange.value = String(state.volume);
                fVolRange.style.setProperty('--vol-pct', `${effVol}%`);
                fVolPct.textContent = state.muted ? 'Muted' : `${state.volume}%`;
                fVolMuteBtn.classList.toggle('muted', state.muted);
                fVolMuteBtn.textContent = state.muted ? 'Unmute' : 'Mute';

                setVolRange.value = String(state.volume);
                setVolRange.style.setProperty('--vol-pct', `${effVol}%`);
                setVolPct.textContent = state.muted ? 'Muted' : `${state.volume}%`;
                setVolMute.classList.toggle('muted', state.muted);
                setVolMute.textContent = state.muted ? 'Unmute App' : 'Mute App';
                setShieldLbl.textContent = state.shield ? `On • ${state.blocked} blocked` : 'Off';
                setShieldLbl.style.color = state.shield ? 'var(--f-green)' : 'var(--f-mute)';
                setTierLbl.textContent = state.accountTier === 'premium'
                    ? 'Premium'
                    : (state.accountTier === 'free' ? 'Free' : 'Detecting');
                setLayoutLbl.textContent = state.redesign ? 'Fusion' : 'Classic';
                setSettingsModeBtn.style.display = state.platformOs === 'macos' ? 'flex' : 'none';
                setSettingsModeLbl.textContent = state.nativeSettings ? 'Native macOS' : 'Legacy Web';
                setSpotdlLbl.textContent = state.spotdlEnabled ? 'Enabled' : 'Disabled';
                if (!state.spotdlEnabled) setSpotdlCard.classList.remove('open');
                setDlBadge.textContent = state.spotdlEnabled
                    ? (findDownloadableUrl() ? 'Ready' : 'spotdl')
                    : 'Off';
                setDlBadge.style.color = state.spotdlEnabled && findDownloadableUrl() ? 'var(--f-green)' : 'var(--f-mute)';
                if (state.updateVersion) {
                    setUpdBtn.style.display = 'flex';
                    setUpdLbl.textContent = `Update to v${state.updateVersion}`;
                    settingsBadge.classList.add('visible');
                } else {
                    setUpdBtn.style.display = 'none';
                    settingsBadge.classList.remove('visible');
                }
                volMute.classList.toggle('on', !state.muted && state.volume > 0);
                volIco.innerHTML = state.muted || state.volume === 0
                    ? '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><line x1="23" y1="9" x2="17" y2="15"/><line x1="17" y1="9" x2="23" y2="15"/>'
                    : '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/>';
            };

            (document.documentElement || document.body)?.appendChild(fusionHost);
            window.__rmsSyncFusionShell();
        };

        const mountReportModal = () => {
            if (document.getElementById('rms-report-host')) return;
            const rHost = document.createElement('div');
            rHost.id = 'rms-report-host';
            rHost.style.cssText = 'position:fixed;inset:0;pointer-events:none;z-index:2147483647;display:none;';
            const rShadow = rHost.attachShadow({ mode: 'open' });
            rShadow.innerHTML = `
                <style>
                    * { box-sizing: border-box; font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", Roboto, sans-serif; }
                    .backdrop {
                        position: fixed; inset: 0;
                        background: rgb(0 0 0 / 0.56);
                        backdrop-filter: blur(8px);
                        display: grid; place-items: center;
                        padding: 16px;
                        pointer-events: auto;
                    }
                    .card {
                        width: min(440px, 100%);
                        padding: 18px;
                        border-radius: 18px;
                        background: oklch(0.18 0.008 260 / 0.96);
                        border: 1px solid rgb(255 255 255 / 0.16);
                        box-shadow: 0 24px 60px rgb(0 0 0 / 0.72);
                        color: #f4f4f6;
                        display: flex; flex-direction: column; gap: 12px;
                    }
                    .head { display: flex; align-items: center; justify-content: space-between; }
                    .head strong { font-size: 15px; }
                    .close { width: 26px; height: 26px; border-radius: 50%; border: 0; background: rgb(255 255 255 / 0.08); color: #ccc; cursor: pointer; }
                    .seg { display: flex; gap: 4px; padding: 3px; border-radius: 10px; background: rgb(255 255 255 / 0.06); }
                    .seg button {
                        flex: 1; padding: 6px 10px; border: 0; border-radius: 8px;
                        background: transparent; color: #a1a1aa; font-size: 12px; font-weight: 600; cursor: pointer;
                    }
                    .seg button.on { background: #1ed760; color: #111; }
                    label.fld { display: grid; gap: 5px; font-size: 11.5px; font-weight: 600; color: #b4b4bc; }
                    input[type="text"], textarea {
                        width: 100%; padding: 8px 10px; border-radius: 9px;
                        border: 1px solid rgb(255 255 255 / 0.12);
                        background: rgb(0 0 0 / 0.35); color: #fff; font: inherit; font-size: 12.5px; outline: none;
                    }
                    textarea { resize: vertical; min-height: 76px; }
                    .togs { display: grid; gap: 8px; padding: 10px; border-radius: 10px; background: rgb(255 255 255 / 0.04); border: 1px solid rgb(255 255 255 / 0.08); }
                    .tog { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 12px; color: #e4e4e7; cursor: pointer; }
                    .tog small { display: block; font-size: 10.5px; color: #8c8c96; }
                    .foot { display: flex; justify-content: flex-end; gap: 8px; margin-top: 2px; }
                    .btn { padding: 8px 14px; border-radius: 999px; border: 1px solid rgb(255 255 255 / 0.12); background: rgb(255 255 255 / 0.07); color: #e4e4e7; font-size: 12px; font-weight: 600; cursor: pointer; }
                    .btn.submit { border: 0; background: #1ed760; color: #111; font-weight: 700; }
                </style>
                <div class="backdrop" id="rm-back">
                    <div class="card">
                        <div class="head">
                            <strong>Report Bug / Feature Request</strong>
                            <button class="close" id="rm-close" aria-label="Close">✕</button>
                        </div>
                        <div class="seg">
                            <button type="button" id="rm-tab-bug" class="on">Bug Report</button>
                            <button type="button" id="rm-tab-feat">Feature Request</button>
                        </div>
                        <label class="fld">
                            Title
                            <input type="text" id="rm-title" placeholder="Short summary of the issue or idea..." />
                        </label>
                        <label class="fld">
                            <span id="rm-desc-lbl">What happened &amp; steps to reproduce</span>
                            <textarea id="rm-desc" placeholder="Describe what happened vs what you expected..."></textarea>
                        </label>
                        <div class="togs">
                            <label class="tog">
                                <span>Include Window Screenshot<small>Copied to clipboard (paste into GitHub with Ctrl+V)</small></span>
                                <input type="checkbox" id="rm-shot" checked />
                            </label>
                            <label class="tog">
                                <span>Blur User Information<small>Masks profile avatar, playlists, and active song during capture</small></span>
                                <input type="checkbox" id="rm-blur" checked />
                            </label>
                        </div>
                        <div class="foot">
                            <button type="button" class="btn" id="rm-cancel">Cancel</button>
                            <button type="button" class="btn submit" id="rm-submit">Submit on GitHub ↗</button>
                        </div>
                    </div>
                </div>
            `;
            let kind = 'bug';
            const back = rShadow.getElementById('rm-back');
            const closeBtn = rShadow.getElementById('rm-close');
            const cancelBtn = rShadow.getElementById('rm-cancel');
            const tabBug = rShadow.getElementById('rm-tab-bug');
            const tabFeat = rShadow.getElementById('rm-tab-feat');
            const titleIn = rShadow.getElementById('rm-title');
            const descLbl = rShadow.getElementById('rm-desc-lbl');
            const descIn = rShadow.getElementById('rm-desc');
            const shotChk = rShadow.getElementById('rm-shot');
            const blurChk = rShadow.getElementById('rm-blur');
            const submitBtn = rShadow.getElementById('rm-submit');

            const setKind = (nextKind) => {
                kind = nextKind === 'feature' ? 'feature' : 'bug';
                tabBug.classList.toggle('on', kind === 'bug');
                tabFeat.classList.toggle('on', kind === 'feature');
                descLbl.textContent = kind === 'bug'
                    ? 'What happened & steps to reproduce'
                    : 'Proposed feature / problem it solves';
            };
            const closeModal = () => {
                rHost.style.display = 'none';
                document.documentElement?.removeAttribute('data-rms-privacy-blur');
            };
            window.__rmsOpenReportModal = (initialKind) => {
                setKind(initialKind || 'bug');
                rHost.style.display = 'block';
                setTimeout(() => titleIn.focus(), 40);
            };
            window.__rmsAfterScreenshot = () => {
                document.documentElement?.removeAttribute('data-rms-privacy-blur');
                closeModal();
            };

            tabBug.addEventListener('click', () => setKind('bug'));
            tabFeat.addEventListener('click', () => setKind('feature'));
            closeBtn.addEventListener('click', closeModal);
            cancelBtn.addEventListener('click', closeModal);
            back.addEventListener('click', (e) => { if (e.target === back) closeModal(); });
            shotChk.addEventListener('change', () => { blurChk.disabled = !shotChk.checked; });

            submitBtn.addEventListener('click', () => {
                const rawTitle = (titleIn.value || '').trim() || (kind === 'bug' ? 'Issue report' : 'Feature idea');
                const rawDesc = (descIn.value || '').trim() || '_No additional notes entered._';
                const envSummary = `${state.platformOs}, v0.2.4, layout=${state.redesign ? 'Fusion' : 'Classic'}, shield=${state.shield ? 'on' : 'off'}`;
                const qs = new URLSearchParams();
                if (kind === 'bug') {
                    qs.set('template', 'bug_report.yml');
                    qs.set('title', `[Bug]: ${rawTitle}`);
                    qs.set('summary', rawDesc + (shotChk.checked ? '\n\n_(Paste screenshot below with Ctrl+V)_' : ''));
                    qs.set('steps', '1. Opened RustMySpotify\n2. ...');
                    qs.set('env', envSummary);
                } else {
                    qs.set('template', 'feature_request.yml');
                    qs.set('title', `[Feature]: ${rawTitle}`);
                    qs.set('problem', rawDesc);
                    qs.set('solution', `Submitted from RustMySpotify (${envSummary})`);
                }
                const ghUrl = `https://github.com/yvs1n/rustmyspotify/issues/new?${qs.toString()}`;
                if (shotChk.checked) {
                    rHost.style.display = 'none';
                    if (blurChk.checked) {
                        document.documentElement?.setAttribute('data-rms-privacy-blur', '1');
                    }
                    requestAnimationFrame(() => requestAnimationFrame(() => {
                        window.ipc?.postMessage(`feedback_capture:${ghUrl}`);
                    }));
                } else {
                    closeModal();
                    window.ipc?.postMessage(`feedback_open:${ghUrl}`);
                }
            });

            (document.documentElement || document.body)?.appendChild(rHost);
        };

        rootParent.appendChild(host);
        mountFusionShell();
        mountReportModal();
        render();
        window.ipc?.postMessage('ui:ready');
    };

    window.addEventListener('keydown', (e) => {
        if (state.platformOs === 'macos' && e.metaKey && !e.shiftKey && !e.altKey && !e.ctrlKey && e.key.toLowerCase() === 'q') {
            e.preventDefault();
            window.ipc?.postMessage('win:close');
            return;
        }
        if ((e.ctrlKey || (state.platformOs === 'macos' && e.metaKey)) && !e.shiftKey && !e.altKey && (e.key.toLowerCase() === 'f' || e.key.toLowerCase() === 'k')) {
            if (document.documentElement?.dataset.rmsUi === 'fusion') {
                e.preventDefault();
                window.__rmsOpenSearch?.();
                return;
            }
        }
        if ((e.ctrlKey || e.metaKey) && e.shiftKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
            e.preventDefault();
            const delta = e.key === 'ArrowUp' ? 5 : -5;
            window.ipc?.postMessage(`volume_delta:${delta}`);
        } else if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === 'm') {
            e.preventDefault();
            window.ipc?.postMessage('mute:toggle');
        }
    });

    const onReady = () => {
        injectStyle();
        applyUiMode();
        mountTitlebar();
        syncPlaybackState();
        document.querySelectorAll('img').forEach(optimizeImgElement);
        handleAdPlayback();
        inspectAccountDom();

        const observer = new MutationObserver((mutations) => {
            if (!document.getElementById('rms-titlebar-host')) {
                mountTitlebar();
            }
            if (!document.getElementById('rms-fusion-host')) {
                mountFusionShell();
            }
            for (const m of mutations) {
                if (m.type === 'attributes' && m.target.tagName === 'IMG') {
                    optimizeImgElement(m.target);
                } else if (m.addedNodes) {
                    for (const node of m.addedNodes) {
                        if (node.nodeType !== 1) continue;
                        if (node.tagName === 'IMG') {
                            optimizeImgElement(node);
                        } else if (node.querySelectorAll) {
                            node.querySelectorAll('img').forEach(optimizeImgElement);
                        }
                    }
                }
            }
            window.__rmsSync?.({});
            syncPlaybackState();
            handleAdPlayback();
            inspectAccountDom();
            applyUiMode();
        });
        observer.observe(document.documentElement, {
            childList: true,
            subtree: true,
            attributes: true,
            attributeFilter: ['aria-label', 'src', 'srcset']
        });

        window.addEventListener('popstate', () => applyUiMode());

        let vScrollTimer = null;
        const lastScrollTop = new WeakMap();
        const markVScroll = () => {
            if (!document.documentElement) return;
            document.documentElement.dataset.rmsVscroll = '1';
            if (vScrollTimer) clearTimeout(vScrollTimer);
            vScrollTimer = setTimeout(() => {
                if (document.documentElement) {
                    delete document.documentElement.dataset.rmsVscroll;
                }
            }, 900);
        };
        window.addEventListener('wheel', (e) => {
            if (Math.abs(e.deltaY) > Math.abs(e.deltaX) && Math.abs(e.deltaY) > 0) {
                markVScroll();
            }
        }, { capture: true, passive: true });
        window.addEventListener('scroll', (e) => {
            const el = e.target;
            if (!el || el.nodeType !== 1) return;
            const cur = el.scrollTop || 0;
            if (lastScrollTop.has(el)) {
                if (Math.abs(cur - lastScrollTop.get(el)) > 0) {
                    markVScroll();
                }
            } else if (el.scrollHeight > el.clientHeight && cur > 0) {
                markVScroll();
            }
            lastScrollTop.set(el, cur);
        }, { capture: true, passive: true });

        setInterval(() => {
            if (!document.hidden && document.documentElement?.dataset.rmsUi === 'fusion') {
                applyUiMode();
            }
        }, 450);
    };

    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', onReady, { once: true });
    } else {
        onReady();
    }
    injectStyle();
    applyUiMode();
    mountTitlebar();
})();
"##;
/// Standalone 38px custom top bar HTML for the bounded Windows & Linux child WebView.
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub const TITLEBAR_HTML: &str = include_str!("assets/titlebar.html");

const SPOTIFY_CLEAN_CSS: &str = include_str!("assets/spotify_clean.css");
const SPOTIFY_BRIDGE_JS: &str = include_str!("assets/spotify_bridge.js");

fn quote_js_string(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 16);
    out.push('"');
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '<' => out.push_str("\\u003C"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// Composes the page initialization script by injecting Rust-owned constants
/// (sanitized stylesheet + shortcut table rendered from `crate::shortcuts`) into the small DOM bridge.
pub fn build_init_script() -> String {
    let css_lit = quote_js_string(SPOTIFY_CLEAN_CSS);
    let shortcuts_lit = quote_js_string(&shortcuts::render_help_grid_html());
    format!(
        "window.__RMS_CLEAN_CSS = {css_lit};\nwindow.__RMS_SHORTCUTS_HTML = {shortcuts_lit};\n{SPOTIFY_BRIDGE_JS}"
    )
}

pub fn build_cosmetic_css_script(css: &str) -> String {
    let escaped = css
        .replace('\\', "\\\\")
        .replace('`', "\\`")
        .replace("${", "\\${");
    format!(
        r#"(() => {{
            const id = 'rustmyspotify-cosmetic-css';
            let el = document.getElementById(id);
            const css = `{escaped}`;
            if (!css) {{
                if (el) el.remove();
                return;
            }}
            if (!el) {{
                el = document.createElement('style');
                el.id = id;
                (document.head || document.documentElement).appendChild(el);
            }}
            el.textContent = css;
        }})();"#
    )
}

#[allow(clippy::too_many_arguments)]
pub fn build_sync_state_script(
    shield: bool,
    blocked: u64,
    volume: u8,
    muted: bool,
    maximized: bool,
    update_version: Option<&str>,
    spotdl_enabled: bool,
    spotdl_available: bool,
    account_tier: &str,
    redesign_enabled: bool,
    native_settings_enabled: bool,
) -> String {
    let upd = update_version.unwrap_or("");
    let upd_escaped = upd.replace('\\', "\\\\").replace('"', "\\\"");
    let tier_escaped = account_tier.replace('\\', "\\\\").replace('"', "\\\"");
    let native_mixer = cfg!(target_os = "windows");
    let platform_os = if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    };
    let app_version = env!("CARGO_PKG_VERSION");
    format!(
        "window.__rmsSync?.({{shield:{shield},blocked:{blocked},volume:{volume},muted:{muted},maximized:{maximized},updateVersion:\"{upd_escaped}\",nativeMixer:{native_mixer},spotdlEnabled:{spotdl_enabled},spotdlAvailable:{spotdl_available},accountTier:\"{tier_escaped}\",redesign:{redesign_enabled},nativeSettings:{native_settings_enabled},platformOs:\"{platform_os}\",appVersion:\"{app_version}\"}});"
    )
}

pub fn build_toast_script(message: &str) -> String {
    let escaped = message.replace('\\', "\\\\").replace('"', "\\\"");
    format!("window.__rmsSync?.({{toast:\"{escaped}\"}});")
}

pub const OFFLINE_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Spotify</title>
<style>
  * { box-sizing: border-box; user-select: none; }
  html, body {
    margin: 0; padding: 0; width: 100%; height: 100%;
    background: #121212; color: #f4f4f6;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    display: flex; align-items: center; justify-content: center; text-align: center;
  }
  .box { max-width: 360px; padding: 32px; border-radius: 16px; background: #1c1c1e; border: 1px solid #2c2c2e; }
  h1 { margin: 0 0 8px; font-size: 20px; font-weight: 700; }
  p { margin: 0 0 24px; font-size: 14px; color: #a0a0a6; line-height: 1.5; }
  button {
    border: 0; padding: 11px 28px; border-radius: 999px;
    background: #1ed760; color: #121212; font-weight: 700; font-size: 14px; cursor: pointer;
  }
  button:hover { background: #2ce06e; }
</style>
</head>
<body>
  <div class="box">
    <h1>Spotify couldn't connect</h1>
    <p>Check your internet connection or firewall settings and try again.</p>
    <button onclick="window.ipc && window.ipc.postMessage('retry')">Retry</button>
  </div>
</body>
</html>"#;

fn extract_scheme_and_host(url: &str) -> Option<(&str, &str)> {
    let trimmed = url.trim();
    let (scheme, rest) = trimmed.split_once("://")?;
    let authority = rest.split(&['/', '?', '#'][..]).next()?;
    let host_port = authority
        .rsplit_once('@')
        .map(|(_, h)| h)
        .unwrap_or(authority);
    let host = host_port.split(':').next()?;
    Some((scheme, host))
}

fn host_matches(host: &str, domain: &str) -> bool {
    let h = host.to_ascii_lowercase();
    let d = domain.to_ascii_lowercase();
    h == d || h.ends_with(&format!(".{d}"))
}

pub fn is_google_recaptcha_url(url: &str) -> bool {
    let trimmed = url.trim();
    let Some((scheme, host)) = extract_scheme_and_host(trimmed) else {
        return false;
    };
    if !scheme.eq_ignore_ascii_case("https") {
        return false;
    }
    if host_matches(host, "recaptcha.net") || host_matches(host, "recaptcha.google.com") {
        return true;
    }
    if (host.eq_ignore_ascii_case("google.com") || host.eq_ignore_ascii_case("www.google.com"))
        && let Some((_, rest)) = trimmed.split_once("://")
        && let Some((_, path)) = rest.split_once('/')
    {
        return path.starts_with("recaptcha/");
    }
    false
}

pub fn is_allowed_in_app_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed == "about:blank"
        || trimmed.starts_with("blob:")
        || trimmed.starts_with("data:")
        || trimmed.starts_with("chrome-error://")
    {
        return true;
    }
    if is_google_recaptcha_url(trimmed) {
        return true;
    }
    let Some((scheme, host)) = extract_scheme_and_host(trimmed) else {
        return false;
    };
    if !scheme.eq_ignore_ascii_case("https") {
        return false;
    }
    const ALLOWED_DOMAINS: &[&str] = &[
        "spotify.com",
        "scdn.co",
        "spotifycdn.com",
        "accounts.google.com",
        "accounts.youtube.com",
        "apis.google.com",
        "oauth2.googleapis.com",
        "appleid.apple.com",
        "facebook.com",
        "challenges.cloudflare.com",
        "recaptcha.net",
        "recaptcha.google.com",
        "gstatic.com",
    ];
    ALLOWED_DOMAINS
        .iter()
        .any(|domain| host_matches(host, domain))
}

pub fn is_auth_popup_url(url: &str) -> bool {
    let Some((scheme, host)) = extract_scheme_and_host(url) else {
        return false;
    };
    if !scheme.eq_ignore_ascii_case("https") {
        return false;
    }
    const AUTH_DOMAINS: &[&str] = &[
        "accounts.spotify.com",
        "login.spotify.com",
        "accounts.google.com",
        "appleid.apple.com",
        "facebook.com",
    ];
    AUTH_DOMAINS.iter().any(|domain| host_matches(host, domain))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_spotify_and_auth_urls() {
        assert!(is_allowed_in_app_url("https://open.spotify.com/"));
        assert!(is_allowed_in_app_url(
            "https://accounts.spotify.com/en/login"
        ));
        assert!(is_allowed_in_app_url(
            "https://accounts.google.com/o/oauth2/v2/auth"
        ));
        assert!(is_allowed_in_app_url(
            "https://www.google.com/recaptcha/api2/anchor?k=123"
        ));
        assert!(is_google_recaptcha_url(
            "https://www.google.com/recaptcha/enterprise/anchor"
        ));
        assert!(!is_google_recaptcha_url(
            "https://www.google.com/search?q=spotify"
        ));
        assert!(is_allowed_in_app_url(
            "https://appleid.apple.com/auth/authorize"
        ));
        assert!(is_allowed_in_app_url("about:blank"));
    }

    #[test]
    fn redirects_external_urls() {
        assert!(!is_allowed_in_app_url("https://www.wikipedia.org/"));
        assert!(!is_allowed_in_app_url(
            "https://lh3.googleusercontent.com/avatar"
        ));
        assert!(!is_google_recaptcha_url(
            "https://evil.google.com/recaptcha/api2"
        ));
        assert!(!is_allowed_in_app_url("http://open.spotify.com/"));
        assert!(!is_allowed_in_app_url("https://evil-spotify.com/"));
        assert!(!is_allowed_in_app_url("javascript:alert(1)"));
    }

    #[test]
    fn identifies_auth_popups() {
        assert!(is_auth_popup_url("https://accounts.google.com/signin"));
        assert!(is_auth_popup_url("https://www.facebook.com/login.php"));
        assert!(!is_auth_popup_url("https://open.spotify.com/artist/123"));
    }

    #[test]
    fn builds_clean_init_and_sync_scripts() {
        let css_script =
            build_cosmetic_css_script("[data-testid=\"ad\"] { display: none !important; }");
        assert!(css_script.contains("rustmyspotify-cosmetic-css"));
        let sync = build_sync_state_script(true, 12, 80, false, true, Some("0.3.0"), true, true, "premium", true, true);
        assert!(sync.starts_with("window.__rmsSync?.({shield:true,blocked:12,volume:80,muted:false,maximized:true,updateVersion:\"0.3.0\",nativeMixer:"));
        assert!(sync.contains("spotdlEnabled:true,spotdlAvailable:true,accountTier:\"premium\",redesign:true,nativeSettings:true,platformOs:"));
        assert!(INIT_SCRIPT.contains("data-rms-ui=\"fusion\""));
        assert!(INIT_SCRIPT.contains("layout:toggle"));
        let init = build_init_script();
        assert!(init.contains("replaceClassicSpotifyLogo"));
        assert!(
            init.contains("data-rms-tier=\"premium\"")
                || init.contains("data-rms-tier=\\\"premium\\\"")
        );
        assert!(init.contains("window.__rmsPlayPause"));
        assert!(init.contains("window.__rmsFocusRegion"));
        assert!(TITLEBAR_HTML.contains("bar:ready"));
        assert!(TITLEBAR_HTML.contains("nav:focus_spotify"));
    }
}
