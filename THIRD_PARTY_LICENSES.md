# Third-Party Licenses & Distribution Requirements

Nova Downloader bundles or links against the following open-source projects. When distributing the Windows NSIS installer, include this file alongside the application license.

## 1. Tauri 2 (`tauri`, `tauri-plugin-*`)
- **License**: MIT OR Apache-2.0
- **Source**: https://github.com/tauri-apps/tauri

## 2. FFmpeg & FFprobe (Bundled Sidecar)
- **License**: LGPL v2.1+ or GPL v3 (depending on the build configuration chosen in `scripts/setup-sidecars.ps1`)
- **Distribution Requirements**:
  - The default `ffmpeg-release-essentials` build from gyan.dev is licensed under **GPL v3**.
  - If you distribute a GPL v3 FFmpeg binary, you must provide access to the exact FFmpeg source code or build configuration and comply with GPL v3 terms.
  - For proprietary/non-GPL commercial distribution, compile or bundle an **LGPL-only** FFmpeg build (without `--enable-gpl` / `--enable-nonfree`) and include the LGPL v2.1 license text.
- **Source**: https://ffmpeg.org/legal.html

## 3. yt-dlp (Bundled Sidecar)
- **License**: The Unlicense (Public Domain)
- **Compliance Notice**: Nova Downloader uses `yt-dlp` strictly for authorized media downloads, personal videos, and permitted content. It does not implement DRM circumvention.
- **Source**: https://github.com/yt-dlp/yt-dlp

## 4. SQLite (`rusqlite` with `bundled` feature)
- **License**: Public Domain (SQLite) / MIT (`rusqlite`)
- **Source**: https://www.sqlite.org/copyright.html

## 5. Frontend & Rust Libraries
- **React / React DOM**: MIT
- **Tailwind CSS / Lucide React / Framer Motion / Zustand / Radix UI**: MIT
- **Tokio / Serde / thiserror / tracing / reqwest / url / regex / sha2**: MIT OR Apache-2.0
