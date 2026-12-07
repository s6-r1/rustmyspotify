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
            transform: translate3d(0, 0, 0) !important;
            overscroll-behavior: none !important;
        }
        body > #main,
        body > .Root,
        body > [data-testid="root"],
        .Root__top-container {
            height: 100% !important;
            min-height: 100% !important;
            max-height: 100% !important;
        }
        a[href="/download"],
        a[href^="https://www.spotify.com/download"],
        a[href*="open.spotify.com/download"],
        [data-testid="install-app-button"] {
            display: none !important;
        }
        ::-webkit-scrollbar {
            width: 10px;
            height: 10px;
        }
        ::-webkit-scrollbar-track {
            background: transparent;
        }
        ::-webkit-scrollbar-thumb {
            background: rgba(255, 255, 255, 0.22);
            border-radius: 5px;
        }
        ::-webkit-scrollbar-thumb:hover {
            background: rgba(255, 255, 255, 0.36);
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

        html[data-rms-ui="fusion"] body {
            top: 0 !important;
            height: 100vh !important;
            height: 100dvh !important;
            max-height: 100vh !important;
            max-height: 100dvh !important;
            box-sizing: border-box !important;
            padding-left: 220px !important;
            background: #141414 !important;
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
        html[data-rms-ui="fusion"] [data-testid="root"] > div:first-child > div:has(> aside[data-testid="now-playing-bar"]) {
            position: fixed !important;
            left: 220px !important;
            bottom: 0 !important;
            width: min(960px, calc(100vw - 220px)) !important;
            height: 84px !important;
            opacity: 0.001 !important;
            pointer-events: auto !important;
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
            padding-top: 0 !important;
        }
        html[data-rms-ui="fusion"] #main-view > div,
        html[data-rms-ui="fusion"] .main-view-container,
        html[data-rms-ui="fusion"] #main-view [data-overlayscrollbars-viewport],
        html[data-rms-ui="fusion"] [data-testid="home-page"],
        html[data-rms-ui="fusion"] [data-testid="home-page"] > div {
            background-color: #141414 !important;
            background-image: none !important;
            border-radius: 0 !important;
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
        html[data-rms-ui="fusion"] #main-view main > div[style*="background"],
        html[data-rms-ui="fusion"] #main-view [data-testid="home-page"] > div[style*="background"],
        html[data-rms-ui="fusion"] #main-view [data-testid="home-page"] [style*="linear-gradient"] {
            background: transparent !important;
            background-color: transparent !important;
            background-image: none !important;
            opacity: 0 !important;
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

        /* Leave generous scroll clearance under Spotify scroll viewports for floating capsule + inline search */
        html[data-rms-ui="fusion"] #main-view [data-overlayscrollbars-viewport],
        html[data-rms-ui="fusion"] .main-view-container__scroll-node-child,
        html[data-rms-ui="fusion"] [data-testid="lyrics-page"] {
            padding-bottom: 112px !important;
        }
        html[data-rms-ui="fusion"][data-rms-route="search"] #main-view {
            padding-top: 64px !important;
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
        /* Compact Designer Entity Hero: Cover (Left) + Title/Meta (Top Right) + Action Buttons (Bottom Right within Cover Height) */
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) [data-testid="entity-header"] {
            position: relative !important;
            z-index: 1 !important;
            min-height: 196px !important;
            height: 196px !important;
            max-height: 196px !important;
            padding: 12px 24px !important;
            align-items: flex-start !important;
        }
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) [data-testid="entity-header"] > div:last-child {
            display: flex !important;
            flex-direction: row !important;
            flex-wrap: nowrap !important;
            align-items: flex-start !important;
            gap: 20px !important;
            width: 100% !important;
            height: 172px !important;
            min-height: 172px !important;
            padding: 0 !important;
            margin: 0 !important;
        }
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [data-testid="entity-header"] > div:last-child > div:first-child:empty {
            display: none !important;
        }
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [data-testid="entity-header"] > div:last-child > div:has([data-testid="playlist-image"], [data-testid="entity-image"], img):not(:has([data-testid="entityTitle"])),
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [data-testid="entity-header"] > div:last-child > button:has(img),
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [data-testid="entity-header"] [data-testid="playlist-image"],
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [data-testid="entity-header"] [data-testid="entity-image"],
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [data-testid="entity-header"] > div:last-child > button:has(img) img {
            width: 172px !important;
            height: 172px !important;
            min-width: 172px !important;
            min-height: 172px !important;
            max-height: 172px !important;
            flex-shrink: 0 !important;
            margin: 0 !important;
            align-self: flex-start !important;
        }
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [data-testid="entity-header"] > div:last-child > div:last-child {
            display: flex !important;
            flex-direction: column !important;
            justify-content: flex-start !important;
            align-self: flex-start !important;
            margin-top: 0 !important;
            padding-top: 2px !important;
            padding-bottom: 52px !important;
            min-width: 0 !important;
            flex: 1 1 0% !important;
        }
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [data-testid="entity-header"] > div:last-child > div:last-child > * {
            margin-top: 0 !important;
        }
        html[data-rms-ui="fusion"] #main-view [data-testid="entity-header"] h1 {
            font-size: clamp(1.3rem, 2.3vw, 2.05rem) !important;
            line-height: 1.08 !important;
            margin-block: 3px 5px !important;
        }
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) div:has([data-testid="action-bar-row"]) {
            position: relative !important;
            z-index: 6 !important;
            overflow: visible !important;
        }
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) > div:has([data-testid="action-bar-row"]),
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) div:has(> [data-testid="action-bar-row"]),
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) div:has(> div > [data-testid="action-bar-row"]) {
            position: relative !important;
            z-index: 6 !important;
            overflow: visible !important;
            min-height: 0 !important;
            height: auto !important;
            padding-top: 0 !important;
            padding-bottom: 4px !important;
            margin-top: 0 !important;
            margin-bottom: 0 !important;
            background: transparent !important;
            background-image: none !important;
        }
        @media (min-width: 720px) {
            html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) [data-testid="action-bar-row"] {
                position: relative !important;
                z-index: 8 !important;
                margin: -56px 0 12px 192px !important;
                width: calc(100% - 192px) !important;
                min-height: 44px !important;
                padding: 0 !important;
                align-items: center !important;
                gap: 10px !important;
            }
            html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) [data-testid="action-bar-row"] [data-testid="play-button"] {
                transform: scale(0.76) !important;
                transform-origin: left center !important;
                margin-right: -8px !important;
            }
        }
        @media (max-width: 719px) {
            html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) [data-testid="entity-header"] {
                height: auto !important;
                max-height: none !important;
            }
            html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) [data-testid="entity-header"] > div:last-child {
                height: auto !important;
                max-height: none !important;
            }
            html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [data-testid="entity-header"] > div:last-child > div:last-child {
                padding-bottom: 0 !important;
                height: auto !important;
                max-height: none !important;
            }
            html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [data-testid="has-action-bar-row-unused"],
            html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) [data-testid="action-bar-row"] {
                margin: 0 !important;
                padding: 6px 0 8px !important;
            }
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

        /* Roomy Tracklists across Playlists, Albums, Liked Songs, Artist, Queue, Search */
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
        html[data-rms-ui="fusion"] [role="dialog"] > div,
        html[data-rms-ui="fusion"] [data-tippy-root] .tippy-box {
            background: oklch(0.20 0.008 260 / 0.92) !important;
            backdrop-filter: blur(22px) saturate(1.4) !important;
            -webkit-backdrop-filter: blur(22px) saturate(1.4) !important;
            border: 1px solid var(--rms-rule-hi) !important;
            border-radius: 14px !important;
            box-shadow: 0 18px 46px rgb(0 0 0 / 0.64) !important;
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
                padding-top: 88px !important;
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
        redesign: true,
        platformOs: detectNavigatorOs()
    };

    const applyUiMode = () => {
        if (!document.documentElement) return;
        const isWebPlayer = location.hostname === 'open.spotify.com';
        const isFusion = Boolean(state.redesign && isWebPlayer);
        document.documentElement.dataset.rmsUi = isFusion ? 'fusion' : 'default';
        document.documentElement.dataset.rmsRoute = location.pathname.startsWith('/search') ? 'search' : 'stage';
        if (isFusion) {
            const rightSidebar = document.querySelector('#main-view + div');
            if (rightSidebar) {
                const hasPanel = Boolean(rightSidebar.querySelector('[data-testid="NPV"], [data-testid="queue-page"], section, h1, h2'));
                if (hasPanel && rightSidebar.getBoundingClientRect().width >= 120) {
                    rightSidebar.removeAttribute('data-rms-empty-right');
                } else {
                    rightSidebar.setAttribute('data-rms-empty-right', '1');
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
                    margin-right: 10px;
                    gap: 8px;
                    padding: 0;
                    background: transparent;
                    box-shadow: none;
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
                .titlebar[data-os="macos"] .mac-controls {
                    display: inline-flex;
                }
                .titlebar[data-os="macos"] .divider,
                .titlebar[data-os="macos"] .win-controls {
                    display: none;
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
                    background: var(--rms-popover);
                    box-shadow: 0 0 0 1px var(--rms-border), 0 16px 36px rgb(0 0 0 / 0.6);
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

            layoutBtn.classList.toggle('active-shield', state.redesign);
            layoutBtn.classList.toggle('off', !state.redesign);
            layoutStateLabel.textContent = state.redesign ? 'Fusion' : 'Classic';
            layoutBtn.dataset.hoverInfo = state.redesign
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
            if (typeof next.redesign === 'boolean') state.redesign = next.redesign;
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
                        --f-green: #1ed760;
                        --f-rust: #de722b;
                        --f-ink: oklch(0.96 0 0);
                        --f-dim: oklch(0.75 0 0);
                        --f-mute: oklch(0.55 0 0);
                        font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", Roboto, sans-serif;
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
                    .sidebar[data-os="macos"] .side-drag {
                        padding-left: 70px;
                    }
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
                        border-top: 1px solid var(--f-rule);
                        padding: 10px 12px 11px;
                        display: flex;
                        flex-direction: column;
                        flex-shrink: 0;
                    }
                    .side-actions {
                        display: flex;
                        gap: 8px;
                        max-height: 0;
                        opacity: 0;
                        overflow: hidden;
                        margin-bottom: 0;
                        pointer-events: none;
                        transform: translateY(4px);
                        transition: max-height 180ms ease, opacity 160ms ease, margin-bottom 180ms ease, transform 180ms ease;
                    }
                    .side-bottom:hover .side-actions,
                    .side-bottom:focus-within .side-actions {
                        max-height: 30px;
                        opacity: 1;
                        margin-bottom: 10px;
                        pointer-events: auto;
                        transform: translateY(0);
                    }
                    .side-mini-btn {
                        flex: 1;
                        height: 26px;
                        padding: 0 8px;
                        border-radius: 8px;
                        background: rgb(255 255 255 / 0.045);
                        border: 1px solid rgb(255 255 255 / 0.08);
                        font-size: 11px;
                        font-weight: 600;
                        color: var(--f-dim);
                        display: inline-flex;
                        align-items: center;
                        justify-content: center;
                        gap: 5px;
                    }
                    .side-mini-btn:hover {
                        background: rgb(255 255 255 / 0.09);
                        color: var(--f-ink);
                    }
                    .side-mini-btn svg {
                        width: 12px;
                        height: 12px;
                        stroke: currentColor;
                        fill: none;
                        stroke-width: 1.9;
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

                    /* Inline Spotlight Search Capsule on /search */
                    .search-wrap {
                        display: none;
                        position: fixed;
                        top: 12px;
                        left: calc(220px + (100vw - 220px) / 2);
                        transform: translateX(-50%);
                        width: min(440px, calc(100vw - 440px));
                        min-width: 210px;
                        height: 36px;
                        padding: 0 12px;
                        border-radius: 999px;
                        background: var(--f-glass);
                        backdrop-filter: blur(22px) saturate(1.4);
                        -webkit-backdrop-filter: blur(22px) saturate(1.4);
                        border: 1px solid var(--f-rule-hi);
                        box-shadow: 0 10px 28px rgb(0 0 0 / 0.45);
                        align-items: center;
                        gap: 8px;
                        pointer-events: auto;
                        z-index: 3;
                    }
                    .search-wrap.open { display: flex; }
                    .search-wrap svg { width: 15px; height: 15px; stroke: var(--f-mute); fill: none; stroke-width: 2; flex-shrink: 0; }
                    .search-wrap input {
                        flex: 1;
                        min-width: 0;
                        background: transparent;
                        border: 0;
                        outline: none;
                        color: var(--f-ink);
                        font: inherit;
                        font-size: 13px;
                    }

                    /* Floating Liquid-Glass Apple-Music Now-Playing Pill */
                    .player {
                        position: fixed;
                        bottom: 14px;
                        left: calc(220px + (100vw - 220px) / 2);
                        transform: translateX(-50%);
                        width: min(640px, calc(100vw - 252px));
                        padding: 6px 12px;
                        border-radius: 9999px;
                        background: rgb(30 30 34 / 0.88);
                        backdrop-filter: blur(26px) saturate(1.55);
                        -webkit-backdrop-filter: blur(26px) saturate(1.55);
                        border: 1px solid rgb(255 255 255 / 0.15);
                        box-shadow:
                            0 18px 46px rgb(0 0 0 / 0.65),
                            inset 0 1px 0 rgb(255 255 255 / 0.18);
                        display: grid;
                        grid-template-columns: auto minmax(0, 1fr) auto;
                        align-items: center;
                        gap: 10px;
                        pointer-events: auto;
                        z-index: 3;
                    }
                    .p-controls, .p-right { display: inline-flex; align-items: center; gap: 2px; }
                    .p-btn {
                        width: 28px;
                        height: 28px;
                        border-radius: 50%;
                        display: grid;
                        place-items: center;
                        color: var(--f-dim);
                        transition: background-color 120ms ease, color 120ms ease;
                    }
                    .p-btn:hover { background: rgb(255 255 255 / 0.10); color: var(--f-ink); }
                    .p-btn.on { color: var(--f-green); }
                    .p-btn svg {
                        width: 14px;
                        height: 14px;
                        stroke: currentColor;
                        fill: none;
                        stroke-width: 1.9;
                        stroke-linecap: round;
                        stroke-linejoin: round;
                    }
                    .p-btn.play svg { width: 16px; height: 16px; fill: currentColor; stroke: none; }

                    .lcd {
                        position: relative;
                        min-width: 0;
                        height: 40px;
                        padding: 0 12px 3px 6px;
                        border-radius: 10px;
                        background: rgb(16 16 18 / 0.72);
                        border: 1px solid rgb(255 255 255 / 0.08);
                        display: flex;
                        align-items: center;
                        gap: 9px;
                        overflow: hidden;
                        cursor: pointer;
                        text-align: left;
                    }
                    .lcd:hover {
                        background: rgb(22 22 26 / 0.85);
                        border-color: rgb(255 255 255 / 0.14);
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
                        width: 28px;
                        height: 28px;
                        border-radius: 6px;
                        background: rgb(255 255 255 / 0.07);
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
                    .lcd-scrub {
                        position: absolute;
                        left: 0;
                        right: 0;
                        bottom: 0;
                        height: 3px;
                        background: rgb(255 255 255 / 0.10);
                        cursor: pointer;
                    }
                    .lcd-fill {
                        width: 0%;
                        height: 100%;
                        background: linear-gradient(90deg in oklch, var(--f-rust), var(--f-green));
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
                            left: 50%;
                            top: 46px;
                            width: calc(100vw - 24px);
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
                        <div class="side-actions">
                            <button class="side-mini-btn" id="f-bug-btn" title="Report a Bug with Optional Screenshot">
                                <svg viewBox="0 0 24 24"><path d="m8 2 1.88 1.88M14.12 3.88 16 2M9 7.13v-1a3 3 0 1 1 6 0v1"/><path d="M12 20c-3.3 0-6-2.7-6-6v-3a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v3c0 3.3-2.7 6-6 6"/><path d="M12 20v-9M6.53 9C4.6 8.8 3 7.1 3 5M6 13H2M3 21c0-2.1 1.7-3.9 3.8-4M20.97 5c0 2.1-1.6 3.8-3.5 4M22 13h-4M17.2 17c2.1.1 3.8 1.9 3.8 4"/></svg>
                                <span>Bug</span>
                            </button>
                            <button class="side-mini-btn" id="f-fb-btn" title="Send Feature Request or Feedback">
                                <svg viewBox="0 0 24 24"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>
                                <span>Feedback</span>
                            </button>
                        </div>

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
                    <input id="f-search-input" type="search" placeholder="Search songs, artists, albums, playlists..." />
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
                    <div class="np-actions">
                        <button class="np-action-btn primary" id="f-sheet-queue">Queue / Up Next</button>
                        <button class="np-action-btn" id="f-sheet-lyrics">Synced Lyrics</button>
                        <button class="np-action-btn" id="f-sheet-npv">Now Playing View</button>
                    </div>
                </div>

                <div class="player" id="f-player">
                    <div class="p-controls">
                        <button class="p-btn hide-mini" id="f-shuf" title="Shuffle">
                            <svg viewBox="0 0 24 24"><polyline points="16 3 21 3 21 8"/><line x1="4" y1="20" x2="21" y2="3"/><polyline points="21 16 21 21 16 21"/><line x1="15" y1="15" x2="21" y2="21"/><line x1="4" y1="4" x2="9" y2="9"/></svg>
                        </button>
                        <button class="p-btn" id="f-prev" title="Previous">
                            <svg viewBox="0 0 24 24"><polygon points="19 20 9 12 19 4 19 20"/><line x1="5" y1="19" x2="5" y2="5"/></svg>
                        </button>
                        <button class="p-btn play" id="f-play" title="Play / Pause">
                            <svg id="f-play-ico" viewBox="0 0 24 24"><polygon points="6 4 20 12 6 20 6 4"/></svg>
                        </button>
                        <button class="p-btn" id="f-next" title="Next">
                            <svg viewBox="0 0 24 24"><polygon points="5 4 15 12 5 20 5 4"/><line x1="19" y1="5" x2="19" y2="19"/></svg>
                        </button>
                        <button class="p-btn hide-mini" id="f-rep" title="Repeat">
                            <svg viewBox="0 0 24 24"><polyline points="17 1 21 5 17 9"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><polyline points="7 23 3 19 7 15"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/></svg>
                        </button>
                    </div>

                    <button class="lcd" id="f-lcd" title="Click for Queue & Lyrics options">
                        <div class="lcd-art" id="f-lcd-art">
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>
                        </div>
                        <div class="lcd-meta">
                            <div class="lcd-title" id="f-lcd-title">Not Playing</div>
                            <div class="lcd-artist" id="f-lcd-artist">Spotify</div>
                        </div>
                        <div class="lcd-scrub" id="f-scrub" title="Seek">
                            <div class="lcd-fill" id="f-fill"></div>
                        </div>
                    </button>

                    <div class="p-right">
                        <button class="p-btn hide-mini" id="f-lyr-btn" title="Synced Lyrics">
                            <svg viewBox="0 0 24 24"><path d="M12 1a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V4a3 3 0 0 0-3-3z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2"/></svg>
                        </button>
                        <button class="p-btn hide-mini" id="f-que-btn" title="Queue">
                            <svg viewBox="0 0 24 24"><line x1="8" y1="6" x2="21" y2="6"/><line x1="8" y1="12" x2="21" y2="12"/><line x1="8" y1="18" x2="21" y2="18"/><line x1="3" y1="6" x2="3.01" y2="6"/><line x1="3" y1="12" x2="3.01" y2="12"/><line x1="3" y1="18" x2="3.01" y2="18"/></svg>
                        </button>
                        <button class="p-btn" id="f-vol" title="Mute / Unmute App">
                            <svg id="f-vol-ico" viewBox="0 0 24 24"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/></svg>
                        </button>
                    </div>
                </div>
            `;

            const sidebar = fShadow.getElementById('f-sidebar');
            const mobMenu = fShadow.getElementById('f-mob-menu');
            const sideDrag = fShadow.getElementById('f-side-drag');
            const plWrap = fShadow.getElementById('f-playlists');
            const bugBtn = fShadow.getElementById('f-bug-btn');
            const fbBtn = fShadow.getElementById('f-fb-btn');
            const userBtn = fShadow.getElementById('f-user-btn');
            const userAva = fShadow.getElementById('f-user-ava');
            const userName = fShadow.getElementById('f-user-name');
            const classicBtn = fShadow.getElementById('f-classic-btn');
            const searchWrap = fShadow.getElementById('f-search-wrap');
            const searchInput = fShadow.getElementById('f-search-input');
            const npSheet = fShadow.getElementById('f-np-sheet');
            const sheetArt = fShadow.getElementById('f-sheet-art');
            const sheetTitle = fShadow.getElementById('f-sheet-title');
            const sheetArtist = fShadow.getElementById('f-sheet-artist');
            const sheetClose = fShadow.getElementById('f-sheet-close');
            const sheetQueue = fShadow.getElementById('f-sheet-queue');
            const sheetLyrics = fShadow.getElementById('f-sheet-lyrics');
            const sheetNpv = fShadow.getElementById('f-sheet-npv');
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
            const scrubBar = fShadow.getElementById('f-scrub');
            const scrubFill = fShadow.getElementById('f-fill');
            const lyrBtn = fShadow.getElementById('f-lyr-btn');
            const queBtn = fShadow.getElementById('f-que-btn');
            const volMute = fShadow.getElementById('f-vol');
            const volIco = fShadow.getElementById('f-vol-ico');

            const triggerControl = (selectors) => {
                for (const sel of selectors) {
                    const el = document.querySelector(sel);
                    if (el) {
                        try {
                            el.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }));
                            el.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }));
                            el.dispatchEvent(new PointerEvent('pointerup', { bubbles: true }));
                            el.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
                        } catch (_) {}
                        el.click();
                        [60, 220, 550].forEach((ms) => setTimeout(() => window.__rmsSyncFusionShell?.(), ms));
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

            fShadow.querySelectorAll('[data-nav]').forEach((btn) => {
                btn.addEventListener('click', () => {
                    const nav = btn.dataset.nav;
                    if (nav === 'home') spaNavigate('/', '[data-testid="home-button"]');
                    else if (nav === 'search') {
                        spaNavigate('/search', '[data-testid="search-icon"] button, a[href="/search"]');
                        setTimeout(() => searchInput.focus(), 90);
                    }
                    else if (nav === 'new') spaNavigate('/genre/0JQ5DAqbMKFz6FAsUtgAab');
                    else if (nav === 'recent') {
                        const jumpLink = Array.from(document.querySelectorAll('a[data-testid="see-all-link"], a[href*="/section/"]')).find((a) => /jump back|recently/i.test(a.closest('section')?.textContent || ''));
                        if (jumpLink) { jumpLink.click(); sidebar.classList.remove('open'); }
                        else spaNavigate('/genre/recently-played');
                    }
                    else if (nav === 'artists') {
                        if (!findLibraryItemClick(/^Artists$/i)) spaNavigate('/collection/artists');
                        else spaNavigate('/collection/artists');
                    }
                    else if (nav === 'albums') {
                        if (!findLibraryItemClick(/^Albums$/i)) spaNavigate('/collection/albums');
                        else spaNavigate('/collection/albums');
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
                });
            });

            searchInput.addEventListener('input', () => {
                const liveInput = document.querySelector('[data-testid="search-input"]');
                if (liveInput) {
                    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')?.set;
                    if (setter) setter.call(liveInput, searchInput.value);
                    else liveInput.value = searchInput.value;
                    liveInput.dispatchEvent(new Event('input', { bubbles: true }));
                }
            });

            shufBtn.addEventListener('click', () => triggerControl(['[data-testid="control-button-shuffle"]', '[data-testid="now-playing-bar"] button[aria-label*="Shuffle" i]']));
            prevBtn.addEventListener('click', () => triggerControl(['[data-testid="control-button-skip-back"]', '[data-testid="now-playing-bar"] button[aria-label*="Previous" i]']));
            playBtn.addEventListener('click', () => triggerControl(['[data-testid="control-button-playpause"]', '[data-testid="now-playing-bar"] button[aria-label*="Play" i]', '[data-testid="now-playing-bar"] button[aria-label*="Pause" i]']));
            nextBtn.addEventListener('click', () => triggerControl(['[data-testid="control-button-skip-forward"]', '[data-testid="now-playing-bar"] button[aria-label*="Next" i]']));
            repBtn.addEventListener('click', () => triggerControl(['[data-testid="control-button-repeat"]', '[data-testid="now-playing-bar"] button[aria-label*="Repeat" i]']));
            volMute.addEventListener('click', () => window.ipc?.postMessage('mute:toggle'));
            userBtn.addEventListener('click', () => document.querySelector('[data-testid="user-widget-link"]')?.click());
            bugBtn.addEventListener('click', () => window.__rmsOpenReportModal?.('bug'));
            fbBtn.addEventListener('click', () => window.__rmsOpenReportModal?.('feature'));
            lcdBtn.addEventListener('click', (e) => {
                if (e.target.closest('#f-scrub')) return;
                npSheet.classList.toggle('open');
            });
            sheetClose.addEventListener('click', () => npSheet.classList.remove('open'));
            sheetQueue.addEventListener('click', () => {
                npSheet.classList.remove('open');
                if (!triggerControl(['[data-testid="control-button-queue"]', 'button[aria-label*="Queue" i]'])) {
                    spaNavigate('/queue');
                }
            });
            sheetLyrics.addEventListener('click', () => {
                npSheet.classList.remove('open');
                if (!triggerControl(['[data-testid="lyrics-button"]', 'button[aria-label*="Lyrics" i]'])) {
                    spaNavigate('/lyrics');
                }
            });
            sheetNpv.addEventListener('click', () => {
                npSheet.classList.remove('open');
                triggerControl(['[data-testid="control-button-npv"]', 'button[aria-label*="Now Playing" i]']);
            });
            lyrBtn.addEventListener('click', () => {
                if (!triggerControl(['[data-testid="lyrics-button"]', 'button[aria-label*="Lyrics" i]'])) {
                    spaNavigate('/lyrics');
                }
            });
            queBtn.addEventListener('click', () => {
                if (!triggerControl(['[data-testid="control-button-queue"]', 'button[aria-label*="Queue" i]'])) {
                    spaNavigate('/queue');
                }
            });

            scrubBar.addEventListener('click', (e) => {
                e.stopPropagation();
                const liveBar = document.querySelector('[data-testid="playback-progressbar"] [data-testid="progress-bar"]') || document.querySelector('[data-testid="progress-bar"]');
                if (!liveBar) return;
                const r = scrubBar.getBoundingClientRect();
                const ratio = Math.max(0, Math.min(1, (e.clientX - r.left) / Math.max(1, r.width)));
                const lr = liveBar.getBoundingClientRect();
                const cx = lr.left + lr.width * ratio;
                const cy = lr.top + lr.height / 2;
                ['mousedown', 'mouseup', 'click'].forEach((type) => {
                    liveBar.dispatchEvent(new MouseEvent(type, { bubbles: true, clientX: cx, clientY: cy }));
                });
            });

            let lastPlSig = '';
            let lastArtSrc = '';
            window.__rmsSyncFusionShell = () => {
                const active = document.documentElement?.dataset.rmsUi === 'fusion';
                fusionHost.style.display = active ? 'block' : 'none';
                if (!active) return;

                sidebar.dataset.os = state.platformOs;
                const p = location.pathname;
                searchWrap.classList.toggle('open', p.startsWith('/search'));
                fShadow.querySelectorAll('[data-nav]').forEach((b) => {
                    const n = b.dataset.nav;
                    const on =
                        (n === 'home' && p === '/') ||
                        (n === 'search' && p.startsWith('/search')) ||
                        (n === 'liked' && p === '/collection/tracks') ||
                        (n === 'albums' && p === '/collection/albums') ||
                        (n === 'artists' && p === '/collection/artists') ||
                        (n === 'playlists' && p === '/collection/playlists');
                    b.classList.toggle('active', on);
                });

                // Sync user avatar & handle
                const userEl = document.querySelector('[data-testid="user-widget-link"]');
                if (userEl) {
                    const name = userEl.getAttribute('aria-label') || userEl.getAttribute('title') || 'Account';
                    userName.textContent = name;
                    const avaImg = userEl.querySelector('img');
                    if (avaImg && avaImg.src) {
                        if (userAva.dataset.src !== avaImg.src) {
                            userAva.dataset.src = avaImg.src;
                            userAva.innerHTML = `<img src="${avaImg.src}" alt="" />`;
                        }
                    } else {
                        userAva.textContent = name.slice(0, 1).toUpperCase();
                    }
                } else {
                    userName.textContent = 'Sign In';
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
                            pl.node.click();
                            sidebar.classList.remove('open');
                        });
                        plWrap.appendChild(b);
                    });
                }

                // Sync live Now-Playing widget + MediaSession + Sheet metadata
                const npRoot = document.querySelector('[data-testid="now-playing-widget"], aside[data-testid="now-playing-bar"]');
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

                const progStyle = document.querySelector('[data-testid="playback-progressbar"] [data-testid="progress-bar-indicator"]')?.getAttribute('style') || '';
                const pm = progStyle.match(/--progress-bar-transform:\s*([0-9.]+)%/);
                if (pm) {
                    scrubFill.style.width = `${pm[1]}%`;
                } else {
                    const posT = document.querySelector('[data-testid="playback-position"]')?.textContent || '0:00';
                    const durT = document.querySelector('[data-testid="playback-duration"]')?.textContent || '0:00';
                    const toSec = (s) => s.split(':').reduce((a, v) => a * 60 + (parseInt(v, 10) || 0), 0);
                    const ps = toSec(posT), ds = toSec(durT);
                    scrubFill.style.width = ds > 0 ? `${Math.min(100, (ps / ds) * 100)}%` : '0%';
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
        if (e.ctrlKey && e.shiftKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
            e.preventDefault();
            const delta = e.key === 'ArrowUp' ? 5 : -5;
            window.ipc?.postMessage(`volume_delta:${delta}`);
        } else if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === 'm') {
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
})();
"##;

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
    format!(
        "window.__rmsSync?.({{shield:{shield},blocked:{blocked},volume:{volume},muted:{muted},maximized:{maximized},updateVersion:\"{upd_escaped}\",nativeMixer:{native_mixer},spotdlEnabled:{spotdl_enabled},spotdlAvailable:{spotdl_available},accountTier:\"{tier_escaped}\",redesign:{redesign_enabled},platformOs:\"{platform_os}\"}});"
    )
}

pub fn build_toast_script(message: &str) -> String {
    let escaped = message
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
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
    margin: 0;
    height: 100%;
    background: oklch(0.11 0 0);
    color: oklch(0.96 0 0);
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    display: grid;
    place-items: center;
  }
  .card {
    text-align: center;
    padding: 40px 44px;
    border-radius: 16px;
    background: oklch(0.17 0.005 260);
    box-shadow: 0 0 0 1px rgb(255 255 255 / 0.1);
    max-width: 380px;
  }
  .dot {
    width: 48px;
    height: 48px;
    border-radius: 50%;
    background: #1ed760;
    margin: 0 auto 20px;
    display: grid;
    place-items: center;
    color: #000;
    font-weight: 800;
    font-size: 22px;
  }
  h1 {
    margin: 0 0 8px;
    font-size: 20px;
    font-weight: 700;
  }
  p {
    margin: 0 0 24px;
    font-size: 14px;
    color: oklch(0.72 0 0);
    line-height: 1.5;
  }
  button {
    border: 0;
    border-radius: 999px;
    background: #1ed760;
    color: #000;
    font-weight: 700;
    font-size: 14px;
    padding: 12px 28px;
    cursor: pointer;
    transition: transform 0.12s ease, filter 0.12s ease;
  }
  button:hover { filter: brightness(1.06); transform: scale(1.02); }
  button:active { transform: scale(0.98); }
</style>
</head>
<body>
  <div class="card">
    <div class="dot">!</div>
    <h1>Unable to reach Spotify</h1>
    <p>Check your internet connection and try reconnecting.</p>
    <button onclick="window.ipc.postMessage('retry')">Retry Connection</button>
  </div>
</body>
</html>"#;

fn extract_scheme_and_host(url: &str) -> Option<(&str, &str)> {
    let trimmed = url.trim();
    let (scheme, rest) = trimmed.split_once("://")?;
    let host_port = rest.split(['/', '?', '#']).next()?;
    let host = host_port
        .rsplit_once('@')
        .map(|(_, h)| h)
        .unwrap_or(host_port);
    let host = host.split(':').next()?;
    Some((scheme, host))
}

fn host_matches(host: &str, domain: &str) -> bool {
    let h = host.to_ascii_lowercase();
    let d = domain.to_ascii_lowercase();
    h == d || h.ends_with(&format!(".{d}"))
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
        "appleid.apple.com",
        "facebook.com",
        "challenges.cloudflare.com",
        "recaptcha.net",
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
        assert!(is_allowed_in_app_url("https://accounts.spotify.com/en/login"));
        assert!(is_allowed_in_app_url("https://accounts.google.com/o/oauth2/v2/auth"));
        assert!(is_allowed_in_app_url("https://appleid.apple.com/auth/authorize"));
        assert!(is_allowed_in_app_url("about:blank"));
    }

    #[test]
    fn redirects_external_urls() {
        assert!(!is_allowed_in_app_url("https://www.wikipedia.org/"));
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
    fn builds_cosmetic_and_sync_scripts() {
        let css_script = build_cosmetic_css_script("[data-testid=\"ad\"] { display: none !important; }");
        assert!(css_script.contains("rustmyspotify-cosmetic-css"));
        let sync = build_sync_state_script(true, 12, 80, false, true, Some("0.2.0"), true, true, "premium", true);
        assert!(sync.starts_with("window.__rmsSync?.({shield:true,blocked:12,volume:80,muted:false,maximized:true,updateVersion:\"0.2.0\",nativeMixer:"));
        assert!(sync.contains("spotdlEnabled:true,spotdlAvailable:true,accountTier:\"premium\",redesign:true,platformOs:"));
        assert!(INIT_SCRIPT.contains("data-rms-ui=\"fusion\""));
        assert!(INIT_SCRIPT.contains("layout:toggle"));
    }
}
