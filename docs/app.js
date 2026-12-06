(() => {
  const apiUrl = 'https://api.github.com/repos/yvs1n/rustmyspotify/releases/latest';
  const downloadBtn = document.getElementById('download-btn');
  const downloadLabel = document.getElementById('download-label');
  const releaseMeta = document.getElementById('release-meta');
  const checksumsLink = document.getElementById('checksums-link');

  if (!downloadBtn || !downloadLabel || !releaseMeta) return;

  fetch(apiUrl, { headers: { Accept: 'application/vnd.github+json' } })
    .then((res) => (res.ok ? res.json() : null))
    .then((release) => {
      if (!release || !release.tag_name) return;

      const assets = Array.isArray(release.assets) ? release.assets : [];
      const zipAsset = assets.find((a) => /win64\.zip$/i.test(a.name || ''));
      const exeAsset = assets.find((a) => /\.exe$/i.test(a.name || ''));
      const sumsAsset = assets.find((a) => /SHA256SUMS\.txt$/i.test(a.name || ''));
      const primary = zipAsset || exeAsset;

      if (primary && typeof primary.browser_download_url === 'string') {
        downloadBtn.href = primary.browser_download_url;
        const mb = primary.size ? ` (${(primary.size / (1024 * 1024)).toFixed(1)} MB)` : '';
        downloadLabel.textContent = `Download ${release.tag_name}${mb}`;
      } else {
        downloadLabel.textContent = `Download ${release.tag_name} for Windows`;
      }

      if (sumsAsset && checksumsLink && typeof sumsAsset.browser_download_url === 'string') {
        checksumsLink.href = sumsAsset.browser_download_url;
      }

      const published = release.published_at
        ? new Date(release.published_at).toLocaleDateString(undefined, {
            year: 'numeric',
            month: 'short',
            day: 'numeric',
          })
        : '';
      releaseMeta.textContent = `Latest release ${release.tag_name}${published ? ` (${published})` : ''} \u2022 Windows 10/11 x64 \u2022 SHA-256 verified`;
    })
    .catch(() => {
      // Graceful fallback keeps the default /releases/latest link active
    });
})();
