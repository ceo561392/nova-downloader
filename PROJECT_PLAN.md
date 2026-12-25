# Nova Downloader — Project Plan

## Overview
**Nova Downloader** is a production-ready Windows 10/11 desktop video download manager and media toolkit built with **Rust + Tauri 2 + React + TypeScript + Tailwind CSS + SQLite + Tokio**, bundling `yt-dlp`, `ffmpeg`, and `ffprobe` as verified Tauri sidecars for authorized media downloads, personal videos, and permitted content.

## Architecture Summary
- **Frontend**: React 18, TypeScript, Vite, Tailwind CSS, Shadcn UI primitives, Lucide React icons, Framer Motion, Zustand.
- **Backend**: Rust (2021 edition), Tauri 2, Tokio async runtime, `rusqlite` (bundled SQLite with WAL), `thiserror`, `tracing`.
- **Sidecars**: `yt-dlp`, `ffmpeg`, `ffprobe` invoked strictly via argument arrays (zero shell interpolation) with SHA-256 verification.
- **Installer**: Windows NSIS standalone installer (`tauri.conf.json` -> `bundle.targets = ["nsis"]`) requiring no user installation of Rust, Node.js, Python, or FFmpeg.

## Development Phases

### Phase 1: Project Initialization & Complete UI/UX
- [x] Initialize workspace structure, Vite, TypeScript, Tailwind CSS, Shadcn UI, Vitest configs
- [x] Implement design system (`#09090B`, `#101014`, `#18181B`, `#10B981`, `#06B6D4`) & bilingual i18n (Thai / English)
- [x] Build custom frameless Windows 11 title bar, sidebar navigation, clipboard consent banner, toast system
- [x] Build Dashboard, Downloads, Video Tools, History, and Settings pages with skeleton loading, empty states, and micro-interactions

### Phase 2: Rust Backend, Metadata Extraction & Authorized Media Download
- [x] Configure `Cargo.toml`, `tauri.conf.json`, and minimal `capabilities/default.json`
- [x] Implement `AppError` (`thiserror`), structured `tracing`, URL validation, filename sanitization, binary SHA-256 verification
- [x] Implement `metadata.rs` (`yt-dlp --dump-single-json`, DRM filtering, available-only format/quality extraction)
- [x] Implement `downloader.rs` (real-time stdout progress parsing, Tauri event emission, pause/resume with `.part` files, bandwidth limiting)

### Phase 3: Download Queue, SQLite Database, History & Settings
- [x] Implement SQLite connection manager (WAL mode) and schema migrations (`downloads`, `history`, `settings`)
- [x] Implement Tokio `Semaphore`-backed `queue.rs` with configurable concurrency, duplicate detection, retry, and startup recovery
- [x] Implement Tauri commands (`media.rs`, `downloads.rs`, `history.rs`, `settings.rs`) and system tray / graceful shutdown

### Phase 4: FFmpeg Video Processing Integration
- [x] Implement hardware encoder probing (`h264_nvenc`, `h264_qsv`, `h264_amf`) with automatic `libx264` CPU fallback
- [x] Implement merge, audio extraction (MP3/WAV), format conversion, start/end trimming, 9:16 / 1:1 / 16:9 aspect ratio conversion with optional blurred background, and video compression
- [x] Implement `converter.rs` Tauri commands with real-time `ffmpeg-progress` events

### Phase 5: Optimization, Security Review, Automated Tests & Windows Installer
- [x] Write Rust unit/integration tests and Vitest frontend tests
- [x] Create PowerShell sidecar setup & SHA-256 verification script (`scripts/setup-sidecars.ps1`)
- [x] Write comprehensive Thai `README.md`, troubleshooting guide, and `THIRD_PARTY_LICENSES.md`
- [x] Run available local static/syntax/JSON verification checks and package complete workspace
