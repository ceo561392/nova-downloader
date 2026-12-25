export type NavTab =
  | "dashboard"
  | "downloads"
  | "tools"
  | "history"
  | "settings";

export type OutputFormat = "mp4" | "webm" | "mp3" | "wav";

export type VideoQuality =
  | "360p"
  | "480p"
  | "720p"
  | "1080p"
  | "1440p"
  | "2160p"
  | "audio";

export type DownloadStatus =
  | "queued"
  | "downloading"
  | "merging"
  | "paused"
  | "completed"
  | "failed"
  | "cancelled";

export type HardwareEncoder = "auto" | "nvenc" | "qsv" | "amf" | "cpu";

export type LanguageCode = "th" | "en";

export type ThemeMode = "dark" | "system";

export interface QualityOption {
  label: string;
  height: number;
  formatId: string;
  ext: string;
  estimatedSizeBytes: number | null;
  fps: number | null;
  vcodec: string | null;
}

export interface VideoMetadata {
  url: string;
  id: string;
  title: string;
  channel: string;
  durationSeconds: number | null;
  thumbnailUrl: string | null;
  availableQualities: QualityOption[];
  availableFormats: OutputFormat[];
  isDrmProtected: boolean;
}

export interface DownloadItem {
  id: string;
  url: string;
  title: string;
  channel: string;
  thumbnailUrl: string | null;
  quality: string;
  format: OutputFormat;
  status: DownloadStatus;
  progress: number;
  speedBytesPerSec: number;
  etaSeconds: number | null;
  downloadedBytes: number;
  totalBytes: number | null;
  outputDir: string;
  filePath: string | null;
  errorMessage: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface HistoryItem {
  id: string;
  url: string;
  title: string;
  channel: string;
  thumbnailUrl: string | null;
  quality: string;
  format: OutputFormat;
  fileSizeBytes: number;
  filePath: string;
  completedAt: string;
}

export interface DashboardStats {
  totalDownloads: number;
  activeDownloads: number;
  completedDownloads: number;
  totalDownloadedBytes: number;
}

export interface AppSettings {
  defaultDownloadDir: string;
  defaultQuality: string;
  defaultFormat: OutputFormat;
  maxConcurrentDownloads: number;
  bandwidthLimitKbps: number;
  theme: ThemeMode;
  language: LanguageCode;
  hardwareAcceleration: HardwareEncoder;
  clipboardDetection: boolean;
  minimizeToTray: boolean;
}

export interface DownloadProgressEvent {
  id: string;
  status: DownloadStatus;
  progress: number;
  speedBytesPerSec: number;
  etaSeconds: number | null;
  downloadedBytes: number;
  totalBytes: number | null;
  filePath: string | null;
  errorMessage: string | null;
}

export interface FfmpegProgressEvent {
  jobId: string;
  percent: number;
  speed: string;
  status: "running" | "completed" | "failed";
  outputPath: string | null;
  errorMessage: string | null;
}

export interface HardwareCapabilities {
  nvenc: boolean;
  qsv: boolean;
  amf: boolean;
  recommended: HardwareEncoder;
}

export interface SidecarIntegrityStatus {
  name: string;
  found: boolean;
  sha256: string | null;
  version: string | null;
}

export interface ToastItem {
  id: string;
  title: string;
  description?: string;
  variant: "default" | "success" | "error" | "info";
}
