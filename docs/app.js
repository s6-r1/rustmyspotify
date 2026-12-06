(() => {
  const REPO = 'yvs1n/rustmyspotify';
  const RELEASES_API = `https://api.github.com/repos/${REPO}/releases/latest`;
  const DL_BASE = `https://github.com/${REPO}/releases/latest/download`;

  const ZONE_COPY = {
    titlebar: {
      tag: '01 / Custom Titlebar',
      note: 'A 38px top strip holds window buttons, shield count, volume percentage, and the download trigger so the player stays unobstructed underneath.'
    },
    adblock: {
      tag: '02 / Brave Adblock',
      note: 'Compiled Rust filter rules drop ad hosts and tracking calls at the WebView request hook before responses buffer.'
    },
    mixer: {
      tag: '03 / Per-App Audio',
      note: 'Drives WASAPI ISimpleAudioVolume directly on Windows, and page media gain on macOS and Linux, remembered across launches.'
    },
    spotdl: {
      tag: '04 / spotdl CLI',
      note: 'Grabs the open track, album, or playlist URL, asks where you want to save files, and spawns spotdl inside a terminal.'
    }
  };

  const PLATFORMS = {
    windows: {
      title: 'Windows 10 / 11 (x64)',
      subtitle: 'Microsoft Edge WebView2 runtime • SHA256 verified',
      primaryText: 'Download Zip',
      primaryHref: `${DL_BASE}/RustMySpotify-win64.zip`,
      altText: 'Direct .exe',
      altHref: `${DL_BASE}/rustmyspotify.exe`,
      cmd: 'certutil -hashfile rustmyspotify.exe SHA256',
      assetFile: 'RustMySpotify-win64.zip',
      runtime: 'WebView2 (system)',
      keys: ['RustMySpotify-win64.zip', 'rustmyspotify.exe']
    },
    'macos-arm64': {
      title: 'macOS Apple Silicon (ARM64)',
      subtitle: 'Apple WKWebView runtime • Mach-O app bundle',
      primaryText: 'Download ARM64',
      primaryHref: `${DL_BASE}/RustMySpotify-macos-arm64.tar.gz`,
      altText: 'All Assets',
      altHref: `https://github.com/${REPO}/releases/latest`,
      cmd: 'tar -xzf RustMySpotify-macos-arm64.tar.gz && open RustMySpotify.app',
      assetFile: 'RustMySpotify-macos-arm64.tar.gz',
      runtime: 'WKWebView (system)',
      keys: ['RustMySpotify-macos-arm64.tar.gz']
    },
    'macos-x64': {
      title: 'macOS Intel (x86_64)',
      subtitle: 'Apple WKWebView runtime • Mach-O x64 bundle',
      primaryText: 'Download Intel',
      primaryHref: `${DL_BASE}/RustMySpotify-macos-x64.tar.gz`,
      altText: 'All Assets',
      altHref: `https://github.com/${REPO}/releases/latest`,
      cmd: 'tar -xzf RustMySpotify-macos-x64.tar.gz && open RustMySpotify.app',
      assetFile: 'RustMySpotify-macos-x64.tar.gz',
      runtime: 'WKWebView (system)',
      keys: ['RustMySpotify-macos-x64.tar.gz']
    },
    'linux-x64': {
      title: 'Linux Desktop (x86_64)',
      subtitle: 'GTK3 + WebKitGTK 4.1 runtime • ELF binary',
      primaryText: 'Download Tarball',
      primaryHref: `${DL_BASE}/RustMySpotify-linux-x64.tar.gz`,
      altText: 'All Assets',
      altHref: `https://github.com/${REPO}/releases/latest`,
      cmd: 'tar -xzf RustMySpotify-linux-x64.tar.gz && ./rustmyspotify',
      assetFile: 'RustMySpotify-linux-x64.tar.gz',
      runtime: 'WebKitGTK 4.1 (system)',
      keys: ['RustMySpotify-linux-x64.tar.gz']
    }
  };

  let activeOs = detectOs();
  let latestTag = 'v0.2.0';
  let liveUrls = {};

  function detectOs() {
    const ua = navigator.userAgent.toLowerCase();
    const p = (navigator.platform || '').toLowerCase();
    if (ua.includes('windows') || p.startsWith('win')) return 'windows';
    if (ua.includes('mac') || p.startsWith('mac')) {
      return ua.includes('arm') || ua.includes('apple') ? 'macos-arm64' : 'macos-x64';
    }
    if (ua.includes('linux')) return 'linux-x64';
    return 'windows';
  }

  function renderPlatform(osKey) {
    activeOs = osKey in PLATFORMS ? osKey : 'windows';
    const data = PLATFORMS[activeOs];

    document.querySelectorAll('.os-option').forEach((btn) => {
      btn.setAttribute('aria-selected', String(btn.dataset.os === activeOs));
    });

    const primaryUrl = liveUrls[data.keys[0]] || data.primaryHref;
    const altUrl = (data.keys[1] && liveUrls[data.keys[1]]) || data.altHref;

    document.getElementById('releaseOsTitle').textContent = data.title;
    document.getElementById('releaseOsSubtitle').textContent = data.subtitle;
    document.getElementById('releasePrimaryText').textContent = data.primaryText;
    document.getElementById('releasePrimaryHref').href = primaryUrl;
    document.getElementById('releaseAltText').textContent = data.altText;
    document.getElementById('releaseAltHref').href = altUrl;
    document.getElementById('releaseVerifyCmd').textContent = data.cmd;
    document.getElementById('releaseAssetFile').textContent = data.assetFile;
    document.getElementById('releaseRuntimeName').textContent = data.runtime;
    document.getElementById('releaseChecksumsLink').textContent = `${latestTag} • SHA256SUMS.txt`;

    const heroBtn = document.getElementById('heroPrimaryBtn');
    const heroLabel = document.getElementById('heroPrimaryLabel');
    const targetLine = document.getElementById('detectedTargetLine');
    if (heroBtn && heroLabel) {
      heroBtn.href = primaryUrl;
      heroLabel.textContent = `${data.primaryText} (${latestTag})`;
    }
    if (targetLine) {
      targetLine.textContent = `Target: ${data.title} • ${data.runtime}`;
    }
  }

  async function syncReleaseApi() {
    try {
      const res = await fetch(RELEASES_API, { headers: { Accept: 'application/vnd.github+json' } });
      if (!res.ok) return;
      const json = await res.json();
      if (json.tag_name) {
        latestTag = json.tag_name;
        document.querySelectorAll('[data-latest-version]').forEach((el) => {
          el.textContent = latestTag;
        });
      }
      if (Array.isArray(json.assets)) {
        const map = {};
        for (const a of json.assets) {
          if (a.name && a.browser_download_url) map[a.name] = a.browser_download_url;
        }
        liveUrls = map;
      }
      renderPlatform(activeOs);
    } catch {
      // Static fallback URLs remain active
    }
  }

  function setupInteractions() {
    // Stage Hotspot Inspection
    const zoneTag = document.getElementById('zoneTag');
    const zoneNote = document.getElementById('zoneNote');
    document.querySelectorAll('.hotspot-chip').forEach((chip) => {
      chip.addEventListener('click', () => {
        const key = chip.dataset.zone;
        const info = ZONE_COPY[key];
        if (!info) return;
        document.querySelectorAll('.hotspot-chip').forEach((c) => c.setAttribute('aria-pressed', String(c === chip)));
        if (zoneTag) zoneTag.textContent = info.tag;
        if (zoneNote) zoneNote.textContent = info.note;
      });
    });

    // Mixer Slider
    const slider = document.getElementById('mixerRangeInput');
    const readout = document.getElementById('mixerValueReadout');
    slider?.addEventListener('input', () => {
      if (readout) readout.textContent = `${slider.value}%`;
    });

    // Taskbar Demo Track Switcher
    const tracks = [
      'Oxidized Signal — Analog Echo',
      'Sub-Zero Latency — Native WebView',
      'Night Shift Compiler — Modular Keys'
    ];
    let idx = 0;
    let playing = true;
    const titleEl = document.getElementById('trackTitleDemo');
    const timerEl = document.getElementById('trackTimerDemo');
    const updateTrack = () => {
      if (titleEl) titleEl.textContent = tracks[idx];
      if (timerEl) timerEl.textContent = `${playing ? 'PLAYING' : 'PAUSED'} • 01:42 / 03:18`;
    };
    document.getElementById('btnPlayDemo')?.addEventListener('click', () => {
      playing = !playing;
      updateTrack();
    });
    document.getElementById('btnPrevDemo')?.addEventListener('click', () => {
      idx = (idx - 1 + tracks.length) % tracks.length;
      playing = true;
      updateTrack();
    });
    document.getElementById('btnNextDemo')?.addEventListener('click', () => {
      idx = (idx + 1) % tracks.length;
      playing = true;
      updateTrack();
    });

    // Copy Command with optical blur icon crossfade
    const copyBtn = document.getElementById('copyCmdBtn');
    const idleIcon = copyBtn?.querySelector('[data-copy-idle]');
    const doneIcon = copyBtn?.querySelector('[data-copy-done]');
    copyBtn?.addEventListener('click', async () => {
      const cmd = document.getElementById('releaseVerifyCmd')?.textContent || '';
      try {
        await navigator.clipboard.writeText(cmd);
        idleIcon?.classList.add('is-hidden');
        doneIcon?.classList.remove('is-hidden');
        setTimeout(() => {
          idleIcon?.classList.remove('is-hidden');
          doneIcon?.classList.add('is-hidden');
        }, 1600);
      } catch {
        // Clipboard permission ignored
      }
    });

    // Motion Pause Toggle
    const motionBtn = document.getElementById('motionToggleBtn');
    const mPause = motionBtn?.querySelector('[data-icon-pause]');
    const mPlay = motionBtn?.querySelector('[data-icon-play]');
    let paused = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const syncMotion = () => {
      document.body.dataset.motion = paused ? 'paused' : 'active';
      motionBtn?.setAttribute('aria-pressed', String(paused));
      motionBtn?.setAttribute('aria-label', paused ? 'Resume indicator motion' : 'Pause indicator motion');
      mPause?.classList.toggle('is-hidden', paused);
      mPlay?.classList.toggle('is-hidden', !paused);
    };
    syncMotion();
    motionBtn?.addEventListener('click', () => {
      paused = !paused;
      syncMotion();
    });
  }

  document.addEventListener('DOMContentLoaded', () => {
    document.querySelectorAll('.os-option').forEach((btn) => {
      btn.addEventListener('click', () => renderPlatform(btn.dataset.os));
    });
    renderPlatform(activeOs);
    setupInteractions();
    syncReleaseApi();
  });
})();
