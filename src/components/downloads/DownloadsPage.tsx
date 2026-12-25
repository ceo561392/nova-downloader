import {
  Pause,
  Play,
  X,
  RotateCcw,
  FolderOpen,
  ExternalLink,
  Trash2,
  DownloadCloud,
  Film,
} from "lucide-react";
import { Card } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { ProgressBar } from "@/components/ui/progress";
import { useAppStore } from "@/store/useAppStore";
import { getTranslations } from "@/i18n/translations";
import { api } from "@/lib/tauri";
import { formatBytes, formatEta, formatSpeed } from "@/lib/utils";
import type { DownloadItem } from "@/types";

export function DownloadsPage() {
  const downloads = useAppStore((s) => s.downloads);
  const language = useAppStore((s) => s.settings.language);
  const refreshDownloads = useAppStore((s) => s.refreshDownloads);
  const addToast = useAppStore((s) => s.addToast);
  const t = getTranslations(language);

  const runAction = async (fn: () => Promise<unknown>, label: string) => {
    try {
      await fn();
      await refreshDownloads();
    } catch (err) {
      addToast({
        title: label,
        description: String(err),
        variant: "error",
      });
    }
  };

  const getStatusVariant = (status: DownloadItem["status"]) => {
    switch (status) {
      case "completed":
        return "emerald" as const;
      case "downloading":
      case "merging":
        return "cyan" as const;
      case "paused":
      case "queued":
        return "amber" as const;
      case "failed":
      case "cancelled":
        return "red" as const;
    }
  };

  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-5">
      <div>
        <h2 className="text-2xl font-semibold tracking-tight text-[#FAFAFA]">
          {t.downloads.title}
        </h2>
        <p className="mt-1 text-sm text-[#A1A1AA]">{t.downloads.subtitle}</p>
      </div>

      {downloads.length === 0 ? (
        <Card className="flex flex-col items-center justify-center py-16 text-center">
          <div className="flex h-12 w-12 items-center justify-center rounded-2xl bg-white/[0.05] text-[#A1A1AA]">
            <DownloadCloud className="h-6 w-6" />
          </div>
          <h3 className="mt-4 text-sm font-semibold text-[#FAFAFA]">
            {t.downloads.emptyTitle}
          </h3>
          <p className="mt-1 text-xs text-[#A1A1AA]">{t.downloads.emptyDesc}</p>
        </Card>
      ) : (
        <div className="flex flex-col gap-3">
          {downloads.map((item) => (
            <Card key={item.id} className="p-4">
              <div className="flex flex-col gap-4 sm:flex-row sm:items-center">
                {/* Thumbnail */}
                <div className="relative h-20 w-36 shrink-0 overflow-hidden rounded-xl border border-white/[0.08] bg-[#09090B]">
                  {item.thumbnailUrl ? (
                    <img
                      src={item.thumbnailUrl}
                      alt={item.title}
                      className="h-full w-full object-cover"
                    />
                  ) : (
                    <div className="flex h-full w-full items-center justify-center text-[#A1A1AA]">
                      <Film className="h-6 w-6 opacity-40" />
                    </div>
                  )}
                </div>

                {/* Info & Progress */}
                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <h3 className="truncate text-sm font-semibold text-[#FAFAFA]">
                      {item.title}
                    </h3>
                    <Badge variant="cyan">{item.quality}</Badge>
                    <Badge>{item.format.toUpperCase()}</Badge>
                    <Badge variant={getStatusVariant(item.status)}>
                      {t.downloads.status[item.status]}
                    </Badge>
                  </div>

                  <div className="mt-2.5">
                    <ProgressBar
                      value={item.progress}
                      indeterminate={item.status === "merging"}
                    />
                  </div>

                  <div className="mt-2 flex flex-wrap items-center justify-between gap-2 text-xs text-[#A1A1AA]">
                    <div className="flex items-center gap-3 font-mono">
                      <span className="text-[#FAFAFA]">
                        {item.progress.toFixed(1)}%
                      </span>
                      <span>
                        {formatBytes(item.downloadedBytes)} /{" "}
                        {formatBytes(item.totalBytes)}
                      </span>
                    </div>

                    <div className="flex items-center gap-4 font-mono">
                      {item.status === "downloading" && (
                        <>
                          <span className="text-[#10B981]">
                            {formatSpeed(item.speedBytesPerSec)}
                          </span>
                          <span>
                            {t.downloads.etaRemaining}:{" "}
                            {formatEta(item.etaSeconds)}
                          </span>
                        </>
                      )}
                      {item.errorMessage && (
                        <span className="text-red-400 line-clamp-1">
                          {item.errorMessage}
                        </span>
                      )}
                    </div>
                  </div>
                </div>

                {/* Controls */}
                <div className="flex shrink-0 items-center gap-1.5">
                  {(item.status === "downloading" || item.status === "queued") && (
                    <Button
                      size="icon"
                      variant="secondary"
                      title={t.downloads.pause}
                      onClick={() =>
                        void runAction(
                          () => api.pauseDownload(item.id),
                          t.downloads.pause
                        )
                      }
                    >
                      <Pause className="h-4 w-4" />
                    </Button>
                  )}

                  {item.status === "paused" && (
                    <Button
                      size="icon"
                      variant="primary"
                      title={t.downloads.resume}
                      onClick={() =>
                        void runAction(
                          () => api.resumeDownload(item.id),
                          t.downloads.resume
                        )
                      }
                    >
                      <Play className="h-4 w-4" />
                    </Button>
                  )}

                  {(item.status === "downloading" ||
                    item.status === "queued" ||
                    item.status === "paused") && (
                    <Button
                      size="icon"
                      variant="danger"
                      title={t.downloads.cancel}
                      onClick={() =>
                        void runAction(
                          () => api.cancelDownload(item.id),
                          t.downloads.cancel
                        )
                      }
                    >
                      <X className="h-4 w-4" />
                    </Button>
                  )}

                  {(item.status === "failed" || item.status === "cancelled") && (
                    <Button
                      size="icon"
                      variant="secondary"
                      title={t.downloads.retry}
                      onClick={() =>
                        void runAction(
                          () => api.retryDownload(item.id),
                          t.downloads.retry
                        )
                      }
                    >
                      <RotateCcw className="h-4 w-4" />
                    </Button>
                  )}

                  {item.status === "completed" && item.filePath && (
                    <>
                      <Button
                        size="icon"
                        variant="secondary"
                        title={t.downloads.openFile}
                        onClick={() =>
                          void api.openDownloadedFile(item.filePath!)
                        }
                      >
                        <ExternalLink className="h-4 w-4" />
                      </Button>
                      <Button
                        size="icon"
                        variant="secondary"
                        title={t.downloads.openFolder}
                        onClick={() =>
                          void api.openContainingFolder(item.filePath!)
                        }
                      >
                        <FolderOpen className="h-4 w-4" />
                      </Button>
                    </>
                  )}

                  {(item.status === "completed" ||
                    item.status === "failed" ||
                    item.status === "cancelled") && (
                    <Button
                      size="icon"
                      variant="ghost"
                      title={t.downloads.remove}
                      onClick={() =>
                        void runAction(
                          () => api.removeDownload(item.id),
                          t.downloads.remove
                        )
                      }
                    >
                      <Trash2 className="h-4 w-4" />
                    </Button>
                  )}
                </div>
              </div>
            </Card>
          ))}
        </div>
      )}
    </div>
  );
}
