import { create } from "zustand";
import type {
  AppSettings,
  DashboardStats,
  DownloadItem,
  DownloadProgressEvent,
  HistoryItem,
  LanguageCode,
  NavTab,
  ToastItem,
} from "@/types";
import { api } from "@/lib/tauri";

interface AppState {
  activeTab: NavTab;
  settings: AppSettings;
  downloads: DownloadItem[];
  history: HistoryItem[];
  stats: DashboardStats;
  toasts: ToastItem[];
  clipboardCandidateUrl: string | null;
  lastDismissedClipboardUrl: string | null;
  initialized: boolean;

  setActiveTab: (tab: NavTab) => void;
  setLanguage: (lang: LanguageCode) => void;
  addToast: (toast: Omit<ToastItem, "id">) => void;
  dismissToast: (id: string) => void;
  setClipboardCandidate: (url: string | null) => void;
  dismissClipboardCandidate: (url: string) => void;

  bootstrap: () => Promise<void>;
  refreshDownloads: () => Promise<void>;
  refreshHistory: (search?: string) => Promise<void>;
  refreshStats: () => Promise<void>;
  updateSettings: (next: AppSettings) => Promise<void>;
  applyDownloadProgress: (evt: DownloadProgressEvent) => void;
  upsertDownload: (item: DownloadItem) => void;
}

const DEFAULT_SETTINGS: AppSettings = {
  defaultDownloadDir: "",
  defaultQuality: "1080p",
  defaultFormat: "mp4",
  maxConcurrentDownloads: 3,
  bandwidthLimitKbps: 0,
  theme: "dark",
  language: "th",
  hardwareAcceleration: "auto",
  clipboardDetection: true,
  minimizeToTray: true,
};

const DEFAULT_STATS: DashboardStats = {
  totalDownloads: 0,
  activeDownloads: 0,
  completedDownloads: 0,
  totalDownloadedBytes: 0,
};

export const useAppStore = create<AppState>((set, get) => ({
  activeTab: "dashboard",
  settings: DEFAULT_SETTINGS,
  downloads: [],
  history: [],
  stats: DEFAULT_STATS,
  toasts: [],
  clipboardCandidateUrl: null,
  lastDismissedClipboardUrl: null,
  initialized: false,

  setActiveTab: (tab) => set({ activeTab: tab }),

  setLanguage: (lang) => {
    const next = { ...get().settings, language: lang };
    set({ settings: next });
    void api.saveSettings(next).catch(() => {});
  },

  addToast: (toast) => {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
    set((state) => ({ toasts: [...state.toasts.slice(-3), { ...toast, id }] }));
    setTimeout(() => {
      get().dismissToast(id);
    }, 4500);
  },

  dismissToast: (id) =>
    set((state) => ({ toasts: state.toasts.filter((t) => t.id !== id) })),

  setClipboardCandidate: (url) => set({ clipboardCandidateUrl: url }),

  dismissClipboardCandidate: (url) =>
    set({ clipboardCandidateUrl: null, lastDismissedClipboardUrl: url }),

  bootstrap: async () => {
    try {
      const [settings, downloads, history, stats] = await Promise.all([
        api.getSettings(),
        api.listDownloads(),
        api.listHistory(),
        api.getDashboardStats(),
      ]);
      set({ settings, downloads, history, stats, initialized: true });
    } catch {
      set({ initialized: true });
    }
  },

  refreshDownloads: async () => {
    const downloads = await api.listDownloads();
    set({ downloads });
  },

  refreshHistory: async (search) => {
    const history = await api.listHistory(search);
    set({ history });
  },

  refreshStats: async () => {
    const stats = await api.getDashboardStats();
    set({ stats });
  },

  updateSettings: async (next) => {
    const saved = await api.saveSettings(next);
    set({ settings: saved });
  },

  upsertDownload: (item) =>
    set((state) => {
      const exists = state.downloads.some((d) => d.id === item.id);
      return {
        downloads: exists
          ? state.downloads.map((d) => (d.id === item.id ? item : d))
          : [item, ...state.downloads],
      };
    }),

  applyDownloadProgress: (evt) => {
    set((state) => ({
      downloads: state.downloads.map((d) =>
        d.id === evt.id
          ? {
              ...d,
              status: evt.status,
              progress: evt.progress,
              speedBytesPerSec: evt.speedBytesPerSec,
              etaSeconds: evt.etaSeconds,
              downloadedBytes: evt.downloadedBytes,
              totalBytes: evt.totalBytes ?? d.totalBytes,
              filePath: evt.filePath ?? d.filePath,
              errorMessage: evt.errorMessage,
            }
          : d
      ),
    }));

    if (evt.status === "completed" || evt.status === "failed" || evt.status === "cancelled") {
      void get().refreshStats();
      if (evt.status === "completed") {
        void get().refreshHistory();
      }
    }
  },
}));
