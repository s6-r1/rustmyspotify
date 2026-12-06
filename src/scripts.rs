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
        platformOs: detectNavigatorOs()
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
        const adEndpointRe = /\/(ads|ad-logic|gabo-receiver-service|sponsored-content)\b|adeventtracker\.spotify\.com|ads-fa\.spotify\.com/i;
        window.fetch = async function(input, init) {
            const url = typeof input === 'string' ? input : (input && input.url) || '';
            if (state.shield && adEndpointRe.test(url)) {
                window.ipc?.postMessage('ad:skipped');
                return new Response('{}', {
                    status: 200,
                    headers: { 'Content-Type': 'application/json' }
                });
            }
            const resp = await origFetch(input, init);
            if (url.includes('spotify.com') && resp.ok) {
                const ct = resp.headers.get('content-type') || '';
                if (ct.includes('application/json') && /spclient|api\.spotify\.com/i.test(url)) {
                    try {
                        const clone = resp.clone();
                        const text = await clone.text();
                        if (/"product"\s*:\s*"premium"|"catalogue"\s*:\s*"premium"/i.test(text)) {
                            reportAccountTier('premium');
                        } else if (/"product"\s*:\s*"(free|open)"|"catalogue"\s*:\s*"free"/i.test(text)) {
                            reportAccountTier('free');
                        }
                        if (state.shield && (text.includes('"ad_slots"') || text.includes('"ads"'))) {
                            const data = JSON.parse(text);
                            let modified = false;
                            if (Array.isArray(data.ad_slots) && data.ad_slots.length) {
                                data.ad_slots = [];
                                modified = true;
                            }
                            if (Array.isArray(data.ads) && data.ads.length) {
                                data.ads = [];
                                modified = true;
                            }
                            if (modified) {
                                return new Response(JSON.stringify(data), {
                                    status: resp.status,
                                    statusText: resp.statusText,
                                    headers: resp.headers
                                });
                            }
                        }
                    } catch (_) {}
                }
            }
            return resp;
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
            trackedMedia.forEach((el) => {
                if (el.__rmsSavedMute === undefined) {
                    el.__rmsSavedMute = el.muted;
                }
                el.muted = true;
                if (Number.isFinite(el.duration) && el.duration > 0.3 && el.currentTime < el.duration - 0.1) {
                    try { el.currentTime = Math.max(0, el.duration - 0.05); } catch (_) {}
                }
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
                    margin-left: 10px;
                    font-size: 11.5px;
                    font-weight: 600;
                    color: var(--rms-green);
                    opacity: 0;
                    transition: opacity 160ms ease;
                    white-space: nowrap;
                }
                .toast.visible { opacity: 1; }
                .right {
                    display: flex;
                    align-items: center;
                    height: 100%;
                    flex-shrink: 0;
                }
                .tools {
                    display: inline-flex;
                    align-items: center;
                    gap: 4px;
                    padding: 3px;
                    margin-right: 10px;
                    border-radius: 999px;
                    background: var(--rms-pill);
                    box-shadow: 0 0 0 1px var(--rms-border);
                    position: relative;
                }
                .pill {
                    appearance: none;
                    border: 0;
                    background: transparent;
                    color: var(--rms-text);
                    display: inline-flex;
                    align-items: center;
                    gap: 5px;
                    height: 24px;
                    padding: 0 9px;
                    border-radius: 999px;
                    font-size: 11.5px;
                    font-weight: 600;
                    font-variant-numeric: tabular-nums;
                    cursor: pointer;
                    transition: background-color 130ms ease, color 130ms ease, opacity 130ms ease;
                }
                .pill:hover { background: rgb(255 255 255 / 0.09); }
                .pill:active { background: rgb(255 255 255 / 0.14); }
                .pill.off { color: var(--rms-muted); }
                .pill.dim { opacity: 0.50; }
                .pill.disabled-dl {
                    opacity: 0.34;
                    color: var(--rms-muted);
                }
                .pill.active-shield svg { color: var(--rms-green); }
                .pill.ready-dl svg { color: var(--rms-green); }
                .pill.update-pill {
                    display: none;
                    background: rgb(30 215 96 / 0.16);
                    color: var(--rms-green);
                }
                .pill.update-pill.visible { display: inline-flex; }
                .pill.update-pill:hover { background: rgb(30 215 96 / 0.28); }
                .pill svg {
                    width: 13.5px;
                    height: 13.5px;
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
                            <radialGradient id="rms-rust-grad" cx="35%" cy="30%" r="75%">
                                <stop offset="0%" stop-color="#24e066"/>
                                <stop offset="56%" stop-color="#17b850"/>
                                <stop offset="82%" stop-color="#b7410e"/>
                                <stop offset="100%" stop-color="#5a1e08"/>
                            </radialGradient>
                        </defs>
                        <circle cx="12" cy="12" r="11" fill="url(#rms-rust-grad)"/>
                        <path d="M2.5 9.2c1.9-2.8 4.6-4.2 7.1-3.1-2.1 1.4-3.7 3.8-4.7 6.8-.9-.8-1.9-2.1-2.4-3.7z" fill="#b7410e" opacity="0.78"/>
                        <path d="M16.2 18.8c2.2-1.4 3.9-3.7 4.4-6.1-1.8 1.9-3.8 2.9-6.6 3.5.7 1.1 1.3 1.9 2.2 2.6z" fill="#de722b" opacity="0.65"/>
                        <path d="M6.8 9.2c3.5-1.1 7.6-.8 10.6.9M7.6 12.6c2.9-.8 6.2-.6 8.7.8M8.4 15.8c2.3-.6 4.9-.4 6.9.6"
                              stroke="#140d0b" stroke-width="1.85" stroke-linecap="round" fill="none"/>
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
                            <span>Download</span>
                        </button>
                        <button class="pill active-shield" id="shield-btn" title="Brave Ad Shield (click to toggle)">
                            <svg viewBox="0 0 24 24"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
                            <span id="shield-count">0</span>
                        </button>
                        <button class="pill" id="vol-btn" title="App Volume (Ctrl+Shift+Up/Down)">
                            <svg id="vol-icon" viewBox="0 0 24 24"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/></svg>
                            <span id="vol-label">100%</span>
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
        const shieldCount = shadow.getElementById('shield-count');
        const volBtn = shadow.getElementById('vol-btn');
        const volIcon = shadow.getElementById('vol-icon');
        const volLabel = shadow.getElementById('vol-label');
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
            titlebar.dataset.os = state.platformOs;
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

            shieldCount.textContent = String(state.blocked);
            shieldBtn.classList.toggle('active-shield', state.shield);
            shieldBtn.classList.toggle('off', !state.shield);
            shieldBtn.title = state.shield
                ? `Ad Shield On (${state.blocked} blocked) — click to pause`
                : 'Ad Shield Off — click to enable';

            range.value = String(state.volume);
            const pctText = state.muted ? 'Muted' : `${state.volume}%`;
            volLabel.textContent = pctText;
            popPct.textContent = pctText;
            volBtn.classList.toggle('off', state.muted || state.volume === 0);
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
            window.ipc?.postMessage('open:feedback');
        });

        shieldBtn.addEventListener('click', (e) => {
            e.stopPropagation();
            window.ipc?.postMessage('shield:toggle');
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
            if (typeof next.platformOs === 'string' && next.platformOs) state.platformOs = next.platformOs;
            if (typeof next.toast === 'string' && next.toast) showToast(next.toast);
            if (!state.nativeMixer && !inAdBreak) {
                trackedMedia.forEach((el) => {
                    el.volume = Math.max(0, Math.min(1, state.volume / 100));
                    el.muted = state.muted;
                });
            }
            render();
        };

        rootParent.appendChild(host);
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
        });
        observer.observe(document.documentElement, {
            childList: true,
            subtree: true,
            attributes: true,
            attributeFilter: ['aria-label', 'src', 'srcset']
        });
    };

    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', onReady, { once: true });
    } else {
        onReady();
    }
    injectStyle();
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
        "window.__rmsSync?.({{shield:{shield},blocked:{blocked},volume:{volume},muted:{muted},maximized:{maximized},updateVersion:\"{upd_escaped}\",nativeMixer:{native_mixer},spotdlEnabled:{spotdl_enabled},spotdlAvailable:{spotdl_available},accountTier:\"{tier_escaped}\",platformOs:\"{platform_os}\"}});"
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
        let sync = build_sync_state_script(true, 12, 80, false, true, Some("0.2.0"), true, true, "premium");
        assert!(sync.starts_with("window.__rmsSync?.({shield:true,blocked:12,volume:80,muted:false,maximized:true,updateVersion:\"0.2.0\",nativeMixer:"));
        assert!(sync.contains("spotdlEnabled:true,spotdlAvailable:true,accountTier:\"premium\",platformOs:"));
    }
}
