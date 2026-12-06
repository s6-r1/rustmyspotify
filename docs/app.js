(() => {
  const REPO = 'yvs1n/rustmyspotify';
  const RELEASES_API = `https://api.github.com/repos/${REPO}/releases/latest`;
  const RELEASE_DL_BASE = `https://github.com/${REPO}/releases/latest/download`;

  const PLATFORM_DATA = {
    windows: {
      heading: 'Windows 10 / 11 (x64)',
      description:
        'Powered by Microsoft Edge WebView2 (preinstalled on modern Windows). Includes native taskbar thumbnail playback controls and Core Audio per-app volume control.',
      btnLabel: 'Download Win64 Zip',
      href: `${RELEASE_DL_BASE}/RustMySpotify-win64.zip`,
      altLabel: 'Direct .exe Binary',
      altHref: `${RELEASE_DL_BASE}/rustmyspotify.exe`,
      command: 'certutil -hashfile rustmyspotify.exe SHA256',
      runtime: 'WebView2 (system)',
      assetName: 'RustMySpotify-win64.zip',
      assetKeys: ['RustMySpotify-win64.zip', 'rustmyspotify.exe']
    },
    'macos-arm64': {
      heading: 'macOS Apple Silicon (ARM64)',
      description:
        'Built natively for M-series Macs using Apple WKWebView, native AppleScript folder selection, Terminal spotdl runner, and Mach-O self-updating.',
      btnLabel: 'Download macOS ARM64',
      href: `${RELEASE_DL_BASE}/RustMySpotify-macos-arm64.tar.gz`,
      altLabel: 'All Release Assets',
      altHref: `https://github.com/${REPO}/releases/latest`,
      command: 'tar -xzf RustMySpotify-macos-arm64.tar.gz && open RustMySpotify.app',
      runtime: 'WKWebView (system)',
      assetName: 'RustMySpotify-macos-arm64.tar.gz',
      assetKeys: ['RustMySpotify-macos-arm64.tar.gz', 'rustmyspotify-macos-arm64']
    },
    'macos-x64': {
      heading: 'macOS Intel (x86_64)',
      description:
        'Native x86_64 binary for Intel Macs powered by WKWebView with full dual-layer ad blocking and automatic GitHub release updates.',
      btnLabel: 'Download macOS Intel',
      href: `${RELEASE_DL_BASE}/RustMySpotify-macos-x64.tar.gz`,
      altLabel: 'All Release Assets',
      altHref: `https://github.com/${REPO}/releases/latest`,
      command: 'tar -xzf RustMySpotify-macos-x64.tar.gz && open RustMySpotify.app',
      runtime: 'WKWebView (system)',
      assetName: 'RustMySpotify-macos-x64.tar.gz',
      assetKeys: ['RustMySpotify-macos-x64.tar.gz', 'rustmyspotify-macos-x64']
    },
    'linux-x64': {
      heading: 'Linux Desktop (x86_64)',
      description:
        'Runs natively on X11 and Wayland desktops via GTK3 and WebKitGTK 4.1, complete with zenity/kdialog folder picker and automatic binary replacement.',
      btnLabel: 'Download Linux Tarball',
      href: `${RELEASE_DL_BASE}/RustMySpotify-linux-x64.tar.gz`,
      altLabel: 'All Release Assets',
      altHref: `https://github.com/${REPO}/releases/latest`,
      command: 'tar -xzf RustMySpotify-linux-x64.tar.gz && ./rustmyspotify',
      runtime: 'WebKitGTK 4.1 (system)',
      assetName: 'RustMySpotify-linux-x64.tar.gz',
      assetKeys: ['RustMySpotify-linux-x64.tar.gz', 'rustmyspotify-linux-x64']
    }
  };

  let activeOs = detectOperatingSystem();
  let latestTag = 'v0.2.0';
  let liveAssetsByName = {};

  function detectOperatingSystem() {
    const ua = navigator.userAgent.toLowerCase();
    const platform = (navigator.platform || '').toLowerCase();
    if (ua.includes('windows') || platform.startsWith('win')) return 'windows';
    if (ua.includes('mac') || platform.includes('mac')) {
      return ua.includes('arm') || ua.includes('apple') ? 'macos-arm64' : 'macos-x64';
    }
    if (ua.includes('linux')) return 'linux-x64';
    return 'windows';
  }

  function renderOsPanel(osKey) {
    activeOs = osKey in PLATFORM_DATA ? osKey : 'windows';
    const data = PLATFORM_DATA[activeOs];

    document.querySelectorAll('.os-tab').forEach((tab) => {
      const selected = tab.dataset.os === activeOs;
      tab.setAttribute('aria-selected', String(selected));
    });

    const primaryUrl = liveAssetsByName[data.assetKeys[0]] || data.href;
    const altUrl = (data.assetKeys[1] && liveAssetsByName[data.assetKeys[1]]) || data.altHref;

    document.getElementById('osHeading').textContent = data.heading;
    document.getElementById('osDescription').textContent = data.description;
    document.getElementById('osDownloadLink').textContent = data.btnLabel;
    document.getElementById('osDownloadLink').href = primaryUrl;
    document.getElementById('osAltLink').textContent = data.altLabel;
    document.getElementById('osAltLink').href = altUrl;
    document.getElementById('osCommandSnippet').textContent = data.command;
    document.getElementById('osRuntime').textContent = data.runtime;
    document.getElementById('osAssetName').textContent = data.assetName;
    document.getElementById('osTagLabel').textContent = latestTag;

    const heroBtn = document.getElementById('heroDownloadBtn');
    const heroLabel = document.getElementById('heroDownloadLabel');
    if (heroBtn && heroLabel) {
      heroBtn.href = primaryUrl;
      heroLabel.textContent = `${data.btnLabel} (${latestTag})`;
    }

    const navBtn = document.getElementById('navDownloadBtn');
    if (navBtn) navBtn.href = '#downloads';

    const hint = document.getElementById('detectedOsHint');
    if (hint) {
      hint.textContent = `Detected target: ${data.heading} • Latest tag: ${latestTag}`;
    }
  }

  async function hydrateLatestRelease() {
    try {
      const res = await fetch(RELEASES_API, {
        headers: { Accept: 'application/vnd.github+json' }
      });
      if (!res.ok) return;
      const payload = await res.json();
      if (payload.tag_name) {
        latestTag = payload.tag_name;
        document.querySelectorAll('[data-latest-version]').forEach((el) => {
          el.textContent = latestTag;
        });
      }
      if (Array.isArray(payload.assets)) {
        const mapped = {};
        for (const asset of payload.assets) {
          if (asset.name && asset.browser_download_url) {
            mapped[asset.name] = asset.browser_download_url;
          }
        }
        liveAssetsByName = mapped;
      }
      renderOsPanel(activeOs);
    } catch {
      // Static fallback URLs remain active when offline or rate-limited.
    }
  }

  function setupScrollReveals() {
    const items = document.querySelectorAll('.reveal');
    if (!('IntersectionObserver' in window)) {
      items.forEach((el) => el.classList.add('is-visible'));
      return;
    }

    const observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) {
            entry.target.classList.add('is-visible');
            observer.unobserve(entry.target);
          }
        }
      },
      { threshold: 0.14 }
    );

    items.forEach((el) => observer.observe(el));
  }

  function setupInteractivePreviews() {
    const slider = document.getElementById('interactiveVolumeSlider');
    const readout = document.getElementById('mixerReadout');
    const frameMirror = document.getElementById('frameVolumeMirror');

    if (slider && readout && frameMirror) {
      slider.addEventListener('input', () => {
        const val = `${slider.value}%`;
        readout.textContent = val;
        frameMirror.textContent = val;
      });
    }

    const playBtn = document.getElementById('demoPlayBtn');
    const prevBtn = document.getElementById('demoPrevBtn');
    const nextBtn = document.getElementById('demoNextBtn');
    const playbackState = document.getElementById('demoPlaybackState');

    const tracks = [
      'Oxidized Waves — Live Stream',
      'Rust Compilation Beats — Zero Bloat',
      'Native Core Audio — Low Overhead'
    ];
    let trackIndex = 0;
    let isPlaying = true;

    const updateTrackText = () => {
      if (!playbackState) return;
      const prefix = isPlaying ? 'Playing' : 'Paused';
      playbackState.textContent = `${prefix} • ${tracks[trackIndex]}`;
    };

    playBtn?.addEventListener('click', () => {
      isPlaying = !isPlaying;
      updateTrackText();
    });

    prevBtn?.addEventListener('click', () => {
      trackIndex = (trackIndex - 1 + tracks.length) % tracks.length;
      isPlaying = true;
      updateTrackText();
    });

    nextBtn?.addEventListener('click', () => {
      trackIndex = (trackIndex + 1) % tracks.length;
      isPlaying = true;
      updateTrackText();
    });

    // Motion pause control with blur swap
    const motionBtn = document.getElementById('motionToggleBtn');
    const pauseIcon = motionBtn?.querySelector('[data-icon-pause]');
    const playIcon = motionBtn?.querySelector('[data-icon-play]');
    let paused = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

    const syncMotionState = () => {
      document.body.dataset.motion = paused ? 'paused' : 'active';
      motionBtn?.setAttribute('aria-pressed', String(paused));
      motionBtn?.setAttribute(
        'aria-label',
        paused ? 'Resume page animations' : 'Pause page animations'
      );
      pauseIcon?.classList.toggle('is-hidden', paused);
      playIcon?.classList.toggle('is-hidden', !paused);
    };

    syncMotionState();
    motionBtn?.addEventListener('click', () => {
      paused = !paused;
      syncMotionState();
    });
  }

  document.addEventListener('DOMContentLoaded', () => {
    document.querySelectorAll('.os-tab').forEach((tab) => {
      tab.addEventListener('click', () => renderOsPanel(tab.dataset.os));
    });

    renderOsPanel(activeOs);
    setupScrollReveals();
    setupInteractivePreviews();
    hydrateLatestRelease();
  });
})();
