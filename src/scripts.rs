pub const SPOTIFY_URL: &str = "https://open.spotify.com";

pub const JS_PLAY_PAUSE: &str =
    "document.querySelector('[data-testid=\"control-button-playpause\"]')?.click();";
pub const JS_NEXT_TRACK: &str =
    "document.querySelector('[data-testid=\"control-button-skip-forward\"]')?.click();";
pub const JS_PREV_TRACK: &str =
    "document.querySelector('[data-testid=\"control-button-skip-back\"]')?.click();";

/// Standalone 38px native-looking custom top bar for Windows & Linux.
/// Lives in its own bounded child WebView above Spotify's lower child WebView,
/// so Spotify never clips or covers window controls during loading, login, or layout changes.
pub const TITLEBAR_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>RustMySpotify</title>
<style>
  :root {
    --rms-bg: #0c0c0e;
    --rms-text: oklch(0.95 0 0);
    --rms-muted: oklch(0.68 0 0);
    --rms-green: #1ed760;
    --rms-rust: #de722b;
  }
  * { box-sizing: border-box; user-select: none; margin: 0; padding: 0; }
  html, body {
    width: 100%;
    height: 38px;
    overflow: hidden;
    background: var(--rms-bg);
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  }
  .titlebar {
    height: 38px;
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    background: var(--rms-bg);
    border-bottom: 1px solid rgb(255 255 255 / 0.08);
    padding-left: 12px;
    position: relative;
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
  .brand-icon {
    width: 19px;
    height: 19px;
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
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%) scale(0.96);
    padding: 3px 11px;
    border-radius: 999px;
    background: oklch(0.20 0.008 260 / 0.96);
    box-shadow: 0 0 0 1px rgb(255 255 255 / 0.14);
    font-size: 11px;
    font-weight: 600;
    color: var(--rms-green);
    opacity: 0;
    pointer-events: none;
    transition: opacity 150ms ease, transform 150ms ease;
    white-space: nowrap;
    z-index: 10;
  }
  .toast.visible {
    opacity: 1;
    transform: translate(-50%, -50%) scale(1);
  }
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
  }
  .pill {
    position: relative;
    appearance: none;
    border: 0;
    background: rgb(255 255 255 / 0.06);
    box-shadow: 0 0 0 1px rgb(255 255 255 / 0.11);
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
    background: rgb(255 255 255 / 0.13);
    box-shadow: 0 0 0 1px rgb(255 255 255 / 0.22);
  }
  .pill:focus-visible,
  .win-btn:focus-visible {
    outline: 2px solid var(--rms-green);
    outline-offset: -2px;
    background: rgb(255 255 255 / 0.14);
  }
  .pill:active { background: rgb(255 255 255 / 0.18); }
  .pill.off { color: var(--rms-muted); }
  .pill.dim { opacity: 0.50; }
  .pill.disabled-dl {
    opacity: 0.34;
    color: var(--rms-muted);
  }
  .pill.active-shield svg { color: var(--rms-green); }
  .pill.ready-dl svg { color: var(--rms-rust); }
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
  .titlebar[data-os="linux"] .win-btn:hover { background: rgb(255 255 255 / 0.16); }
  .titlebar[data-os="linux"] .win-btn.close:hover { background: #e04f44; }
  @media (max-width: 580px) {
    .app-title { display: none; }
  }
</style>
</head>
<body>
  <div class="titlebar" id="titlebar" data-os="windows">
    <div class="drag-zone" id="drag-zone">
      <svg class="brand-icon" viewBox="0 0 24 24" aria-hidden="true">
        <defs>
          <radialGradient id="bar-rust-grad" cx="34%" cy="28%" r="76%">
            <stop offset="0%" stop-color="#2c2624"/>
            <stop offset="56%" stop-color="#1b1817"/>
            <stop offset="86%" stop-color="#6e3e22"/>
            <stop offset="100%" stop-color="#3a2013"/>
          </radialGradient>
          <linearGradient id="bar-rim-grad" x1="15%" y1="12%" x2="85%" y2="88%">
            <stop offset="0%" stop-color="#d18752" stop-opacity="0.82"/>
            <stop offset="55%" stop-color="#a96136" stop-opacity="0.38"/>
            <stop offset="100%" stop-color="#6e3e22" stop-opacity="0.88"/>
          </linearGradient>
        </defs>
        <circle cx="12" cy="12" r="10.8" fill="url(#bar-rust-grad)" stroke="url(#bar-rim-grad)" stroke-width="0.9"/>
        <path d="M2.6 9.3c1.8-2.7 4.4-4 6.9-3-2 1.3-3.5 3.6-4.5 6.5-.9-.8-1.9-2-2.4-3.5z" fill="#a96136" opacity="0.48"/>
        <path d="M16.1 18.6c2.1-1.3 3.7-3.5 4.2-5.8-1.7 1.8-3.6 2.7-6.3 3.3.7 1 1.3 1.8 2.1 2.5z" fill="#d18752" opacity="0.42"/>
        <path d="M6.8 9.2c3.5-1.1 7.6-.8 10.6.9M7.6 12.6c2.9-.8 6.2-.6 8.7.8M8.4 15.8c2.3-.6 4.9-.4 6.9.6"
              stroke="#ece0d6" stroke-width="1.85" stroke-linecap="round" fill="none"/>
      </svg>
      <span class="app-title" id="app-title">RustMySpotify</span>
    </div>
    <span class="toast" id="toast"></span>
    <div class="right">
      <div class="tools">
        <button class="pill update-pill" id="upd-btn" title="New version downloaded — click to restart &amp; update">
          <svg viewBox="0 0 24 24"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><polyline points="21 3 21 9 15 9"/></svg>
          <span id="upd-label">Update</span>
        </button>
        <button class="pill dim" id="dl-btn" title="Download song / playlist / album with spotdl">
          <svg viewBox="0 0 24 24"><path d="M12 3v12"/><polyline points="7 10 12 15 17 10"/><path d="M5 20h14"/></svg>
        </button>
        <button class="pill active-shield" id="shield-btn" title="Ad Shield On" aria-label="Toggle Brave Ad Shield">
          <svg viewBox="0 0 24 24"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
        </button>
        <button class="pill active-shield" id="layout-btn" title="UI Layout: Fusion" aria-label="Toggle UI Layout">
          <svg viewBox="0 0 24 24"><rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/></svg>
        </button>
        <button class="pill" id="vol-btn" title="App Volume: 100% (Click for mixer &amp; settings, scroll to adjust)" aria-label="App Volume &amp; Settings">
          <svg id="vol-icon" viewBox="0 0 24 24"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/></svg>
        </button>
      </div>
      <div class="divider"></div>
      <div class="win-controls">
        <button class="win-btn" id="min-btn" title="Minimize" aria-label="Minimize">
          <svg viewBox="0 0 12 12"><line x1="1" y1="6" x2="11" y2="6"/></svg>
        </button>
        <button class="win-btn" id="max-btn" title="Maximize" aria-label="Maximize">
          <svg id="max-icon" viewBox="0 0 12 12"><rect x="1.5" y="1.5" width="9" height="9" rx="1"/></svg>
        </button>
        <button class="win-btn close" id="close-btn" title="Close" aria-label="Close">
          <svg viewBox="0 0 12 12"><line x1="2" y1="2" x2="10" y2="10"/><line x1="10" y1="2" x2="2" y2="10"/></svg>
        </button>
      </div>
    </div>
  </div>
<script>
(() => {
  const titlebar = document.getElementById('titlebar');
  const dragZone = document.getElementById('drag-zone');
  const appTitle = document.getElementById('app-title');
  const toast = document.getElementById('toast');
  const updBtn = document.getElementById('upd-btn');
  const updLabel = document.getElementById('upd-label');
  const dlBtn = document.getElementById('dl-btn');
  const shieldBtn = document.getElementById('shield-btn');
  const layoutBtn = document.getElementById('layout-btn');
  const volBtn = document.getElementById('vol-btn');
  const volIcon = document.getElementById('vol-icon');
  const minBtn = document.getElementById('min-btn');
  const maxBtn = document.getElementById('max-btn');
  const maxIcon = document.getElementById('max-icon');
  const closeBtn = document.getElementById('close-btn');

  const st = {
    shield: true,
    blocked: 0,
    volume: 100,
    muted: false,
    maximized: false,
    updateVersion: '',
    spotdlEnabled: true,
    spotdlAvailable: true,
    redesign: true,
    platformOs: navigator.userAgent.toLowerCase().includes('linux') ? 'linux' : 'windows',
    canDownload: false
  };

  let toastTimer = null;
  const showToast = (msg) => {
    toast.textContent = msg;
    toast.classList.add('visible');
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => toast.classList.remove('visible'), 2500);
  };

  const render = () => {
    titlebar.dataset.os = st.platformOs;
    const hasDl = st.spotdlEnabled && st.canDownload;
    dlBtn.classList.toggle('ready-dl', hasDl);
    dlBtn.classList.toggle('dim', st.spotdlEnabled && !hasDl);
    dlBtn.classList.toggle('disabled-dl', !st.spotdlEnabled);
    dlBtn.title = st.spotdlEnabled
      ? (st.spotdlAvailable ? 'Download song / playlist / album with spotdl' : 'spotdl not found in PATH — click to set up or disable')
      : 'Downloads disabled (re-enable in settings)';

    if (st.updateVersion) {
      updBtn.classList.add('visible');
      updLabel.textContent = `Update v${st.updateVersion}`;
    } else {
      updBtn.classList.remove('visible');
    }

    shieldBtn.classList.toggle('active-shield', st.shield);
    shieldBtn.classList.toggle('off', !st.shield);
    shieldBtn.title = st.shield ? `Ad Shield On • ${st.blocked} blocked` : 'Ad Shield Off • Click to enable';

    layoutBtn.classList.toggle('active-shield', st.redesign);
    layoutBtn.classList.toggle('off', !st.redesign);
    layoutBtn.title = st.redesign ? 'UI Layout: Fusion (Click for Classic Spotify)' : 'UI Layout: Classic Spotify (Click for Fusion)';

    volBtn.classList.toggle('off', st.muted || st.volume === 0);
    volBtn.title = `${st.muted ? 'Audio Muted' : `App Volume: ${st.volume}%`} (Click for mixer & settings, scroll to adjust)`;
    volIcon.innerHTML = st.muted || st.volume === 0
      ? '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><line x1="23" y1="9" x2="17" y2="15"/><line x1="17" y1="9" x2="23" y2="15"/>'
      : '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/>';

    maxBtn.title = st.maximized ? 'Restore' : 'Maximize';
    maxIcon.innerHTML = st.maximized
      ? '<rect x="1.5" y="3.5" width="7" height="7" rx="0.8"/><path d="M3.5 3.5V2a.5.5 0 0 1 .5-.5h6a.5.5 0 0 1 .5.5v6a.5.5 0 0 1-.5.5H8.5"/>'
      : '<rect x="1.5" y="1.5" width="9" height="9" rx="1"/>';
  };

  dragZone.addEventListener('mousedown', (e) => {
    if (e.button === 0 && e.detail === 1) window.ipc?.postMessage('win:drag');
  });
  dragZone.addEventListener('dblclick', (e) => {
    if (e.button === 0) window.ipc?.postMessage('win:maximize');
  });
  minBtn.addEventListener('click', () => window.ipc?.postMessage('win:minimize'));
  maxBtn.addEventListener('click', () => window.ipc?.postMessage('win:maximize'));
  closeBtn.addEventListener('click', () => window.ipc?.postMessage('win:close'));
  updBtn.addEventListener('click', (e) => { e.stopPropagation(); window.ipc?.postMessage('update:apply'); });
  dlBtn.addEventListener('click', (e) => { e.stopPropagation(); window.ipc?.postMessage('bar:dl_click'); });
  shieldBtn.addEventListener('click', (e) => { e.stopPropagation(); window.ipc?.postMessage('shield:toggle'); });
  layoutBtn.addEventListener('click', (e) => { e.stopPropagation(); window.ipc?.postMessage('layout:toggle'); });
  volBtn.addEventListener('click', (e) => {
    e.stopPropagation();
    if (e.shiftKey) window.ipc?.postMessage('mute:toggle');
    else window.ipc?.postMessage('bar:toggle_vol');
  });
  volBtn.addEventListener('wheel', (e) => {
    e.preventDefault();
    window.ipc?.postMessage(`volume_delta:${e.deltaY < 0 ? 5 : -5}`);
  }, { passive: false });

  window.__rmsSync = (next) => {
    if (typeof next.shield === 'boolean') st.shield = next.shield;
    if (typeof next.blocked === 'number') st.blocked = next.blocked;
    if (typeof next.volume === 'number') st.volume = next.volume;
    if (typeof next.muted === 'boolean') st.muted = next.muted;
    if (typeof next.maximized === 'boolean') st.maximized = next.maximized;
    if (typeof next.updateVersion === 'string') st.updateVersion = next.updateVersion;
    if (typeof next.spotdlEnabled === 'boolean') st.spotdlEnabled = next.spotdlEnabled;
    if (typeof next.spotdlAvailable === 'boolean') st.spotdlAvailable = next.spotdlAvailable;
    if (typeof next.redesign === 'boolean') st.redesign = next.redesign;
    if (typeof next.platformOs === 'string' && next.platformOs) st.platformOs = next.platformOs;
    if (typeof next.canDownload === 'boolean') st.canDownload = next.canDownload;
    if (typeof next.toast === 'string' && next.toast) showToast(next.toast);
    render();
  };
  window.__rmsBarTitle = (title) => {
    appTitle.textContent = title && title.trim() ? title.trim() : 'RustMySpotify';
  };
  const barButtons = () => [updBtn, dlBtn, shieldBtn, layoutBtn, volBtn, minBtn, maxBtn, closeBtn].filter((el) => {
    const cs = getComputedStyle(el);
    return cs.display !== 'none' && cs.visibility !== 'hidden';
  });
  window.__rmsFocusBar = (atEnd) => {
    const btns = barButtons();
    const target = atEnd ? btns[btns.length - 1] : btns[0];
    target?.focus();
  };
  document.addEventListener('keydown', (e) => {
    const key = e.key;
    const lower = key.toLowerCase();
    const btns = barButtons();
    const idx = btns.indexOf(document.activeElement);
    if (key === 'Tab') {
      if (!e.shiftKey && idx === btns.length - 1) {
        e.preventDefault();
        window.ipc?.postMessage('nav:focus_spotify');
        return;
      }
      if (e.shiftKey && (idx === 0 || idx === -1)) {
        e.preventDefault();
        window.ipc?.postMessage('nav:focus_spotify');
        return;
      }
    } else if (key === 'ArrowRight' || key === 'ArrowLeft' || key === 'Home' || key === 'End') {
      if (idx !== -1 && !e.altKey && !e.ctrlKey && !e.metaKey && !e.shiftKey) {
        e.preventDefault();
        if (key === 'Home') btns[0]?.focus();
        else if (key === 'End') btns[btns.length - 1]?.focus();
        else {
          const next = (idx + (key === 'ArrowRight' ? 1 : -1) + btns.length) % btns.length;
          btns[next]?.focus();
        }
        return;
      }
    } else if (key === 'Escape' || key === 'F6') {
      e.preventDefault();
      window.ipc?.postMessage('nav:focus_spotify');
      return;
    }
    if (e.altKey && (key === 'ArrowLeft' || key === 'ArrowRight')) {
      e.preventDefault();
      window.ipc?.postMessage(key === 'ArrowLeft' ? 'nav:back' : 'nav:forward');
      return;
    }
    if (key === ' ' && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      window.ipc?.postMessage('kbd:play_pause');
    } else if (!e.ctrlKey && !e.metaKey && !e.altKey && lower === 'k') {
      e.preventDefault();
      window.ipc?.postMessage('kbd:play_pause');
    } else if ((!e.ctrlKey && !e.metaKey && !e.altKey && lower === 'n') || ((e.ctrlKey || e.metaKey) && key === 'ArrowRight') || key === '>') {
      e.preventDefault();
      window.ipc?.postMessage('kbd:next');
    } else if ((!e.ctrlKey && !e.metaKey && !e.altKey && lower === 'p') || ((e.ctrlKey || e.metaKey) && key === 'ArrowLeft') || key === '<') {
      e.preventDefault();
      window.ipc?.postMessage('kbd:prev');
    } else if ((!e.ctrlKey && !e.metaKey && !e.altKey && (lower === 'j' || key === '[')) || (e.shiftKey && key === 'ArrowLeft')) {
      e.preventDefault();
      window.ipc?.postMessage('kbd:seek_back');
    } else if ((!e.ctrlKey && !e.metaKey && !e.altKey && (lower === 'l' || key === ']')) || (e.shiftKey && key === 'ArrowRight')) {
      e.preventDefault();
      window.ipc?.postMessage('kbd:seek_fwd');
    } else if (key === '+' || key === '=' || ((e.shiftKey || e.ctrlKey) && key === 'ArrowUp')) {
      e.preventDefault();
      window.ipc?.postMessage('volume_delta:5');
    } else if (key === '-' || key === '_' || ((e.shiftKey || e.ctrlKey) && key === 'ArrowDown')) {
      e.preventDefault();
      window.ipc?.postMessage('volume_delta:-5');
    } else if (lower === 'm' && (!e.altKey)) {
      e.preventDefault();
      window.ipc?.postMessage('mute:toggle');
    } else if ((key === '/' && !e.shiftKey) || ((e.ctrlKey || e.metaKey) && (lower === 'f' || lower === 'k'))) {
      e.preventDefault();
      window.ipc?.postMessage('kbd:search');
    } else if (key === '?' || (e.ctrlKey && key === '/')) {
      e.preventDefault();
      window.ipc?.postMessage('kbd:help');
    } else if (!e.ctrlKey && !e.metaKey && !e.altKey && lower === 'b') {
      e.preventDefault();
      window.ipc?.postMessage('shield:toggle');
    } else if (!e.ctrlKey && !e.metaKey && !e.altKey && lower === 't') {
      e.preventDefault();
      window.ipc?.postMessage('layout:toggle');
    }
  });
  render();
  window.ipc?.postMessage('bar:ready');
})();
</script>
</body>
</html>"##;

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
        html[data-rms-os="macos"]:not([data-rms-ui="fusion"]) body {
            top: 52px !important;
            height: calc(100vh - 52px) !important;
            height: calc(100dvh - 52px) !important;
            max-height: calc(100vh - 52px) !important;
            max-height: calc(100dvh - 52px) !important;
        }
        /* When the top bar runs in its own bounded child WebView (Windows/Linux),
           Spotify's frame fills 100% of the lower frame with zero top offset. */
        html[data-rms-separate-bar="1"] body {
            top: 0 !important;
            height: 100vh !important;
            height: 100dvh !important;
            max-height: 100vh !important;
            max-height: 100dvh !important;
        }
        a[href="/download"],
        a[href^="https://www.spotify.com/download"],
        a[href*="open.spotify.com/download"],
        [data-testid="install-app-button"] {
            display: none !important;
        }
        /* Hide "Explore Premium" / "Upgrade" prompts in Normal & Fusion skins when user is not Premium */
        html:not([data-rms-tier="premium"]) [data-testid="upgrade-button"],
        html:not([data-rms-tier="premium"]) [data-testid="explore-premium-button"],
        html:not([data-rms-tier="premium"]) a[href*="/premium"],
        html:not([data-rms-tier="premium"]) button[aria-label*="Explore Premium" i],
        html:not([data-rms-tier="premium"]) button[title*="Explore Premium" i],
        html:not([data-rms-tier="premium"]) [data-rms-hide-upgrade="1"] {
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
        /* Accessible crisp focus indicators for keyboard-only navigation across Classic & Fusion */
        a:focus-visible,
        button:focus-visible,
        [role="button"]:focus-visible,
        [role="tab"]:focus-visible,
        [role="menuitem"]:focus-visible,
        [tabindex="0"]:focus-visible,
        [data-testid="tracklist-row"]:focus-visible,
        [data-testid="tracklist-row"]:focus-within {
            outline: 2px solid #1ed760 !important;
            outline-offset: 2px !important;
            box-shadow: 0 0 0 4px rgb(30 215 96 / 0.18) !important;
        }
        [data-testid="tracklist-row"]:focus-visible {
            background: rgb(255 255 255 / 0.09) !important;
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
        html[data-rms-ui="fusion"] #main-view + div:not([data-rms-empty-right="1"]) [data-overlayscrollbars-viewport] {
            padding-bottom: 84px !important;
        }

        /* Main Stage fills body cleanly beside 220px body padding */
        html[data-rms-ui="fusion"] #main-view {
            --content-spacing: 24px !important;
            margin-left: 0 !important;
            width: 100% !important;
            max-width: 100% !important;
            height: 100% !important;
            background: #141414 !important;
            background-image: none !important;
            border-radius: 0 !important;
            padding-top: 50px !important;
            box-sizing: border-box !important;
        }
        html[data-rms-ui="fusion"][data-rms-separate-bar="1"] #main-view {
            padding-top: 12px !important;
        }
        html[data-rms-ui="fusion"] #main-view * {
            --content-spacing: 24px !important;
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
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) div[style*="background-color"]:empty:not(button *):not(a *):not([data-testid="background-image"]) {
            background: transparent !important;
            background-color: transparent !important;
            background-image: none !important;
        }
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) div[style*="background-color"]:has(~ main),
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) main ~ div[style*="background-color"]:empty,
        html[data-rms-ui="fusion"] #main-view div:has(main) > div[style*="background-color"]:empty,
        html[data-rms-ui="fusion"] #main-view div:has(> main) > div:first-child:not(:has(button, a, img, h1, h2, section)) {
            display: none !important;
        }
        html[data-rms-ui="fusion"] #main-view main > div[style*="background"]:empty:not(:has([data-testid="artist-page"])),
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

        /* Leave generous scroll clearance under Spotify scroll viewports for floating capsule + inline search */
        html[data-rms-ui="fusion"] #main-view [data-overlayscrollbars-viewport],
        html[data-rms-ui="fusion"] .main-view-container__scroll-node-child,
        html[data-rms-ui="fusion"] [data-testid="lyrics-page"] {
            padding-bottom: 112px !important;
        }
        html[data-rms-ui="fusion"][data-rms-route="search"] #main-view {
            padding-top: 100px !important;
        }
        html[data-rms-ui="fusion"][data-rms-separate-bar="1"][data-rms-route="search"] #main-view {
            padding-top: 68px !important;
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
            margin: 6px 0 12px 40px !important;
        }
        html[data-rms-ui="fusion"] [data-testid="home-page"] > div > div:first-child {
            padding-inline: 24px !important;
        }
        html[data-rms-ui="fusion"] [data-testid="home-page"] > div > div:first-child > *,
        html[data-rms-ui="fusion"] [data-testid="home-page"] [role="list"][aria-label],
        html[data-rms-ui="fusion"] [data-testid="home-page"] [role="list"][aria-label] > div {
            padding-inline: 0 !important;
            margin-inline: 0 !important;
        }
        html[data-rms-ui="fusion"] #main-view [data-testid="search-page"] > div,
        html[data-rms-ui="fusion"] #main-view [data-testid="search-page"] section {
            padding-inline: 24px !important;
            box-sizing: border-box !important;
        }
        html[data-rms-ui="fusion"] #main-view [data-testid="search-page"] > div [data-testid="component-shelf"],
        html[data-rms-ui="fusion"] #main-view [data-testid="search-page"] section section {
            padding-inline: 0 !important;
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
        html[data-rms-ui="fusion"] [data-testid="home-page"] [role="list"] [aria-checked="true"],
        html[data-rms-ui="fusion"] [data-testid="home-page"] [role="list"] [aria-selected="true"],
        html[data-rms-ui="fusion"] [data-testid="home-page"] [role="list"] [aria-pressed="true"],
        html[data-rms-ui="fusion"] [data-testid="home-page"] [role="list"] .encore-inverted-light-set > *,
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
            padding-inline: 0 !important;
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
                padding-inline: 0 !important;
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
        /* Compact Designer Entity Hero: Cover (Left) + Title/Meta (Top Right) + Action Buttons (Bottom Right without clipping cover art) */
        html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) [data-testid="entity-header"] {
            position: relative !important;
            z-index: 1 !important;
            min-height: 196px !important;
            height: auto !important;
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
            html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]) [data-testid="entity-header"] > div:last-child > div:last-child {
                padding-bottom: 0 !important;
            }
            html[data-rms-ui="fusion"] #main-view section:not([data-testid="artist-page"]):has([data-testid="entity-header"]) [data-testid="action-bar-row"] {
                margin: 0 !important;
                padding: 6px 0 8px !important;
            }
        }
        /* Artist page: preserve Spotify's natural overlapping hero rhythm & fade backdrop smoothly to #141414 */
        html[data-rms-ui="fusion"] [data-testid="artist-page"] [data-testid="entity-header"] {
            padding-inline: 24px !important;
        }
        html[data-rms-ui="fusion"] [data-testid="artist-page"] [data-testid="background-image"] {
            border-radius: 0 !important;
            opacity: 0.52 !important;
            filter: saturate(0.82) contrast(1.06) !important;
        }
        html[data-rms-ui="fusion"] [data-testid="artist-page"] div[style*="--background-base"]:not([data-testid="background-image"]) {
            background-color: transparent !important;
        }
        html[data-rms-ui="fusion"] [data-testid="artist-page"] [data-testid="tracklist"] {
            padding-inline: 0 !important;
            margin-inline: 0 !important;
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
        html[data-rms-ui="fusion"] #context-menu ul,
        html[data-rms-ui="fusion"] [role="menu"],
        html[data-rms-ui="fusion"] [data-tippy-root] .tippy-box {
            background: #1c1d22 !important;
            border: 1px solid var(--rms-rule-hi) !important;
            border-radius: 14px !important;
            box-shadow: 0 18px 46px rgb(0 0 0 / 0.64) !important;
        }
        html[data-rms-ui="fusion"] [role="dialog"]:empty,
        html[data-rms-ui="fusion"] [role="dialog"]:not(:has(button, a, input, [role="button"], img, svg)) {
            display: none !important;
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
            html[data-rms-ui="fusion"][data-rms-separate-bar="1"] #main-view {
                padding-top: 44px !important;
            }
            html[data-rms-ui="fusion"][data-rms-route="search"] #main-view {
                padding-top: 96px !important;
            }
            html[data-rms-ui="fusion"][data-rms-separate-bar="1"][data-rms-route="search"] #main-view {
                padding-top: 90px !important;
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
        platformOs: detectNavigatorOs(),
        appVersion: '',
        searchMode: location.pathname.startsWith('/search'),
        libraryView: '',
        lastPathname: location.pathname
    };

    const replaceClassicSpotifyLogo = () => {
        if (!document.documentElement) return;
        const candidates = document.querySelectorAll(
            '#global-nav-bar svg[aria-label="Spotify" i], #global-nav-bar a[href="/"]:not([data-testid="home-button"]) svg, #global-nav-bar [data-testid="spotify-logo"], header svg[aria-label="Spotify" i]'
        );
        for (const node of candidates) {
            if (!node || node.dataset.rmsLogoSwapped === '1') continue;
            if (node.closest('[data-testid="home-button"], [data-testid="search-icon"], [data-testid="browse-button"], #rms-titlebar-host, #rms-fusion-host, #rms-report-host')) continue;
            const oldSvg = node.tagName.toLowerCase() === 'svg' ? node : node.querySelector('svg');
            if (!oldSvg || oldSvg.dataset.rmsLogoSwapped === '1') continue;
            const linkParent = oldSvg.closest('a, [data-testid="spotify-logo"]');
            const rect = oldSvg.getBoundingClientRect();
            const sz = rect.width >= 24 && rect.width <= 44 ? Math.round(rect.width) : 32;
            const customSvg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
            customSvg.setAttribute('viewBox', '0 0 24 24');
            customSvg.setAttribute('width', String(sz));
            customSvg.setAttribute('height', String(sz));
            customSvg.setAttribute('aria-label', 'RustMySpotify');
            customSvg.dataset.rmsLogoSwapped = '1';
            customSvg.style.cssText = 'display:block;flex-shrink:0;';
            customSvg.innerHTML =
                '<defs>' +
                    '<radialGradient id="rms-nav-rust" cx="34%" cy="28%" r="76%">' +
                        '<stop offset="0%" stop-color="#2c2624"/>' +
                        '<stop offset="56%" stop-color="#1b1817"/>' +
                        '<stop offset="86%" stop-color="#6e3e22"/>' +
                        '<stop offset="100%" stop-color="#3a2013"/>' +
                    '</radialGradient>' +
                    '<linearGradient id="rms-nav-rim" x1="15%" y1="12%" x2="85%" y2="88%">' +
                        '<stop offset="0%" stop-color="#d18752" stop-opacity="0.88"/>' +
                        '<stop offset="55%" stop-color="#a96136" stop-opacity="0.44"/>' +
                        '<stop offset="100%" stop-color="#6e3e22" stop-opacity="0.90"/>' +
                    '</linearGradient>' +
                '</defs>' +
                '<circle cx="12" cy="12" r="10.8" fill="url(#rms-nav-rust)" stroke="url(#rms-nav-rim)" stroke-width="0.95"/>' +
                '<path d="M2.6 9.3c1.8-2.7 4.4-4 6.9-3-2 1.3-3.5 3.6-4.5 6.5-.9-.8-1.9-2-2.4-3.5z" fill="#a96136" opacity="0.48"/>' +
                '<path d="M16.1 18.6c2.1-1.3 3.7-3.5 4.2-5.8-1.7 1.8-3.6 2.7-6.3 3.3.7 1 1.3 1.8 2.1 2.5z" fill="#d18752" opacity="0.42"/>' +
                '<path d="M6.8 9.2c3.5-1.1 7.6-.8 10.6.9M7.6 12.6c2.9-.8 6.2-.6 8.7.8M8.4 15.8c2.3-.6 4.9-.4 6.9.6" stroke="#ece0d6" stroke-width="1.85" stroke-linecap="round" fill="none"/>';
            oldSvg.replaceWith(customSvg);
            if (linkParent) {
                linkParent.dataset.rmsLogoSwapped = '1';
                linkParent.setAttribute('aria-label', 'RustMySpotify');
                linkParent.setAttribute('title', 'RustMySpotify');
            }
        }
    };

    let lastCanDl = null;
    const applyUiMode = () => {
        if (!document.documentElement) return;
        document.documentElement.dataset.rmsOs = state.platformOs;
        document.documentElement.dataset.rmsSeparateBar = window.__rmsSeparateBar ? '1' : '0';
        document.documentElement.dataset.rmsTier = state.accountTier || 'unknown';
        const isWebPlayer = location.hostname === 'open.spotify.com';
        const isFusion = Boolean(state.redesign && isWebPlayer);
        document.documentElement.dataset.rmsUi = isFusion ? 'fusion' : 'default';
        if (location.pathname !== state.lastPathname) {
            const wasSearch = state.lastPathname.startsWith('/search');
            state.lastPathname = location.pathname;
            if (location.pathname.startsWith('/search')) {
                state.searchMode = true;
                state.libraryView = '';
            } else if (wasSearch) {
                state.searchMode = false;
            }
        }
        const isSearchRoute = Boolean(state.searchMode || location.pathname.startsWith('/search'));
        document.documentElement.dataset.rmsRoute = isSearchRoute ? 'search' : 'stage';
        if (!isFusion) {
            replaceClassicSpotifyLogo();
        }
        if (isFusion) {
            const rightSidebar = document.querySelector('#main-view + div');
            if (rightSidebar) {
                const isDownloadUpsell = Boolean(rightSidebar.querySelector('a[href*="/download"]'))
                    || /Download Spotify for/i.test(rightSidebar.textContent || '');
                const hasPanel =
                    !isDownloadUpsell &&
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
        }
        if (window.__rmsSeparateBar) {
            const canDl = Boolean(findDownloadableUrl());
            if (canDl !== lastCanDl) {
                lastCanDl = canDl;
                window.ipc?.postMessage(canDl ? 'dl:ready:1' : 'dl:ready:0');
            }
        }
        syncHiddenTabIndex(isFusion);
        syncTracklistFocus();
        window.__rmsSyncFusionShell?.();
    };

    const syncHiddenTabIndex = (isFusion) => {
        const sel = '#Desktop_LeftSidebar_Id, #global-nav-bar, [data-testid="now-playing-bar"]';
        document.querySelectorAll(sel).forEach((root) => {
            const focusables = root.querySelectorAll('a, button, input, select, textarea, [tabindex]');
            focusables.forEach((el) => {
                if (isFusion) {
                    if (!el.hasAttribute('data-rms-prev-tab')) {
                        el.setAttribute('data-rms-prev-tab', el.getAttribute('tabindex') ?? '');
                    }
                    if (el.getAttribute('tabindex') !== '-1') el.setAttribute('tabindex', '-1');
                } else if (el.hasAttribute('data-rms-prev-tab')) {
                    const prev = el.getAttribute('data-rms-prev-tab');
                    el.removeAttribute('data-rms-prev-tab');
                    if (prev === '') el.removeAttribute('tabindex');
                    else el.setAttribute('tabindex', prev);
                }
            });
        });
    };

    const syncTracklistFocus = () => {
        document.querySelectorAll('[data-testid="tracklist-row"]:not([data-rms-kbd-row])').forEach((row) => {
            row.setAttribute('data-rms-kbd-row', '1');
            if (!row.hasAttribute('tabindex')) row.setAttribute('tabindex', '0');
            row.addEventListener('keydown', (e) => {
                if (e.target !== row) return;
                if (e.key === 'Enter') {
                    e.preventDefault();
                    e.stopPropagation();
                    const playBtn = row.querySelector('[data-testid="play-button"], button[aria-label*="Play" i], button');
                    if (playBtn) {
                        playBtn.click();
                    } else {
                        row.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }));
                    }
                }
            });
        });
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
                applyUiMode();
                return;
            }
        }
        const buttons = document.querySelectorAll('header button, header a, nav button, nav a, #global-nav-bar button, #global-nav-bar a');
        for (const el of buttons) {
            if (el.closest('#rms-titlebar-host, #rms-fusion-host, #rms-report-host')) continue;
            const txt = (el.textContent || '').trim();
            if (/^(Explore Premium|Upgrade|Upgrade to Premium)$/i.test(txt)) {
                el.dataset.rmsHideUpgrade = '1';
                if (settledTimer) { clearTimeout(settledTimer); settledTimer = null; }
                reportAccountTier('free');
                applyUiMode();
                return;
            }
        }
        const userWidget = document.querySelector('[data-testid="user-widget-link"]');
        if (userWidget && !reportedTier && !settledTimer) {
            settledTimer = setTimeout(() => {
                settledTimer = null;
                if (!reportedTier) {
                    const stillHasUpgrade = Boolean(
                        document.querySelector('[data-testid="upgrade-button"], [data-testid="explore-premium-button"], [data-rms-hide-upgrade="1"]')
                    );
                    reportAccountTier(stillHasUpgrade ? 'free' : 'premium');
                    applyUiMode();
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
                .titlebar[data-os="macos"][data-fusion="1"] .tools {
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
                    position: fixed;
                    top: 46px;
                    right: 16px;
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
                    pointer-events: auto;
                    z-index: 2147483647;
                }
                :focus-visible {
                    outline: 2px solid var(--rms-green);
                    outline-offset: 2px;
                }
                :host([data-separate-bar="1"]) .titlebar {
                    display: none !important;
                }
                :host([data-separate-bar="1"]) .popover {
                    top: 8px;
                    right: 144px;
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
                <div class="sub" id="pop-ver-lbl">RustMySpotify</div>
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
        const popVerLbl = shadow.getElementById('pop-ver-lbl');

        let toastTimer = null;
        const showToast = (msg) => {
            if (window.__rmsSeparateBar) return;
            toast.textContent = msg;
            toast.classList.add('visible');
            if (toastTimer) clearTimeout(toastTimer);
            toastTimer = setTimeout(() => toast.classList.remove('visible'), 2600);
        };

        const render = () => {
            const isFusion = document.documentElement?.dataset.rmsUi === 'fusion';
            if (window.__rmsSeparateBar) {
                host.setAttribute('data-separate-bar', '1');
                host.style.pointerEvents = 'none';
                host.style.height = '0px';
            } else {
                host.removeAttribute('data-separate-bar');
                host.style.pointerEvents = isFusion ? 'none' : 'auto';
                host.style.height = (!isFusion && state.platformOs === 'macos') ? '52px' : '38px';
            }
            popVerLbl.textContent = state.appVersion ? `RustMySpotify • v${state.appVersion}` : 'RustMySpotify';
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

        const focusPopFirst = () => {
            if (!pop.classList.contains('open')) return;
            setTimeout(() => {
                const target = pop.querySelector('input[type="range"], button:not([style*="display: none"])');
                target?.focus();
            }, 20);
        };
        const closePop = (returnToBar = false) => {
            if (!pop.classList.contains('open')) return false;
            pop.classList.remove('open');
            if (returnToBar) {
                if (window.__rmsSeparateBar) window.ipc?.postMessage('nav:focus_bar');
                else volBtn.focus();
            }
            return true;
        };

        volBtn.addEventListener('click', (e) => {
            e.stopPropagation();
            pop.classList.toggle('open');
            focusPopFirst();
        });

        pop.addEventListener('click', (e) => e.stopPropagation());
        pop.addEventListener('keydown', (e) => {
            if (e.key === 'Escape') {
                e.preventDefault();
                e.stopPropagation();
                closePop(true);
                return;
            }
            if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
                const items = Array.from(pop.querySelectorAll('input, button')).filter((el) => {
                    const cs = getComputedStyle(el);
                    return cs.display !== 'none' && el.offsetParent !== null && !el.disabled;
                });
                const idx = items.indexOf(shadow.activeElement);
                if (idx >= 0) {
                    e.preventDefault();
                    e.stopPropagation();
                    const nextIdx = e.key === 'ArrowDown'
                        ? (idx + 1) % items.length
                        : (idx - 1 + items.length) % items.length;
                    items[nextIdx]?.focus();
                }
            }
        });
        document.addEventListener('click', () => pop.classList.remove('open'));

        window.__rmsToggleBarPopover = () => {
            pop.classList.toggle('open');
            focusPopFirst();
        };
        window.__rmsCloseBarPopover = () => closePop(false);
        window.__rmsTriggerBarDownload = () => {
            if (!state.spotdlEnabled) {
                pop.classList.add('open');
                window.ipc?.postMessage('toast:Downloads disabled — re-enable in menu');
                return;
            }
            const target = findDownloadableUrl();
            if (!target) {
                window.ipc?.postMessage('toast:Open a song, playlist, or album first');
                return;
            }
            if (!state.spotdlAvailable) {
                pop.classList.add('open');
                spotdlSetupCard.classList.add('open');
                return;
            }
            window.ipc?.postMessage(`spotdl:${target}`);
        };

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
            if (typeof next.appVersion === 'string' && next.appVersion) state.appVersion = next.appVersion;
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
                    :focus-visible { outline: 2px solid var(--f-green); outline-offset: 2px; }
                    .nav-item:focus-visible, .p-btn:focus-visible, .lib-card:focus-visible, .set-btn:focus-visible, .np-action-btn:focus-visible {
                        outline: none;
                        box-shadow: 0 0 0 2px var(--f-green);
                    }
                    .lcd-scrub:focus-visible { outline: 2px solid var(--f-green); outline-offset: 3px; border-radius: 4px; }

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
                        height: 52px;
                        padding-left: 96px;
                    }
                    .sidebar[data-os="macos"] .side-logo,
                    .sidebar[data-os="macos"] .side-brand {
                        display: none;
                    }
                    .sidebar[data-separate-bar="1"] .side-drag {
                        display: none;
                    }
                    .sidebar[data-separate-bar="1"] .side-scroll {
                        padding-top: 14px;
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
                        margin-bottom: 2px;
                        pointer-events: auto;
                        transform: translateY(0);
                    }
                    .sidebar[data-os="macos"] .side-actions,
                    .sidebar:not([data-os="macos"]) .side-settings-btn {
                        display: none;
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
                        stroke-linecap: round;
                        stroke-linejoin: round;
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
                    :host([data-separate-bar="1"]) .search-wrap {
                        top: 14px;
                    }
                    .search-wrap:focus-within {
                        border-color: var(--f-green);
                        box-shadow: 0 0 0 2px rgb(30 215 96 / 0.22), 0 6px 20px rgb(0 0 0 / 0.36);
                    }
                    .search-wrap.open { display: flex; }

                    /* Fusion Library Browser View (Artists / Albums / Playlists) */
                    .lib-view {
                        display: none;
                        position: fixed;
                        top: 0;
                        left: 220px;
                        right: 0;
                        bottom: 0;
                        background: #141414;
                        padding: 20px 24px 116px;
                        overflow-y: auto;
                        pointer-events: auto;
                        z-index: 2;
                        box-sizing: border-box;
                    }
                    :host(:not([data-separate-bar="1"])) .lib-view {
                        padding-top: 52px;
                    }
                    .lib-view.open { display: block; }
                    .lib-head {
                        display: flex;
                        align-items: center;
                        justify-content: space-between;
                        gap: 16px;
                        flex-wrap: wrap;
                        margin-bottom: 18px;
                    }
                    .lib-title {
                        font-size: 28px;
                        font-weight: 800;
                        letter-spacing: -0.03em;
                        line-height: 1.12;
                        color: #ffffff;
                        margin: 0;
                    }
                    .lib-filter-box {
                        display: flex;
                        align-items: center;
                        gap: 8px;
                        height: 36px;
                        width: min(260px, 100%);
                        padding: 0 12px;
                        border-radius: 10px;
                        background: #1f2025;
                        border: 1px solid rgb(255 255 255 / 0.12);
                    }
                    .lib-filter-box:focus-within {
                        border-color: var(--f-green);
                    }
                    .lib-filter-box svg {
                        width: 14px;
                        height: 14px;
                        stroke: var(--f-mute);
                        fill: none;
                        stroke-width: 2;
                        flex-shrink: 0;
                    }
                    .search-wrap input::-webkit-search-cancel-button,
                    .lib-filter-box input::-webkit-search-cancel-button {
                        -webkit-appearance: none;
                        appearance: none;
                        display: none;
                    }
                    .lib-filter-box input {
                        flex: 1;
                        min-width: 0;
                        background: transparent;
                        border: 0;
                        outline: none;
                        color: var(--f-ink);
                        font: inherit;
                        font-size: 13px;
                    }
                    .lib-grid {
                        display: grid;
                        grid-template-columns: repeat(auto-fill, minmax(168px, 1fr));
                        gap: 16px;
                    }
                    .lib-card {
                        display: flex;
                        flex-direction: column;
                        gap: 10px;
                        padding: 12px;
                        border-radius: 14px;
                        background: #1b1b1f;
                        border: 1px solid var(--f-rule);
                        text-align: left;
                        transition: background-color 140ms ease, border-color 140ms ease, transform 140ms ease;
                    }
                    .lib-card:hover {
                        background: #232329;
                        border-color: var(--f-rule-hi);
                        transform: translateY(-1px);
                    }
                    .lib-card-art {
                        width: 100%;
                        aspect-ratio: 1 / 1;
                        border-radius: 10px;
                        background: #25252b;
                        overflow: hidden;
                        display: grid;
                        place-items: center;
                        color: var(--f-mute);
                    }
                    .lib-view[data-kind="artists"] .lib-card-art {
                        border-radius: 50%;
                    }
                    .lib-card-art img {
                        width: 100%;
                        height: 100%;
                        object-fit: cover;
                        display: block;
                    }
                    .lib-card-title {
                        font-size: 13.5px;
                        font-weight: 700;
                        color: var(--f-ink);
                        white-space: nowrap;
                        overflow: hidden;
                        text-overflow: ellipsis;
                    }
                    .lib-card-sub {
                        font-size: 11.5px;
                        color: var(--f-mute);
                        white-space: nowrap;
                        overflow: hidden;
                        text-overflow: ellipsis;
                    }
                    .lib-empty {
                        padding: 40px 24px;
                        border-radius: 14px;
                        background: #1a1a1e;
                        border: 1px solid var(--f-rule);
                        text-align: center;
                        color: var(--f-dim);
                        font-size: 13.5px;
                    }
                    .lib-empty button {
                        margin-top: 14px;
                        padding: 8px 18px;
                        border-radius: 999px;
                        background: var(--f-green);
                        color: #111;
                        font-weight: 700;
                        font-size: 12.5px;
                    }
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
                        left: calc(220px + (100vw - 220px - var(--f-right-w, 0px)) / 2);
                        transform: translateX(-50%);
                        width: min(688px, calc(100vw - 252px - var(--f-right-w, 0px)));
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
                        height: 4px;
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
                        :host([data-separate-bar="1"]) .search-wrap {
                            top: 44px;
                        }
                        .lib-view {
                            left: 0;
                            padding-top: 52px;
                        }
                        :host([data-separate-bar="1"]) .lib-view {
                            padding-top: 48px;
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
                            <button class="set-btn" id="f-set-spotdl-tog">
                                <span>spotdl Downloads</span>
                                <span id="f-set-spotdl-lbl">Enabled</span>
                            </button>
                            <div class="set-btn-group">
                                <button class="set-btn" id="f-bug-btn" title="Report a Bug with Optional Screenshot"><span>Report Bug</span></button>
                                <button class="set-btn" id="f-fb-btn" title="Send Feature Request or Feedback"><span>Feedback</span></button>
                            </div>
                            <div class="set-sub" id="f-set-ver-lbl">RustMySpotify</div>
                        </div>

                        <div class="side-actions">
                            <button class="side-mini-btn" id="f-hover-bug-btn" title="Report a Bug with Optional Screenshot">
                                <svg viewBox="0 0 24 24"><path d="m8 2 1.88 1.88M14.12 3.88 16 2M9 7.13v-1a3 3 0 1 1 6 0v1"/><path d="M12 20c-3.3 0-6-2.7-6-6v-3a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v3c0 3.3-2.7 6-6 6"/><path d="M12 20v-9M6.53 9C4.6 8.8 3 7.1 3 5M6 13H2M3 21c0-2.1 1.7-3.9 3.8-4M20.97 5c0 2.1-1.6 3.8-3.5 4M22 13h-4M17.2 17c2.1.1 3.8 1.9 3.8 4"/></svg>
                                <span>Bug</span>
                            </button>
                            <button class="side-mini-btn" id="f-hover-fb-btn" title="Send Feature Request or Feedback">
                                <svg viewBox="0 0 24 24"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>
                                <span>Feedback</span>
                            </button>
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

                <div class="lib-view" id="f-lib-view" data-kind="artists">
                    <div class="lib-head">
                        <h1 class="lib-title" id="f-lib-title">Your Artists</h1>
                        <div class="lib-filter-box">
                            <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><line x1="20" y1="20" x2="16.2" y2="16.2"/></svg>
                            <input id="f-lib-filter" type="search" placeholder="Filter library..." autocomplete="off" spellcheck="false" />
                        </div>
                    </div>
                    <div class="lib-grid" id="f-lib-grid"></div>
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
                        <div class="lcd-scrub" id="f-scrub" title="Seek" tabindex="0" role="slider" aria-label="Track progress" aria-valuemin="0" aria-valuemax="100" aria-valuenow="0">
                            <div class="lcd-track">
                                <div class="lcd-fill" id="f-fill"></div>
                            </div>
                        </div>
                    </div>

                    <div class="p-right">
                        <button class="p-btn hide-mini" id="f-lyr-btn" title="Synced Lyrics">
                            <svg viewBox="0 0 24 24"><path d="M12 1a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V4a3 3 0 0 0-3-3z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2"/></svg>
                        </button>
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
            const setSpotdlTog = fShadow.getElementById('f-set-spotdl-tog');
            const setSpotdlLbl = fShadow.getElementById('f-set-spotdl-lbl');
            const bugBtn = fShadow.getElementById('f-bug-btn');
            const fbBtn = fShadow.getElementById('f-fb-btn');
            const hoverBugBtn = fShadow.getElementById('f-hover-bug-btn');
            const hoverFbBtn = fShadow.getElementById('f-hover-fb-btn');
            const setVerLbl = fShadow.getElementById('f-set-ver-lbl');
            const userBtn = fShadow.getElementById('f-user-btn');
            const userAva = fShadow.getElementById('f-user-ava');
            const userName = fShadow.getElementById('f-user-name');
            const classicBtn = fShadow.getElementById('f-classic-btn');
            const searchWrap = fShadow.getElementById('f-search-wrap');
            const searchInput = fShadow.getElementById('f-search-input');
            const searchClear = fShadow.getElementById('f-search-clear');
            const libView = fShadow.getElementById('f-lib-view');
            const libTitle = fShadow.getElementById('f-lib-title');
            const libFilter = fShadow.getElementById('f-lib-filter');
            const libGrid = fShadow.getElementById('f-lib-grid');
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
            const lcdTime = fShadow.getElementById('f-lcd-time');
            const scrubBar = fShadow.getElementById('f-scrub');
            const scrubFill = fShadow.getElementById('f-fill');
            const lyrBtn = fShadow.getElementById('f-lyr-btn');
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
                state.libraryView = '';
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
                const els = Array.from(document.querySelectorAll('#Desktop_LeftSidebar_Id [role="listitem"], #Desktop_LeftSidebar_Id [role="row"], #Desktop_LeftSidebar_Id li, #Desktop_LeftSidebar_Id a'));
                for (const el of els) {
                    const txt = (el.textContent || '').trim();
                    if (regex.test(txt)) {
                        const target = el.querySelector('a, [role="button"], button') || el;
                        target.click();
                        return true;
                    }
                }
                return false;
            };

            const clickLeftSidebarFilterChip = (chipLabel) => {
                const chips = Array.from(document.querySelectorAll(
                    '#Desktop_LeftSidebar_Id button[role="checkbox"], #Desktop_LeftSidebar_Id button[role="tab"], #Desktop_LeftSidebar_Id [role="list"] button, #Desktop_LeftSidebar_Id header button'
                ));
                for (const ch of chips) {
                    const txt = (ch.textContent || '').trim().toLowerCase();
                    if (txt === chipLabel.toLowerCase()) {
                        const pressed = ch.getAttribute('aria-checked') === 'true' || ch.getAttribute('aria-selected') === 'true' || ch.getAttribute('aria-pressed') === 'true';
                        if (!pressed) ch.click();
                        return true;
                    }
                }
                return false;
            };

            const libCache = { artists: [], albums: [], playlists: [] };
            let cachedRecentSectionPath = '';

            const scrapeLeftLibraryItems = () => {
                const nodes = Array.from(document.querySelectorAll(
                    '#Desktop_LeftSidebar_Id [role="listitem"], #Desktop_LeftSidebar_Id [role="row"], #Desktop_LeftSidebar_Id li, #Desktop_LeftSidebar_Id a[href*="/playlist/"], #Desktop_LeftSidebar_Id a[href*="/artist/"], #Desktop_LeftSidebar_Id a[href*="/album/"]'
                ));
                const next = { artists: [], albums: [], playlists: [] };
                const seen = { artists: new Set(), albums: new Set(), playlists: new Set() };
                for (const node of nodes) {
                    if (node.closest('header')) continue;
                    const labelEl = node.querySelector('a[href], [data-testid="rootlist-item"], [role="button"], button') || node;
                    const hrefAttr = labelEl.getAttribute?.('href') || node.getAttribute?.('href') || '';
                    const lines = (node.innerText || '').split('\n').map((s) => s.trim()).filter(Boolean);
                    if (!lines.length) continue;
                    const title = lines[0];
                    const sub = lines.slice(1).join(' • ');
                    const subLow = sub.toLowerCase();
                    if (/^(Liked Songs|Your Episodes|Create playlist|Artists|Albums|Playlists|Podcasts|Recents|Your Library)$/i.test(title) && !hrefAttr.includes('/playlist/') && !hrefAttr.includes('/artist/') && !hrefAttr.includes('/album/')) continue;
                    let kind = '';
                    if (hrefAttr.includes('/artist/') || /\bartist\b/i.test(subLow)) kind = 'artists';
                    else if (hrefAttr.includes('/album/') || /\balbum\b|\bsingle\b|\bep\b/i.test(subLow)) kind = 'albums';
                    else if (hrefAttr.includes('/playlist/') || /\bplaylist\b/i.test(subLow) || !subLow) kind = 'playlists';
                    if (!kind || seen[kind].has(title)) continue;
                    seen[kind].add(title);
                    const imgEl = node.querySelector('img');
                    const artUrl = imgEl ? (imgEl.currentSrc || imgEl.getAttribute('src') || '') : '';
                    next[kind].push({ title, sub: sub || (kind === 'artists' ? 'Artist' : kind === 'albums' ? 'Album' : 'Playlist'), artUrl, href: hrefAttr, node: labelEl });
                }
                if (next.artists.length) libCache.artists = next.artists;
                if (next.albums.length) libCache.albums = next.albums;
                if (next.playlists.length) libCache.playlists = next.playlists;
                return next;
            };

            const renderLibraryView = () => {
                const kind = state.libraryView;
                const active = Boolean(kind && document.documentElement?.dataset.rmsUi === 'fusion');
                libView.classList.toggle('open', active);
                if (!active) return;
                libView.dataset.kind = kind;
                libTitle.textContent = kind === 'artists' ? 'Your Artists' : kind === 'albums' ? 'Your Albums' : 'Your Playlists';
                scrapeLeftLibraryItems();
                const items = (libCache[kind] || []).filter((it) => {
                    const q = (libFilter.value || '').trim().toLowerCase();
                    return !q || it.title.toLowerCase().includes(q) || it.sub.toLowerCase().includes(q);
                });
                libGrid.innerHTML = '';
                if (!items.length) {
                    const empty = document.createElement('div');
                    empty.className = 'lib-empty';
                    empty.innerHTML = `<div>No saved ${kind} found in your Spotify Library sidebar yet.</div>`;
                    const goBtn = document.createElement('button');
                    goBtn.textContent = kind === 'artists' ? 'Search Artists on Spotify' : `Search ${kind}`;
                    goBtn.addEventListener('click', () => {
                        state.libraryView = '';
                        activateNativeSearch();
                    });
                    empty.appendChild(goBtn);
                    libGrid.appendChild(empty);
                    return;
                }
                for (const item of items) {
                    const card = document.createElement('button');
                    card.className = 'lib-card';
                    const art = document.createElement('div');
                    art.className = 'lib-card-art';
                    if (item.artUrl) {
                        const img = document.createElement('img');
                        img.src = item.artUrl;
                        img.alt = '';
                        art.appendChild(img);
                    } else {
                        art.innerHTML = '<svg width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>';
                    }
                    const ttl = document.createElement('div');
                    ttl.className = 'lib-card-title';
                    ttl.textContent = item.title;
                    const sb = document.createElement('div');
                    sb.className = 'lib-card-sub';
                    sb.textContent = item.sub;
                    card.appendChild(art);
                    card.appendChild(ttl);
                    card.appendChild(sb);
                    card.addEventListener('click', () => {
                        state.libraryView = '';
                        state.searchMode = false;
                        libView.classList.remove('open');
                        if (item.href && /^\/(artist|album|playlist)\//.test(item.href)) {
                            spaNavigate(item.href);
                        } else if (item.node && document.contains(item.node)) {
                            item.node.click();
                            setTimeout(() => window.__rmsSyncFusionShell?.(), 80);
                        } else if (!findLibraryItemClick(new RegExp(`^${item.title.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}`, 'i'))) {
                            activateNativeSearch();
                        }
                    });
                    libGrid.appendChild(card);
                }
            };

            const openLibraryCategory = (kind) => {
                state.searchMode = false;
                state.libraryView = kind;
                libFilter.value = '';
                sidebar.classList.remove('open');
                clickLeftSidebarFilterChip(kind);
                applyUiMode();
                renderLibraryView();
                [120, 350, 750].forEach((ms) => setTimeout(() => {
                    if (state.libraryView === kind) renderLibraryView();
                }, ms));
            };

            let searchTypingUntil = 0;
            const isolateShadowInputKeys = (inputEl, onEnter, onEscape) => {
                ['keydown', 'keyup', 'keypress', 'beforeinput', 'input'].forEach((evName) => {
                    inputEl.addEventListener(evName, (e) => {
                        if (evName === 'keydown' && (e.ctrlKey || e.metaKey) && ['f', 'k', 'q'].includes(e.key.toLowerCase())) {
                            return;
                        }
                        e.stopPropagation();
                        if (inputEl === searchInput && (evName === 'keydown' || evName === 'input')) {
                            searchTypingUntil = Date.now() + 1200;
                        }
                    });
                });
                if (onEnter || onEscape) {
                    inputEl.addEventListener('keydown', (e) => {
                        if (e.key === 'Enter' && onEnter) {
                            e.preventDefault();
                            onEnter();
                        } else if (e.key === 'Escape' && onEscape) {
                            onEscape();
                        }
                    });
                }
            };

            document.addEventListener('focusin', (e) => {
                if (Date.now() < searchTypingUntil && state.searchMode && document.documentElement?.dataset.rmsUi === 'fusion') {
                    if (e.target !== fusionHost && e.target !== searchInput) {
                        setTimeout(() => {
                            if (state.searchMode && Date.now() < searchTypingUntil) {
                                searchInput.focus({ preventScroll: true });
                            }
                        }, 0);
                    }
                }
            }, true);

            const runSpotifySearch = (rawQuery) => {
                const q = (rawQuery || '').trim();
                searchClear.classList.toggle('visible', q.length > 0);
                searchTypingUntil = Date.now() + 1400;
                const liveInput = document.querySelector(
                    '#global-nav-bar [data-testid="search-input"], [data-testid="search-input"], input[type="search"]'
                );
                if (liveInput) {
                    const prev = liveInput.value;
                    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')?.set;
                    if (setter) setter.call(liveInput, rawQuery);
                    else liveInput.value = rawQuery;
                    liveInput._valueTracker?.setValue(prev);
                    liveInput.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText', data: rawQuery }));
                    liveInput.dispatchEvent(new Event('change', { bubbles: true }));
                }
                const targetPath = q ? `/search/${encodeURIComponent(q)}` : '/search';
                if (location.pathname !== targetPath) {
                    window.history.pushState({}, '', targetPath);
                    window.dispatchEvent(new PopStateEvent('popstate'));
                    [0, 30, 80, 180].forEach((ms) => setTimeout(() => {
                        if (state.searchMode && Date.now() < searchTypingUntil && fShadow.activeElement !== searchInput) {
                            searchInput.focus({ preventScroll: true });
                            const len = searchInput.value.length;
                            try { searchInput.setSelectionRange(len, len); } catch (_) {}
                        }
                    }, ms));
                }
            };

            let preSearchPath = '/';
            let searchDebounce = null;
            searchInput.addEventListener('input', () => {
                const val = searchInput.value;
                searchClear.classList.toggle('visible', val.trim().length > 0);
                if (searchDebounce) clearTimeout(searchDebounce);
                searchDebounce = setTimeout(() => runSpotifySearch(val), 220);
            });
            searchInput.addEventListener('keydown', (e) => {
                if (e.key === 'ArrowDown') {
                    e.preventDefault();
                    e.stopPropagation();
                    searchTypingUntil = 0;
                    searchInput.blur();
                    window.__rmsFocusRegion?.('main');
                }
            });
            isolateShadowInputKeys(
                searchInput,
                () => {
                    if (searchDebounce) clearTimeout(searchDebounce);
                    runSpotifySearch(searchInput.value);
                    searchTypingUntil = 0;
                    setTimeout(() => {
                        searchInput.blur();
                        window.__rmsFocusRegion?.('main');
                    }, 120);
                },
                () => {
                    window.__rmsExitSearch?.();
                    window.__rmsFocusRegion?.('main');
                }
            );
            isolateShadowInputKeys(libFilter, null, () => {
                libFilter.value = '';
                renderLibraryView();
            });
            libFilter.addEventListener('input', () => renderLibraryView());
            searchClear.addEventListener('click', () => {
                searchInput.value = '';
                runSpotifySearch('');
                searchInput.focus();
            });

            const activateNativeSearch = () => {
                if (!location.pathname.startsWith('/search')) {
                    preSearchPath = location.pathname || '/';
                }
                state.libraryView = '';
                state.searchMode = true;
                sidebar.classList.remove('open');
                applyUiMode();
                if (!location.pathname.startsWith('/search')) {
                    window.history.pushState({}, '', '/search');
                    window.dispatchEvent(new PopStateEvent('popstate'));
                }
                searchTypingUntil = Date.now() + 900;
                setTimeout(() => {
                    searchInput.focus();
                    const len = searchInput.value.length;
                    try { searchInput.setSelectionRange(len, len); } catch (_) {}
                }, 40);
            };
            window.__rmsExitSearch = () => {
                searchTypingUntil = 0;
                if (searchDebounce) clearTimeout(searchDebounce);
                try { searchInput.blur(); } catch (_) {}
                state.searchMode = false;
                state.libraryView = '';
                if (location.pathname.startsWith('/search')) {
                    spaNavigate(preSearchPath && !preSearchPath.startsWith('/search') ? preSearchPath : '/');
                } else {
                    applyUiMode();
                }
            };
            const openNativeSearch = () => {
                if (document.documentElement?.dataset.rmsUi === 'fusion') {
                    activateNativeSearch();
                    return;
                }
                const clInput = document.querySelector('[data-testid="search-input"], input[type="search"], header input[placeholder*="Search" i]');
                if (clInput) {
                    clInput.focus();
                    clInput.select?.();
                    return;
                }
                const searchLink = document.querySelector('a[href="/search"], button[aria-label="Search"]');
                if (searchLink) {
                    searchLink.click();
                } else {
                    spaNavigate('/search');
                }
                setTimeout(() => {
                    const inp = document.querySelector('[data-testid="search-input"], input[type="search"]');
                    inp?.focus();
                }, 140);
            };
            window.__rmsOpenSearch = openNativeSearch;

            const navigateByName = (nav) => {
                const isFusion = document.documentElement?.dataset.rmsUi === 'fusion';
                if (nav === 'search') {
                    openNativeSearch();
                    return;
                }
                if (isFusion && (nav === 'artists' || nav === 'albums' || nav === 'playlists')) {
                    openLibraryCategory(nav);
                    return;
                }
                state.searchMode = false;
                state.libraryView = '';
                applyUiMode();
                if (nav === 'home') spaNavigate('/', '[data-testid="home-button"], a[href="/"]');
                else if (nav === 'new') spaNavigate('/genre/0JQ5DAqbMKFz6FAsUtgAab');
                else if (nav === 'artists') {
                    clickLeftSidebarFilterChip('artists');
                    findLibraryItemClick(/artists/i);
                } else if (nav === 'albums') {
                    clickLeftSidebarFilterChip('albums');
                    findLibraryItemClick(/albums/i);
                } else if (nav === 'playlists') {
                    clickLeftSidebarFilterChip('playlists');
                } else if (nav === 'recent') {
                    const jumpLink = Array.from(document.querySelectorAll('a[data-testid="see-all-link"], a[href*="/section/"]')).find((a) => /jump back|recently/i.test(a.closest('section')?.textContent || ''));
                    if (jumpLink) {
                        const href = jumpLink.getAttribute('href');
                        if (href) cachedRecentSectionPath = href;
                        jumpLink.click();
                        sidebar.classList.remove('open');
                    } else if (cachedRecentSectionPath) {
                        spaNavigate(cachedRecentSectionPath);
                    } else {
                        spaNavigate('/', '[data-testid="home-button"], a[href="/"]');
                        setTimeout(() => {
                            const delayed = Array.from(document.querySelectorAll('a[data-testid="see-all-link"], a[href*="/section/"]')).find((a) => /jump back|recently/i.test(a.closest('section')?.textContent || ''));
                            if (delayed) {
                                const href = delayed.getAttribute('href');
                                if (href) cachedRecentSectionPath = href;
                                delayed.click();
                            } else {
                                const sec = Array.from(document.querySelectorAll('section')).find((s) => /jump back|recently/i.test(s.textContent || ''));
                                sec?.scrollIntoView({ behavior: 'smooth', block: 'start' });
                            }
                        }, 320);
                    }
                } else if (nav === 'liked') {
                    if (!findLibraryItemClick(/^Liked Songs/i)) spaNavigate('/collection/tracks', 'a[href="/collection/tracks"]');
                } else if (nav === 'madeforyou') {
                    const mfy = Array.from(document.querySelectorAll('a[data-testid="see-all-link"], a[href*="/section/"]')).find((a) => /made for you/i.test(a.closest('section')?.textContent || ''));
                    if (mfy) { mfy.click(); sidebar.classList.remove('open'); }
                    else spaNavigate('/genre/0JQ5DAt0tbjZptfcdMSKl3');
                }
            };
            window.__rmsNavAction = navigateByName;

            fShadow.querySelectorAll('[data-nav]').forEach((btn) => {
                btn.addEventListener('click', () => navigateByName(btn.dataset.nav));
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
                    const open = fVolPop.classList.toggle('open');
                    if (open) setTimeout(() => fVolRange.focus(), 20);
                }
            });
            fVolPop.addEventListener('click', (e) => e.stopPropagation());
            settingsPop.addEventListener('click', (e) => e.stopPropagation());
            settingsBtn.addEventListener('click', (e) => {
                e.stopPropagation();
                fVolPop.classList.remove('open');
                if (state.platformOs === 'macos') {
                    settingsPop.classList.remove('open');
                    settingsBtn.classList.remove('open');
                    window.ipc?.postMessage('ui:toggle_settings');
                    return;
                }
                const open = settingsPop.classList.toggle('open');
                settingsBtn.classList.toggle('open', open);
                if (open) {
                    setTimeout(() => {
                        const first = Array.from(settingsPop.querySelectorAll('button, input')).find((el) => el.offsetParent !== null && !el.disabled);
                        first?.focus();
                    }, 20);
                }
            });
            document.addEventListener('pointerdown', () => {
                if (state.platformOs === 'macos') {
                    window.ipc?.postMessage('ui:dismiss_popovers');
                }
            }, { passive: true });
            document.addEventListener('click', () => {
                fVolPop.classList.remove('open');
                settingsPop.classList.remove('open');
                settingsBtn.classList.remove('open');
                npSheet.classList.remove('open');
            });

            setUpdBtn.addEventListener('click', () => window.ipc?.postMessage('update:apply'));
            setShieldBtn.addEventListener('click', () => window.ipc?.postMessage('shield:toggle'));
            setLayoutBtn.addEventListener('click', () => {
                settingsPop.classList.remove('open');
                settingsBtn.classList.remove('open');
                window.ipc?.postMessage('layout:toggle');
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
            hoverBugBtn?.addEventListener('click', () => window.__rmsOpenReportModal?.('bug'));
            hoverFbBtn?.addEventListener('click', () => window.__rmsOpenReportModal?.('feature'));
            lcdBtn.addEventListener('click', (e) => {
                e.stopPropagation();
                if (e.target.closest('#f-scrub')) return;
                const open = npSheet.classList.toggle('open');
                if (open) setTimeout(() => sheetQueue.focus(), 20);
            });
            lcdBtn.addEventListener('keydown', (e) => {
                if (e.target !== lcdBtn) return;
                if (e.key === 'Enter') {
                    e.preventDefault();
                    e.stopPropagation();
                    const open = npSheet.classList.toggle('open');
                    if (open) setTimeout(() => sheetQueue.focus(), 20);
                }
            });
            npSheet.addEventListener('click', (e) => e.stopPropagation());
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
            sheetNpv.addEventListener('click', () => {
                npSheet.classList.remove('open');
                triggerControl(['[data-testid="control-button-npv"]', 'button[aria-label*="Now Playing" i]']);
            });
            lyrBtn.addEventListener('click', toggleLyricsView);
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
            scrubBar.addEventListener('keydown', (e) => {
                if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') {
                    e.preventDefault(); e.stopPropagation();
                    window.__rmsSeekDelta?.(-5);
                } else if (e.key === 'ArrowRight' || e.key === 'ArrowUp') {
                    e.preventDefault(); e.stopPropagation();
                    window.__rmsSeekDelta?.(5);
                } else if (e.key === 'PageDown') {
                    e.preventDefault(); e.stopPropagation();
                    window.__rmsSeekDelta?.(-15);
                } else if (e.key === 'PageUp') {
                    e.preventDefault(); e.stopPropagation();
                    window.__rmsSeekDelta?.(15);
                } else if (e.key === 'Home') {
                    e.preventDefault(); e.stopPropagation();
                    seekToRatio(0);
                } else if (e.key === 'End') {
                    e.preventDefault(); e.stopPropagation();
                    seekToRatio(0.95);
                }
            });

            const getVisibleFocusables = (container) => Array.from(
                container.querySelectorAll('button, input, [tabindex]:not([tabindex="-1"])')
            ).filter((el) => {
                const cs = getComputedStyle(el);
                return cs.display !== 'none' && cs.visibility !== 'hidden' && el.offsetParent !== null && !el.disabled;
            });

            fShadow.addEventListener('keydown', (e) => {
                const active = fShadow.activeElement;
                if (!active) return;

                if (e.key === 'Escape') {
                    if (npSheet.classList.contains('open')) {
                        e.preventDefault(); e.stopPropagation();
                        npSheet.classList.remove('open');
                        lcdBtn.focus();
                        return;
                    }
                    if (fVolPop.classList.contains('open')) {
                        e.preventDefault(); e.stopPropagation();
                        fVolPop.classList.remove('open');
                        volMute.focus();
                        return;
                    }
                    if (settingsPop.classList.contains('open')) {
                        e.preventDefault(); e.stopPropagation();
                        settingsPop.classList.remove('open');
                        settingsBtn.classList.remove('open');
                        settingsBtn.focus();
                        return;
                    }
                    if (state.libraryView) {
                        e.preventDefault(); e.stopPropagation();
                        state.libraryView = '';
                        applyUiMode();
                        sidebar.querySelector('.nav-item.active')?.focus();
                        return;
                    }
                }

                // Vertical menu stepping in open popovers
                const openPop = npSheet.classList.contains('open') ? npSheet
                    : (fVolPop.classList.contains('open') ? fVolPop
                    : (settingsPop.classList.contains('open') ? settingsPop : null));
                if (openPop && openPop.contains(active) && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) {
                    if (active.type === 'range') return;
                    const items = getVisibleFocusables(openPop);
                    const idx = items.indexOf(active);
                    if (idx >= 0) {
                        e.preventDefault(); e.stopPropagation();
                        const next = items[(idx + (e.key === 'ArrowDown' ? 1 : items.length - 1)) % items.length];
                        next?.focus();
                    }
                    return;
                }

                // Sidebar vertical & right-into-main navigation
                if (sidebar.contains(active)) {
                    const items = getVisibleFocusables(sidebar).filter((el) => !settingsPop.contains(el));
                    const idx = items.indexOf(active);
                    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
                        if (idx >= 0) {
                            e.preventDefault(); e.stopPropagation();
                            const nextIdx = e.key === 'ArrowDown'
                                ? Math.min(items.length - 1, idx + 1)
                                : Math.max(0, idx - 1);
                            items[nextIdx]?.focus();
                            items[nextIdx]?.scrollIntoView({ block: 'nearest' });
                        }
                    } else if (e.key === 'Home' || e.key === 'End') {
                        if (items.length) {
                            e.preventDefault(); e.stopPropagation();
                            const t = e.key === 'Home' ? items[0] : items[items.length - 1];
                            t?.focus();
                            t?.scrollIntoView({ block: 'nearest' });
                        }
                    } else if (e.key === 'ArrowRight') {
                        e.preventDefault(); e.stopPropagation();
                        window.__rmsFocusRegion?.('main');
                    }
                    return;
                }

                // Player dock horizontal navigation
                const playerDock = fShadow.getElementById('f-player');
                if (playerDock && playerDock.contains(active) && !fVolPop.contains(active) && active !== scrubBar) {
                    if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
                        const items = getVisibleFocusables(playerDock).filter((el) => !fVolPop.contains(el));
                        const idx = items.indexOf(active);
                        if (idx >= 0) {
                            e.preventDefault(); e.stopPropagation();
                            const nextIdx = (idx + (e.key === 'ArrowRight' ? 1 : items.length - 1)) % items.length;
                            items[nextIdx]?.focus();
                        }
                    } else if (e.key === 'ArrowUp') {
                        e.preventDefault(); e.stopPropagation();
                        window.__rmsFocusRegion?.('main');
                    }
                    return;
                }

                // Library grid 2D spatial arrow navigation
                if (libView.contains(active) && ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(e.key)) {
                    if (active === libFilter && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) return;
                    const items = getVisibleFocusables(libView);
                    if (active === libFilter && e.key === 'ArrowDown') {
                        e.preventDefault(); e.stopPropagation();
                        libGrid.querySelector('.lib-card, button')?.focus();
                        return;
                    }
                    const next = window.__rmsSpatialStep?.(active, items, e.key);
                    if (next) {
                        e.preventDefault(); e.stopPropagation();
                        next.focus();
                        next.scrollIntoView({ block: 'nearest' });
                    }
                }
            });

            window.__rmsFusionCloseOverlays = () => {
                let closed = false;
                if (npSheet.classList.contains('open')) { npSheet.classList.remove('open'); closed = true; }
                if (fVolPop.classList.contains('open')) { fVolPop.classList.remove('open'); closed = true; }
                if (settingsPop.classList.contains('open')) { settingsPop.classList.remove('open'); settingsBtn.classList.remove('open'); closed = true; }
                if (sidebar.classList.contains('open')) { sidebar.classList.remove('open'); closed = true; }
                return closed;
            };
            window.__rmsFusionFocus = (region) => {
                if (region === 'sidebar') {
                    const target = sidebar.querySelector('.nav-item.active') || getVisibleFocusables(sidebar)[0];
                    target?.focus();
                    return Boolean(target);
                }
                if (region === 'player') {
                    playBtn?.focus();
                    return Boolean(playBtn);
                }
                return false;
            };

            let lastPlSig = '';
            let lastArtSrc = '';
            let lastNativeNpSig = '';
            window.__rmsSyncFusionShell = () => {
                const active = document.documentElement?.dataset.rmsUi === 'fusion';
                const useNativeNp = state.platformOs === 'macos';
                if (window.__rmsSeparateBar) {
                    fusionHost.setAttribute('data-separate-bar', '1');
                    sidebar.setAttribute('data-separate-bar', '1');
                } else {
                    fusionHost.removeAttribute('data-separate-bar');
                    sidebar.removeAttribute('data-separate-bar');
                }
                if (useNativeNp) {
                    fusionHost.setAttribute('data-native-np', '1');
                } else {
                    fusionHost.removeAttribute('data-native-np');
                }
                fusionHost.style.display = active ? 'block' : 'none';
                if (!active) {
                    if (useNativeNp && lastNativeNpSig !== 'vis=0') {
                        lastNativeNpSig = 'vis=0';
                        window.ipc?.postMessage('np:vis=0');
                    }
                    return;
                }

                sidebar.dataset.os = state.platformOs;
                const p = location.pathname;
                if (p === '/' && !cachedRecentSectionPath) {
                    const jl = Array.from(document.querySelectorAll('a[data-testid="see-all-link"], a[href*="/section/"]')).find((a) => /jump back|recently/i.test(a.closest('section')?.textContent || ''));
                    const href = jl?.getAttribute('href');
                    if (href) cachedRecentSectionPath = href;
                }
                const isLibActive = Boolean(state.libraryView);
                const isSearchActive = !isLibActive && Boolean(state.searchMode || p.startsWith('/search'));
                searchWrap.classList.toggle('open', isSearchActive);
                const rightPanel = document.querySelector('#main-view + div:not([data-rms-empty-right="1"])');
                const rightW = rightPanel ? Math.round(rightPanel.getBoundingClientRect().width) : 0;
                fusionHost.style.setProperty('--f-right-w', `${rightW}px`);
                searchWrap.style.right = `${rightW + 24}px`;
                libView.style.right = `${rightW}px`;
                renderLibraryView();
                fShadow.querySelectorAll('[data-nav]').forEach((b) => {
                    const n = b.dataset.nav;
                    const on =
                        (n === 'artists' && state.libraryView === 'artists') ||
                        (n === 'albums' && state.libraryView === 'albums') ||
                        (n === 'playlists' && state.libraryView === 'playlists') ||
                        (!isLibActive && (
                            (n === 'search' && isSearchActive) ||
                            (!isSearchActive && (
                                (n === 'home' && p === '/') ||
                                (n === 'liked' && p === '/collection/tracks')
                            ))
                        ));
                    b.classList.toggle('active', on);
                });

                // Sync user avatar & handle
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
                    userName.textContent = name;
                    const imgSrc = avaImg ? (avaImg.currentSrc || avaImg.getAttribute('src') || '') : '';
                    if (imgSrc) {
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
                    if (node.closest('header')) continue;
                    const labelEl = node.querySelector('[data-testid="rootlist-item"], [role="button"], a[href*="/playlist/"]') || node;
                    const hrefAttr = labelEl.getAttribute?.('href') || node.getAttribute?.('href') || '';
                    const txt = (node.innerText || '').split('\n').map(s => s.trim()).filter(Boolean);
                    if (!txt.length) continue;
                    const title = txt[0];
                    const sub = (txt[1] || '').toLowerCase();
                    if (/^(Liked Songs|Your Episodes|Podcasts|Artists|Albums|Downloaded|Create playlist|Playlists|Recents|Your Library)$/i.test(title)) continue;
                    if (sub && (sub.includes('artist') || sub.includes('podcast') || sub.includes('album')) && !sub.includes('playlist')) continue;
                    if (seen.has(title)) continue;
                    seen.add(title);
                    const imgEl = node.querySelector('img');
                    const artUrl = imgEl ? (imgEl.currentSrc || imgEl.getAttribute('src') || '') : '';
                    parsedPls.push({ title, artUrl, href: hrefAttr, node: labelEl });
                    if (parsedPls.length >= 16) break;
                }
                const displayPls = parsedPls.length ? parsedPls : (libCache.playlists || []).slice(0, 16);
                const sig = displayPls.map(x => `${x.title}::${x.artUrl}`).join('|');
                if (sig !== lastPlSig) {
                    lastPlSig = sig;
                    plWrap.innerHTML = '';
                    displayPls.forEach((pl) => {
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
                            state.libraryView = '';
                            libView.classList.remove('open');
                            applyUiMode();
                            if (pl.href && /^\/playlist\//.test(pl.href)) {
                                spaNavigate(pl.href);
                            } else if (pl.node && document.contains(pl.node)) {
                                pl.node.click();
                            } else {
                                findLibraryItemClick(new RegExp(`^${pl.title.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}`, 'i'));
                            }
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
                    const pct = Math.round(progressRatio * 100);
                    scrubFill.style.width = `${(progressRatio * 100).toFixed(2)}%`;
                    scrubBar.setAttribute('aria-valuenow', String(pct));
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
                lyrBtn.style.display = lyrAvail ? '' : 'none';
                lyrBtn.classList.toggle('on', lyrOn);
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
                setSpotdlLbl.textContent = state.spotdlEnabled ? 'Enabled' : 'Disabled';
                if (setVerLbl) {
                    setVerLbl.textContent = state.appVersion ? `RustMySpotify • v${state.appVersion}` : 'RustMySpotify';
                }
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
            [titleIn, descIn].forEach((inp) => {
                ['keydown', 'keyup', 'keypress'].forEach((evName) => {
                    inp.addEventListener(evName, (e) => e.stopPropagation());
                });
            });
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
                const verLabel = state.appVersion ? `v${state.appVersion}` : 'dev';
                const envSummary = `${state.platformOs}, ${verLabel}, layout=${state.redesign ? 'Fusion' : 'Classic'}, shield=${state.shield ? 'on' : 'off'}`;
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
            window.__rmsCloseReportModal = () => {
                if (rHost.style.display === 'block') {
                    closeModal();
                    return true;
                }
                return false;
            };
        };

        const mountShortcutsHelp = () => {
            if (document.getElementById('rms-kbd-host')) return;
            const kHost = document.createElement('div');
            kHost.id = 'rms-kbd-host';
            kHost.style.cssText = 'position:fixed;inset:0;pointer-events:none;z-index:2147483647;display:none;';
            const kShadow = kHost.attachShadow({ mode: 'open' });
            kShadow.innerHTML = `
                <style>
                    * { box-sizing: border-box; font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", Roboto, sans-serif; }
                    .backdrop {
                        position: fixed; inset: 0;
                        background: rgb(0 0 0 / 0.62);
                        backdrop-filter: blur(10px);
                        display: grid; place-items: center;
                        padding: 18px;
                        pointer-events: auto;
                    }
                    .card {
                        width: min(680px, 100%);
                        max-height: min(82vh, 660px);
                        overflow-y: auto;
                        padding: 20px 22px;
                        border-radius: 18px;
                        background: oklch(0.17 0.008 260 / 0.97);
                        border: 1px solid rgb(255 255 255 / 0.14);
                        box-shadow: 0 24px 64px rgb(0 0 0 / 0.75);
                        color: #f4f4f6;
                        display: flex; flex-direction: column; gap: 14px;
                    }
                    .head { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
                    .head strong { font-size: 16px; letter-spacing: -0.01em; }
                    .sub { font-size: 12px; color: #9c9ca6; margin-top: 2px; }
                    .close {
                        width: 28px; height: 28px; border-radius: 50%; border: 0;
                        background: rgb(255 255 255 / 0.08); color: #d4d4d8; cursor: pointer; font-size: 13px;
                    }
                    .close:hover { background: rgb(255 255 255 / 0.16); color: #fff; }
                    .close:focus-visible { outline: 2px solid #1ed760; outline-offset: 2px; }
                    .cols { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
                    @media (max-width: 600px) { .cols { grid-template-columns: 1fr; } }
                    .grp {
                        padding: 12px; border-radius: 12px;
                        background: rgb(255 255 255 / 0.04);
                        border: 1px solid rgb(255 255 255 / 0.08);
                        display: flex; flex-direction: column; gap: 7px;
                    }
                    .grp-title { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: #1ed760; margin-bottom: 2px; }
                    .row { display: flex; align-items: center; justify-content: space-between; gap: 10px; font-size: 12px; color: #d8d8de; }
                    .keys { display: inline-flex; gap: 4px; flex-wrap: wrap; justify-content: flex-end; }
                    kbd {
                        display: inline-block; padding: 2px 6px; border-radius: 6px;
                        font: 600 11px/1.3 ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
                        background: rgb(255 255 255 / 0.09);
                        border: 1px solid rgb(255 255 255 / 0.15);
                        color: #fff;
                    }
                </style>
                <div class="backdrop" id="kh-back">
                    <div class="card" role="dialog" aria-label="Keyboard Controls & Navigation">
                        <div class="head">
                            <div>
                                <strong>Keyboard Controls &amp; Navigation</strong>
                                <div class="sub">Navigate every region with Tab, Arrows, and F6</div>
                            </div>
                            <button type="button" class="close" id="kh-close" aria-label="Close">✕</button>
                        </div>
                        <div class="cols">
                            <div class="grp">
                                <div class="grp-title">Playback</div>
                                <div class="row"><span>Play / Pause</span><span class="keys"><kbd>Space</kbd><kbd>K</kbd></span></div>
                                <div class="row"><span>Next Track</span><span class="keys"><kbd>N</kbd><kbd>Ctrl</kbd><kbd>→</kbd></span></div>
                                <div class="row"><span>Previous Track</span><span class="keys"><kbd>P</kbd><kbd>Ctrl</kbd><kbd>←</kbd></span></div>
                                <div class="row"><span>Shuffle / Repeat</span><span class="keys"><kbd>S</kbd><kbd>R</kbd></span></div>
                                <div class="row"><span>Play Focused Track</span><span class="keys"><kbd>Enter</kbd></span></div>
                            </div>
                            <div class="grp">
                                <div class="grp-title">Seek &amp; Volume</div>
                                <div class="row"><span>Rewind / Forward 10s</span><span class="keys"><kbd>J</kbd><kbd>L</kbd><kbd>[</kbd><kbd>]</kbd></span></div>
                                <div class="row"><span>Seek 10s (Shift)</span><span class="keys"><kbd>Shift</kbd><kbd>←</kbd>/<kbd>→</kbd></span></div>
                                <div class="row"><span>Jump to 0% – 90%</span><span class="keys"><kbd>0</kbd>–<kbd>9</kbd></span></div>
                                <div class="row"><span>Volume Up / Down</span><span class="keys"><kbd>+</kbd><kbd>-</kbd><kbd>Shift</kbd><kbd>↑</kbd>/<kbd>↓</kbd></span></div>
                                <div class="row"><span>Mute / Unmute</span><span class="keys"><kbd>M</kbd></span></div>
                            </div>
                            <div class="grp">
                                <div class="grp-title">Keyboard Navigation</div>
                                <div class="row"><span>Cycle App Regions</span><span class="keys"><kbd>F6</kbd><kbd>Shift</kbd><kbd>F6</kbd></span></div>
                                <div class="row"><span>Focus Top Bar</span><span class="keys"><kbd>F10</kbd><kbd>Alt</kbd><kbd>T</kbd></span></div>
                                <div class="row"><span>Spatial Grid / List Move</span><span class="keys"><kbd>↑</kbd><kbd>↓</kbd><kbd>←</kbd><kbd>→</kbd></span></div>
                                <div class="row"><span>Back / Forward History</span><span class="keys"><kbd>Alt</kbd><kbd>←</kbd>/<kbd>→</kbd></span></div>
                                <div class="row"><span>Jump Sections</span><span class="keys"><kbd>Alt</kbd><kbd>1</kbd>–<kbd>9</kbd></span></div>
                            </div>
                            <div class="grp">
                                <div class="grp-title">Views &amp; App Controls</div>
                                <div class="row"><span>Search</span><span class="keys"><kbd>/</kbd><kbd>Ctrl</kbd><kbd>K</kbd></span></div>
                                <div class="row"><span>Queue / Lyrics / NP View</span><span class="keys"><kbd>Q</kbd><kbd>Y</kbd><kbd>V</kbd></span></div>
                                <div class="row"><span>Download (spotdl)</span><span class="keys"><kbd>D</kbd></span></div>
                                <div class="row"><span>Ad Shield / UI Skin</span><span class="keys"><kbd>B</kbd><kbd>T</kbd></span></div>
                                <div class="row"><span>Shortcuts / Close Overlay</span><span class="keys"><kbd>?</kbd><kbd>Esc</kbd></span></div>
                            </div>
                        </div>
                    </div>
                </div>
            `;
            const back = kShadow.getElementById('kh-back');
            const closeBtn = kShadow.getElementById('kh-close');
            let prevFocus = null;
            const close = () => {
                if (kHost.style.display === 'none') return false;
                kHost.style.display = 'none';
                try { prevFocus?.focus?.(); } catch (_) {}
                return true;
            };
            const open = () => {
                prevFocus = document.activeElement;
                kHost.style.display = 'block';
                setTimeout(() => closeBtn.focus(), 20);
            };
            closeBtn.addEventListener('click', close);
            back.addEventListener('click', (e) => { if (e.target === back) close(); });
            window.__rmsToggleShortcutsHelp = () => {
                if (kHost.style.display === 'block') close();
                else open();
            };
            window.__rmsCloseShortcutsHelp = close;
            (document.documentElement || document.body)?.appendChild(kHost);
        };

        rootParent.appendChild(host);
        mountFusionShell();
        mountReportModal();
        mountShortcutsHelp();
        render();
        window.ipc?.postMessage('ui:ready');
    };

    const getDeepActive = (root = document) => {
        let cur = root.activeElement;
        while (cur && cur.shadowRoot && cur.shadowRoot.activeElement) {
            cur = cur.shadowRoot.activeElement;
        }
        return cur;
    };

    const isEditableEvent = (e) => {
        const path = typeof e.composedPath === 'function' ? e.composedPath() : [];
        const candidates = [path[0], getDeepActive(), e.target].filter(Boolean);
        for (const el of candidates) {
            if (!el || el.nodeType !== 1) continue;
            const cs = getComputedStyle(el);
            if (cs.display === 'none' || cs.visibility === 'hidden' || (el.offsetParent === null && cs.position !== 'fixed')) continue;
            const tag = el.tagName;
            if (tag === 'TEXTAREA' || tag === 'SELECT') return true;
            if (tag === 'INPUT') {
                const t = (el.type || 'text').toLowerCase();
                if (['text', 'search', 'email', 'password', 'url', 'tel', 'number'].includes(t)) return true;
            }
            if (el.isContentEditable) return true;
            const role = el.getAttribute?.('role');
            if (role === 'textbox' || role === 'searchbox' || role === 'combobox') return true;
        }
        return false;
    };

    const triggerPlaybackBtn = (selectors) => {
        for (const sel of selectors) {
            const el = document.querySelector(sel);
            if (el && !el.disabled && el.getAttribute('aria-disabled') !== 'true') {
                el.click();
                [50, 200, 500].forEach((ms) => setTimeout(() => window.__rmsSyncFusionShell?.(), ms));
                return true;
            }
        }
        return false;
    };

    window.__rmsPlayPause = () => {
        if (triggerPlaybackBtn([
            '[data-testid="control-button-playpause"]',
            '[data-testid="now-playing-bar"] button[aria-label*="Play" i]',
            '[data-testid="now-playing-bar"] button[aria-label*="Pause" i]',
        ])) return true;
        const m = Array.from(trackedMedia)[0] || document.querySelector('audio, video');
        if (m) {
            if (m.paused) m.play().catch(() => {});
            else m.pause();
            return true;
        }
        return false;
    };
    window.__rmsNextTrack = () => triggerPlaybackBtn([
        '[data-testid="control-button-skip-forward"]',
        '[data-testid="now-playing-bar"] button[aria-label*="Next" i]',
    ]);
    window.__rmsPrevTrack = () => triggerPlaybackBtn([
        '[data-testid="control-button-skip-back"]',
        '[data-testid="now-playing-bar"] button[aria-label*="Previous" i]',
    ]);

    window.__rmsSeekDelta = (deltaSec) => {
        const rangeEl = document.querySelector('[data-testid="playback-progressbar"] input[type="range"]');
        if (rangeEl) {
            const min = parseFloat(rangeEl.min) || 0;
            const max = parseFloat(rangeEl.max) || 0;
            const cur = parseFloat(rangeEl.value) || 0;
            if (max > min) {
                // Spotify's range input uses ms when max > 10000, seconds otherwise
                const deltaUnits = max > 10000 ? deltaSec * 1000 : deltaSec;
                const nextRatio = Math.max(0, Math.min(1, (cur + deltaUnits - min) / (max - min)));
                window.__rmsSeekRatio?.(nextRatio);
                return true;
            }
        }
        const toSec = (s) => (s || '0:00').split(':').reduce((a, v) => a * 60 + (parseInt(v, 10) || 0), 0);
        const posT = (document.querySelector('[data-testid="playback-position"]')?.textContent || '').trim();
        const durT = (document.querySelector('[data-testid="playback-duration"]')?.textContent || '').trim();
        const durSec = toSec(durT);
        if (durSec > 0) {
            const nextRatio = Math.max(0, Math.min(1, (toSec(posT) + deltaSec) / durSec));
            window.__rmsSeekRatio?.(nextRatio);
            return true;
        }
        const m = Array.from(trackedMedia)[0] || document.querySelector('audio, video');
        if (m && Number.isFinite(m.duration) && m.duration > 0) {
            m.currentTime = Math.max(0, Math.min(m.duration, m.currentTime + deltaSec));
            return true;
        }
        return false;
    };

    window.__rmsSpatialStep = (current, candidates, dir) => {
        const curRect = current.getBoundingClientRect();
        const cx = curRect.left + curRect.width / 2;
        const cy = curRect.top + curRect.height / 2;
        let best = null;
        let bestScore = Infinity;
        for (const el of candidates) {
            if (el === current) continue;
            const r = el.getBoundingClientRect();
            if (r.width === 0 || r.height === 0) continue;
            const ex = r.left + r.width / 2;
            const ey = r.top + r.height / 2;
            const dx = ex - cx;
            const dy = ey - cy;
            if (dir === 'ArrowRight' && dx <= 4) continue;
            if (dir === 'ArrowLeft' && dx >= -4) continue;
            if (dir === 'ArrowDown' && dy <= 4) continue;
            if (dir === 'ArrowUp' && dy >= -4) continue;
            const primary = (dir === 'ArrowLeft' || dir === 'ArrowRight') ? Math.abs(dx) : Math.abs(dy);
            const cross = (dir === 'ArrowLeft' || dir === 'ArrowRight') ? Math.abs(dy) : Math.abs(dx);
            const score = primary + cross * 2.2;
            if (score < bestScore) {
                bestScore = score;
                best = el;
            }
        }
        return best;
    };

    const getMainFocusables = () => {
        const root = document.querySelector('#main-view main, #main-view, main') || document.body;
        if (!root) return [];
        return Array.from(root.querySelectorAll('a[href], button, [role="button"], [data-testid="tracklist-row"], input, [tabindex="0"]'))
            .filter((el) => {
                if (el.disabled || el.getAttribute('aria-disabled') === 'true') return false;
                if (el.closest('#Desktop_LeftSidebar_Id, #global-nav-bar, [data-testid="now-playing-bar"]')) return false;
                const r = el.getBoundingClientRect();
                return r.width > 0 && r.height > 0 && r.bottom >= 0;
            });
    };

    const detectCurrentRegion = () => {
        const active = getDeepActive();
        if (!active || active === document.body || active === document.documentElement) return 'main';
        const fHost = document.getElementById('rms-fusion-host');
        if (fHost?.shadowRoot) {
            const fs = fHost.shadowRoot;
            if (fs.getElementById('f-sidebar')?.contains(active)) return 'sidebar';
            if (fs.getElementById('f-player')?.contains(active)) return 'player';
            if (fs.getElementById('f-lib-view')?.contains(active)) return 'main';
        }
        const tHost = document.getElementById('rms-titlebar-host');
        if (tHost?.shadowRoot?.contains(active)) return 'bar';
        if (document.querySelector('#Desktop_LeftSidebar_Id')?.contains(active)) return 'sidebar';
        if (document.querySelector('[data-testid="now-playing-bar"]')?.contains(active)) return 'player';
        return 'main';
    };

    window.__rmsFocusRegion = (region) => {
        const isFusion = document.documentElement?.dataset.rmsUi === 'fusion';
        if (region === 'bar') {
            if (window.__rmsSeparateBar) {
                window.ipc?.postMessage('nav:focus_bar');
                return true;
            }
            const tShadow = document.getElementById('rms-titlebar-host')?.shadowRoot;
            const barBtn = tShadow?.querySelector('#dl-btn, #shield-btn, #layout-btn, #vol-btn');
            barBtn?.focus();
            return Boolean(barBtn);
        }
        if (region === 'sidebar') {
            if (isFusion) return Boolean(window.__rmsFusionFocus?.('sidebar'));
            const sbTarget = document.querySelector('#Desktop_LeftSidebar_Id a[href], #Desktop_LeftSidebar_Id button, #Desktop_LeftSidebar_Id [tabindex="0"]');
            sbTarget?.focus();
            return Boolean(sbTarget);
        }
        if (region === 'player') {
            if (isFusion) return Boolean(window.__rmsFusionFocus?.('player'));
            const plTarget = document.querySelector('[data-testid="control-button-playpause"], [data-testid="now-playing-bar"] button');
            plTarget?.focus();
            return Boolean(plTarget);
        }
        const fHost = document.getElementById('rms-fusion-host');
        const libView = fHost?.shadowRoot?.getElementById('f-lib-view');
        if (isFusion && libView?.classList.contains('open')) {
            const libEl = libView.querySelector('.lib-card, #f-lib-filter, #f-lib-close');
            libEl?.focus();
            return Boolean(libEl);
        }
        const mainEls = getMainFocusables();
        const target = mainEls.find((el) => {
            const r = el.getBoundingClientRect();
            return r.top >= 40 && r.top <= window.innerHeight;
        }) || mainEls[0];
        if (target) {
            target.focus();
            target.scrollIntoView({ block: 'nearest' });
            return true;
        }
        return false;
    };

    const cycleRegion = (dir) => {
        const order = ['sidebar', 'main', 'player', 'bar'];
        const cur = detectCurrentRegion();
        const idx = order.indexOf(cur);
        for (let step = 1; step <= order.length; step++) {
            const nextRegion = order[(idx + (dir >= 0 ? step : order.length - step)) % order.length];
            if (window.__rmsFocusRegion(nextRegion)) return;
        }
    };

    window.addEventListener('keydown', (e) => {
        const k = e.key;
        const low = k.toLowerCase();
        const modCtrl = e.ctrlKey || (state.platformOs === 'macos' && e.metaKey);

        if (state.platformOs === 'macos' && e.metaKey && !e.shiftKey && !e.altKey && !e.ctrlKey && low === 'q') {
            e.preventDefault();
            window.ipc?.postMessage('win:close');
            return;
        }

        if (modCtrl && !e.shiftKey && !e.altKey && (low === 'f' || low === 'k')) {
            e.preventDefault();
            e.stopPropagation();
            window.__rmsOpenSearch?.();
            return;
        }
        if (modCtrl && !e.shiftKey && !e.altKey && k === '/') {
            e.preventDefault();
            e.stopPropagation();
            window.__rmsToggleShortcutsHelp?.();
            return;
        }

        if ((e.ctrlKey || e.metaKey) && e.shiftKey && (k === 'ArrowUp' || k === 'ArrowDown')) {
            e.preventDefault();
            e.stopPropagation();
            window.ipc?.postMessage(`volume_delta:${k === 'ArrowUp' ? 5 : -5}`);
            return;
        }
        if ((e.ctrlKey || e.metaKey) && e.shiftKey && low === 'm') {
            e.preventDefault();
            e.stopPropagation();
            window.ipc?.postMessage('mute:toggle');
            return;
        }

        if (k === 'Escape') {
            if (window.__rmsCloseShortcutsHelp?.() || window.__rmsCloseReportModal?.() || window.__rmsFusionCloseOverlays?.() || window.__rmsCloseBarPopover?.()) {
                e.preventDefault();
                e.stopPropagation();
                return;
            }
            if (state.searchMode || state.libraryView || location.pathname.startsWith('/search')) {
                e.preventDefault();
                e.stopPropagation();
                try { getDeepActive()?.blur?.(); } catch (_) {}
                if (window.__rmsExitSearch) {
                    window.__rmsExitSearch();
                } else {
                    state.searchMode = false;
                    state.libraryView = '';
                    applyUiMode();
                }
                window.__rmsFocusRegion('main');
                return;
            }
            if (isEditableEvent(e)) {
                try { getDeepActive()?.blur?.(); } catch (_) {}
                window.__rmsFocusRegion('main');
            }
            return;
        }

        // Region jumping works even inside inputs
        if (k === 'F6' && !e.ctrlKey && !e.metaKey && !e.altKey) {
            e.preventDefault();
            e.stopPropagation();
            cycleRegion(e.shiftKey ? -1 : 1);
            return;
        }
        if ((k === 'F10' && !e.ctrlKey && !e.metaKey && !e.altKey) || (e.altKey && !e.ctrlKey && !e.metaKey && low === 't')) {
            e.preventDefault();
            e.stopPropagation();
            window.__rmsFocusRegion('bar');
            return;
        }
        if (e.altKey && !e.ctrlKey && !e.metaKey && !e.shiftKey) {
            if (k === 'ArrowLeft') {
                e.preventDefault(); e.stopPropagation();
                window.history.back();
                return;
            }
            if (k === 'ArrowRight') {
                e.preventDefault(); e.stopPropagation();
                window.history.forward();
                return;
            }
            const navMap = { '1': 'home', '2': 'search', '3': 'new', '4': 'recent', '5': 'artists', '6': 'albums', '7': 'liked', '8': 'madeforyou', '9': 'playlists' };
            if (navMap[k]) {
                e.preventDefault(); e.stopPropagation();
                window.__rmsNavAction?.(navMap[k]);
                setTimeout(() => window.__rmsFocusRegion('main'), 90);
                return;
            }
        }

        // Let form typing, checkboxes, selects, and open modals handle normal keys cleanly
        if (isEditableEvent(e)) return;
        const rHost = document.getElementById('rms-report-host');
        if (rHost && rHost.style.display === 'block') return;
        const kHost = document.getElementById('rms-kbd-host');
        if (kHost && kHost.style.display === 'block') {
            if (k === '?' || (low === '/' && e.shiftKey)) {
                e.preventDefault(); e.stopPropagation();
                window.__rmsCloseShortcutsHelp?.();
            }
            return;
        }

        const active = getDeepActive();
        const isSliderOrRange = active && (active.type === 'range' || active.getAttribute?.('role') === 'slider');

        // Global playback, seek, and volume controls (work anywhere outside inputs)
        if (k === ' ' && !e.ctrlKey && !e.metaKey && !e.altKey) {
            const activeType = (active?.type || '').toLowerCase();
            if (activeType === 'checkbox' || activeType === 'radio') return;
            e.preventDefault();
            e.stopPropagation();
            window.__rmsPlayPause();
            return;
        }
        if (!e.ctrlKey && !e.metaKey && !e.altKey) {
            if (k === '?' || (low === '/' && e.shiftKey)) {
                e.preventDefault(); e.stopPropagation();
                window.__rmsToggleShortcutsHelp?.();
                return;
            }
            if (low === 'k' && !e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                window.__rmsPlayPause();
                return;
            }
            if (low === 'n' || k === '>') {
                e.preventDefault(); e.stopPropagation();
                window.__rmsNextTrack();
                return;
            }
            if (low === 'p' || k === '<') {
                e.preventDefault(); e.stopPropagation();
                window.__rmsPrevTrack();
                return;
            }
            if (low === 'l' || k === ']') {
                e.preventDefault(); e.stopPropagation();
                window.__rmsSeekDelta(10);
                return;
            }
            if (low === 'j' || k === '[') {
                e.preventDefault(); e.stopPropagation();
                window.__rmsSeekDelta(-10);
                return;
            }
            if (k === 'ArrowRight' && e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                window.__rmsSeekDelta(10);
                return;
            }
            if (k === 'ArrowLeft' && e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                window.__rmsSeekDelta(-10);
                return;
            }
            if (k >= '0' && k <= '9' && !e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                window.__rmsSeekRatio?.(Number(k) / 10);
                return;
            }
            if (k === '+' || k === '=' || (k === 'ArrowUp' && e.shiftKey)) {
                e.preventDefault(); e.stopPropagation();
                window.ipc?.postMessage('volume_delta:5');
                return;
            }
            if (k === '-' || k === '_' || (k === 'ArrowDown' && e.shiftKey)) {
                e.preventDefault(); e.stopPropagation();
                window.ipc?.postMessage('volume_delta:-5');
                return;
            }
            if (low === 'm' && !e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                window.ipc?.postMessage('mute:toggle');
                return;
            }
            if (low === 's' && !e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                window.__rmsToggleShuffle?.();
                return;
            }
            if (low === 'r' && !e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                window.__rmsToggleRepeat?.();
                return;
            }
            if (low === 'q' && !e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                window.__rmsToggleQueue?.();
                return;
            }
            if (low === 'y' && !e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                window.__rmsToggleLyrics?.();
                return;
            }
            if (low === 'v' && !e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                triggerPlaybackBtn(['[data-testid="control-button-npv"]', 'button[aria-label*="Now Playing" i]']);
                return;
            }
            if (low === 'd' && !e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                window.__rmsTriggerDownload?.();
                return;
            }
            if (low === 'b' && !e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                window.ipc?.postMessage('shield:toggle');
                return;
            }
            if (low === 't' && !e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                window.ipc?.postMessage('layout:toggle');
                return;
            }
            if (k === '/' && !e.shiftKey) {
                e.preventDefault(); e.stopPropagation();
                window.__rmsOpenSearch?.();
                return;
            }
        }

        if (modCtrl && !e.shiftKey && !e.altKey) {
            if (k === 'ArrowRight') {
                e.preventDefault(); e.stopPropagation();
                window.__rmsNextTrack();
                return;
            }
            if (k === 'ArrowLeft') {
                e.preventDefault(); e.stopPropagation();
                window.__rmsPrevTrack();
                return;
            }
            if (k === 'ArrowUp' || k === 'ArrowDown') {
                e.preventDefault(); e.stopPropagation();
                window.ipc?.postMessage(`volume_delta:${k === 'ArrowUp' ? 5 : -5}`);
                return;
            }
        }

        // Spatial 2D arrow navigation across Spotify's main content (lists, cards, grids, tracklist rows)
        if (!e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey && !isSliderOrRange
            && ['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(k)) {
            if (detectCurrentRegion() === 'main') {
                const candidates = getMainFocusables();
                if (!candidates.length) return;
                if (!active || !candidates.includes(active)) {
                    const first = candidates.find((el) => {
                        const r = el.getBoundingClientRect();
                        return r.top >= 40 && r.top <= window.innerHeight;
                    }) || candidates[0];
                    if (first) {
                        e.preventDefault();
                        e.stopPropagation();
                        first.focus();
                        first.scrollIntoView({ block: 'nearest' });
                    }
                    return;
                }
                const next = window.__rmsSpatialStep(active, candidates, k);
                if (next) {
                    e.preventDefault();
                    e.stopPropagation();
                    next.focus();
                    next.scrollIntoView({ block: 'nearest' });
                } else if (k === 'ArrowLeft') {
                    e.preventDefault();
                    e.stopPropagation();
                    window.__rmsFocusRegion('sidebar');
                } else if (k === 'ArrowDown') {
                    e.preventDefault();
                    e.stopPropagation();
                    window.__rmsFocusRegion('player');
                }
            }
        }
    }, true);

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
    let app_version = env!("CARGO_PKG_VERSION");
    format!(
        "window.__rmsSync?.({{shield:{shield},blocked:{blocked},volume:{volume},muted:{muted},maximized:{maximized},updateVersion:\"{upd_escaped}\",nativeMixer:{native_mixer},spotdlEnabled:{spotdl_enabled},spotdlAvailable:{spotdl_available},accountTier:\"{tier_escaped}\",redesign:{redesign_enabled},platformOs:\"{platform_os}\",appVersion:\"{app_version}\"}});"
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
    if host.eq_ignore_ascii_case("google.com") || host.eq_ignore_ascii_case("www.google.com") {
        if let Some((_, rest)) = trimmed.split_once("://")
            && let Some((_, path)) = rest.split_once('/')
        {
            return path.starts_with("recaptcha/");
        }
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
        assert!(is_allowed_in_app_url("https://accounts.spotify.com/en/login"));
        assert!(is_allowed_in_app_url("https://accounts.google.com/o/oauth2/v2/auth"));
        assert!(is_allowed_in_app_url("https://www.google.com/recaptcha/api2/anchor?k=123"));
        assert!(is_google_recaptcha_url("https://www.google.com/recaptcha/enterprise/anchor"));
        assert!(!is_google_recaptcha_url("https://www.google.com/search?q=spotify"));
        assert!(is_allowed_in_app_url("https://appleid.apple.com/auth/authorize"));
        assert!(is_allowed_in_app_url("about:blank"));
    }

    #[test]
    fn redirects_external_urls() {
        assert!(!is_allowed_in_app_url("https://www.wikipedia.org/"));
        assert!(!is_allowed_in_app_url("https://lh3.googleusercontent.com/avatar"));
        assert!(!is_google_recaptcha_url("https://evil.google.com/recaptcha/api2"));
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
        assert!(sync.contains(&format!("appVersion:\"{}\"", env!("CARGO_PKG_VERSION"))));
        assert!(INIT_SCRIPT.contains("data-rms-ui=\"fusion\""));
        assert!(INIT_SCRIPT.contains("replaceClassicSpotifyLogo"));
        assert!(INIT_SCRIPT.contains("data-rms-tier=\"premium\""));
        assert!(TITLEBAR_HTML.contains("bar:ready"));
        assert!(TITLEBAR_HTML.contains("nav:focus_spotify"));
        assert!(INIT_SCRIPT.contains("layout:toggle"));
        assert!(INIT_SCRIPT.contains("window.__rmsPlayPause"));
        assert!(INIT_SCRIPT.contains("window.__rmsFocusRegion"));
        assert!(INIT_SCRIPT.contains("mountShortcutsHelp"));
    }
}
