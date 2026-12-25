import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { readText } from "@tauri-apps/plugin-clipboard-manager";
import { openPath, revealItemInDir } from "@tauri-apps/plugin-opener";
import type {
  AppSettings,
  DashboardStats,
  DownloadItem,
  DownloadProgressEvent,
  FfmpegProgressEvent,
  HardwareCapabilities,
  HistoryItem,
  OutputFormat,
  SidecarIntegrityStatus,
  VideoMetadata,
} from "@/types";

export const api = {
  // Media & Metadata
  fetchMetadata: (url: string) =>
    invoke<VideoMetadata>("fetch_video_metadata", { url }),

  verifySidecars: () =>
    invoke<SidecarIntegrityStatus[]>("verify_sidecar_integrity"),

  // Downloads & Queue
  enqueueDownload: (payload: {
    url: string;
    title: string;
    channel: string;
    thumbnailUrl: string | null;
    quality: string;
    formatId: string | null;
    format: OutputFormat;
    outputDir: string;
    estimatedSizeBytes: number | null;
  }) => invoke<DownloadItem>("enqueue_download", { request: payload }),

  listDownloads: () => invoke<DownloadItem[]>("list_downloads"),
  pauseDownload: (id: string) => invoke<void>("pause_download", { id }),
  resumeDownload: (id: string) => invoke<void>("resume_download", { id }),
  cancelDownload: (id: string) => invoke<void>("cancel_download", { id }),
  retryDownload: (id: string) => invoke<void>("retry_download", { id }),
  removeDownload: (id: string) => invoke<void>("remove_download", { id }),

  // History & Stats
  listHistory: (search?: string) =>
    invoke<HistoryItem[]>("list_history", { search: search || null }),
  deleteHistoryItem: (id: string) => invoke<void>("delete_history_item", { id }),
  clearHistory: () => invoke<void>("clear_history"),
  getDashboardStats: () => invoke<DashboardStats>("get_dashboard_stats"),

  // Settings
  getSettings: () => invoke<AppSettings>("get_settings"),
  saveSettings: (settings: AppSettings) =>
    invoke<AppSettings>("save_settings", { settings }),
  checkForUpdates: () =>
    invoke<{ available: boolean; latestVersion: string; message: string }>(
      "check_for_updates"
    ),

  // FFmpeg Video Tools
  detectHardwareEncoders: () =>
    invoke<HardwareCapabilities>("detect_hardware_encoders"),

  convertVideo: (payload: {
    inputPath: string;
    outputDir: string;
    targetFormat: "mp4" | "webm" | "mkv" | "mov";
  }) => invoke<string>("convert_video", { request: payload }),

  extractAudio: (payload: {
    inputPath: string;
    outputDir: string;
    format: "mp3" | "wav";
  }) => invoke<string>("extract_audio", { request: payload }),

  trimVideo: (payload: {
    inputPath: string;
    outputDir: string;
    startTime: string;
    endTime: string;
  }) => invoke<string>("trim_video", { request: payload }),

  convertAspectRatio: (payload: {
    inputPath: string;
    outputDir: string;
    aspectRatio: "9:16" | "1:1" | "16:9";
    blurredBackground: boolean;
  }) => invoke<string>("convert_aspect_ratio", { request: payload }),

  compressVideo: (payload: {
    inputPath: string;
    outputDir: string;
    crf: number;
  }) => invoke<string>("compress_video", { request: payload }),

  // OS & File Utilities (Tauri 2 Plugins)
  pickDirectory: async (defaultPath?: string): Promise<string | null> => {
    const selected = await openDialog({
      directory: true,
      multiple: false,
      defaultPath: defaultPath || undefined,
    });
    return typeof selected === "string" ? selected : null;
  },

  pickVideoFile: async (): Promise<string | null> => {
    const selected = await openDialog({
      directory: false,
      multiple: false,
      filters: [
        {
          name: "Video Files",
          extensions: ["mp4", "webm", "mkv", "mov", "avi", "m4v"],
        },
      ],
    });
    return typeof selected === "string" ? selected : null;
  },

  readClipboardText: async (): Promise<string> => {
    try {
      return (await readText()) ?? "";
    } catch {
      return "";
    }
  },

  openDownloadedFile: (filePath: string) => openPath(filePath),
  openContainingFolder: (filePath: string) => revealItemInDir(filePath),

  // Event Listeners
  onDownloadProgress: (
    cb: (event: DownloadProgressEvent) => void
  ): Promise<UnlistenFn> =>
    listen<DownloadProgressEvent>("download-progress", (e) => cb(e.payload)),

  onFfmpegProgress: (
    cb: (event: FfmpegProgressEvent) => void
  ): Promise<UnlistenFn> =>
    listen<FfmpegProgressEvent>("ffmpeg-progress", (e) => cb(e.payload)),
};
