import React, { useEffect, useMemo, useState } from "react";
import {
  ClipboardPaste,
  Search,
  FolderOpen,
  Download,
  Clock,
  HardDrive,
  User,
  Film,
  Activity,
  CheckCircle2,
  Database,
  Link2,
  AlertTriangle,
  Loader2,
} from "lucide-react";
import { Card } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Badge } from "@/components/ui/badge";
import { Skeleton } from "@/components/ui/skeleton";
import { useAppStore } from "@/store/useAppStore";
import { getTranslations } from "@/i18n/translations";
import { api } from "@/lib/tauri";
import { formatBytes, formatDuration, isValidMediaUrl } from "@/lib/utils";
import type { OutputFormat, VideoMetadata } from "@/types";

interface DashboardPageProps {
  externalUrl: string | null;
  onConsumeExternalUrl: () => void;
}

export function DashboardPage({
  externalUrl,
  onConsumeExternalUrl,
}: DashboardPageProps) {
  const settings = useAppStore((s) => s.settings);
  const stats = useAppStore((s) => s.stats);
  const addToast = useAppStore((s) => s.addToast);
  const upsertDownload = useAppStore((s) => s.upsertDownload);
  const setActiveTab = useAppStore((s) => s.setActiveTab);

  const t = getTranslations(settings.language);

  const [url, setUrl] = useState("");
  const [isDragging, setIsDragging] = useState(false);
  const [isAnalyzing, setIsAnalyzing] = useState(false);
  const [isEnqueuing, setIsEnqueuing] = useState(false);
  const [metadata, setMetadata] = useState<VideoMetadata | null>(null);
  const [selectedQuality, setSelectedQuality] = useState<string>("");
  const [selectedFormat, setSelectedFormat] = useState<OutputFormat>(
    settings.defaultFormat
  );
  const [saveDir, setSaveDir] = useState<string>(settings.defaultDownloadDir);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  useEffect(() => {
    if (settings.defaultDownloadDir && !saveDir) {
      setSaveDir(settings.defaultDownloadDir);
    }
  }, [settings.defaultDownloadDir, saveDir]);

  useEffect(() => {
    if (externalUrl) {
      setUrl(externalUrl);
      onConsumeExternalUrl();
      void handleAnalyze(externalUrl);
    }
  }, [externalUrl]);

  const isAudioFormat = selectedFormat === "mp3" || selectedFormat === "wav";

  const activeQualityObj = useMemo(() => {
    if (!metadata || isAudioFormat) return null;
    return (
      metadata.availableQualities.find((q) => q.label === selectedQuality) ??
      metadata.availableQualities[0] ??
      null
    );
  }, [metadata, selectedQuality, isAudioFormat]);

  const handlePaste = async () => {
    const text = await api.readClipboardText();
    if (text.trim()) {
      setUrl(text.trim());
      setErrorMsg(null);
    }
  };

  const handleAnalyze = async (overrideUrl?: string) => {
    const targetUrl = (overrideUrl ?? url).trim();
    if (!isValidMediaUrl(targetUrl)) {
      setErrorMsg(t.dashboard.invalidUrl);
      return;
    }

    setErrorMsg(null);
    setIsAnalyzing(true);
    setMetadata(null);

    try {
      const meta = await api.fetchMetadata(targetUrl);
      if (meta.isDrmProtected) {
        setErrorMsg(t.dashboard.drmBlocked);
        setMetadata(null);
        return;
      }

      setMetadata(meta);

      // Select preferred default quality if actually available, else highest available
      const defaultMatch = meta.availableQualities.find(
        (q) => q.label === settings.defaultQuality
      );
      if (defaultMatch) {
        setSelectedQuality(defaultMatch.label);
      } else if (meta.availableQualities.length > 0) {
        setSelectedQuality(meta.availableQualities[0].label);
      } else {
        setSelectedQuality("audio");
      }

      if (meta.availableFormats.includes(settings.defaultFormat)) {
        setSelectedFormat(settings.defaultFormat);
      } else if (meta.availableFormats.length > 0) {
        setSelectedFormat(meta.availableFormats[0]);
      }
    } catch (err) {
      const message = typeof err === "string" ? err : String(err);
      setErrorMsg(message);
      addToast({
        title: t.dashboard.analyze,
        description: message,
        variant: "error",
      });
    } finally {
      setIsAnalyzing(false);
    }
  };

  const handleBrowseDir = async () => {
    const picked = await api.pickDirectory(saveDir || undefined);
    if (picked) {
      setSaveDir(picked);
    }
  };

  const handleDownload = async () => {
    if (!metadata) return;
    setIsEnqueuing(true);
    try {
      const item = await api.enqueueDownload({
        url: metadata.url,
        title: metadata.title,
        channel: metadata.channel,
        thumbnailUrl: metadata.thumbnailUrl,
        quality: isAudioFormat ? "audio" : activeQualityObj?.label ?? "best",
        formatId: isAudioFormat ? null : activeQualityObj?.formatId ?? null,
        format: selectedFormat,
        outputDir: saveDir || settings.defaultDownloadDir,
        estimatedSizeBytes: activeQualityObj?.estimatedSizeBytes ?? null,
      });
      upsertDownload(item);
      addToast({
        title: t.dashboard.downloadNow,
        description: metadata.title,
        variant: "success",
      });
      setActiveTab("downloads");
    } catch (err) {
      const message = typeof err === "string" ? err : String(err);
      addToast({
        title: t.dashboard.downloadNow,
        description: message,
        variant: "error",
      });
    } finally {
      setIsEnqueuing(false);
    }
  };

  const handleDrop = (e: React.DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    setIsDragging(false);
    const dropped =
      e.dataTransfer.getData("text/uri-list") ||
      e.dataTransfer.getData("text/plain");
    if (dropped && dropped.trim()) {
      const firstLine = dropped.trim().split(/\r?\n/)[0];
      setUrl(firstLine);
      void handleAnalyze(firstLine);
    }
  };

  const statCards = [
    {
      label: t.dashboard.statsTotal,
      value: stats.totalDownloads.toLocaleString(),
      icon: Download,
      accent: "text-[#10B981]",
    },
    {
      label: t.dashboard.statsActive,
      value: stats.activeDownloads.toLocaleString(),
      icon: Activity,
      accent: "text-[#06B6D4]",
    },
    {
      label: t.dashboard.statsCompleted,
      value: stats.completedDownloads.toLocaleString(),
      icon: CheckCircle2,
      accent: "text-[#10B981]",
    },
    {
      label: t.dashboard.statsTotalSize,
      value: formatBytes(stats.totalDownloadedBytes),
      icon: Database,
      accent: "text-[#06B6D4]",
    },
  ];

  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-6">
      {/* Header */}
      <div>
        <h2 className="text-2xl font-semibold tracking-tight text-[#FAFAFA]">
          {t.dashboard.title}
        </h2>
        <p className="mt-1 text-sm text-[#A1A1AA]">{t.dashboard.subtitle}</p>
      </div>

      {/* URL Input & Drag-and-Drop Card */}
      <Card
        onDragOver={(e) => {
          e.preventDefault();
          setIsDragging(true);
        }}
        onDragLeave={() => setIsDragging(false)}
        onDrop={handleDrop}
        className={`relative p-5 transition-all ${
          isDragging
            ? "border-[#10B981] bg-[#10B981]/[0.06] ring-2 ring-[#10B981]/30"
            : ""
        }`}
      >
        <div className="flex flex-col gap-3 sm:flex-row">
          <div className="relative flex-1">
            <Link2 className="pointer-events-none absolute left-3.5 top-1/2 h-4 w-4 -translate-y-1/2 text-[#A1A1AA]" />
            <Input
              value={url}
              onChange={(e) => {
                setUrl(e.target.value);
                if (errorMsg) setErrorMsg(null);
              }}
              onKeyDown={(e) => {
                if (e.key === "Enter" && !isAnalyzing) {
                  void handleAnalyze();
                }
              }}
              placeholder={t.dashboard.urlPlaceholder}
              className="h-12 pl-10 text-sm"
            />
          </div>

          <div className="flex gap-2">
            <Button
              type="button"
              variant="secondary"
              size="lg"
              className="h-12"
              onClick={handlePaste}
            >
              <ClipboardPaste className="h-4 w-4" />
              {t.dashboard.paste}
            </Button>
            <Button
              type="button"
              variant="primary"
              size="lg"
              className="h-12 min-w-[130px]"
              disabled={isAnalyzing || !url.trim()}
              onClick={() => void handleAnalyze()}
            >
              {isAnalyzing ? (
                <>
                  <Loader2 className="h-4 w-4 animate-spin" />
                  {t.dashboard.analyzing}
                </>
              ) : (
                <>
                  <Search className="h-4 w-4" />
                  {t.dashboard.analyze}
                </>
              )}
            </Button>
          </div>
        </div>

        {errorMsg && (
          <div className="mt-3 flex items-center gap-2 rounded-xl border border-red-500/25 bg-red-500/10 px-3.5 py-2.5 text-xs text-red-300">
            <AlertTriangle className="h-4 w-4 shrink-0 text-red-400" />
            <span>{errorMsg}</span>
          </div>
        )}
      </Card>

      {/* Video Preview / Loading / Empty State */}
      {isAnalyzing ? (
        <Card className="p-5">
          <div className="grid grid-cols-1 gap-6 md:grid-cols-12">
            <Skeleton className="aspect-video w-full md:col-span-5" />
            <div className="flex flex-col justify-between gap-4 md:col-span-7">
              <div className="space-y-2.5">
                <Skeleton className="h-6 w-4/5" />
                <Skeleton className="h-4 w-2/5" />
              </div>
              <div className="grid grid-cols-2 gap-3">
                <Skeleton className="h-11 w-full" />
                <Skeleton className="h-11 w-full" />
              </div>
              <Skeleton className="h-11 w-full" />
            </div>
          </div>
        </Card>
      ) : metadata ? (
        <Card className="overflow-hidden p-5">
          <div className="grid grid-cols-1 gap-6 md:grid-cols-12">
            {/* Thumbnail */}
            <div className="relative overflow-hidden rounded-xl border border-white/[0.08] bg-[#09090B] md:col-span-5">
              {metadata.thumbnailUrl ? (
                <img
                  src={metadata.thumbnailUrl}
                  alt={metadata.title}
                  className="aspect-video h-full w-full object-cover"
                />
              ) : (
                <div className="flex aspect-video items-center justify-center text-[#A1A1AA]">
                  <Film className="h-10 w-10 opacity-40" />
                </div>
              )}
              {metadata.durationSeconds !== null && (
                <span className="absolute bottom-2.5 right-2.5 rounded-lg bg-black/80 px-2 py-0.5 font-mono text-xs text-[#FAFAFA]">
                  {formatDuration(metadata.durationSeconds)}
                </span>
              )}
            </div>

            {/* Metadata & Options */}
            <div className="flex flex-col justify-between gap-4 md:col-span-7">
              <div>
                <h3 className="line-clamp-2 text-lg font-semibold text-[#FAFAFA]">
                  {metadata.title}
                </h3>
                <div className="mt-2 flex flex-wrap items-center gap-3 text-xs text-[#A1A1AA]">
                  <span className="inline-flex items-center gap-1.5">
                    <User className="h-3.5 w-3.5 text-[#06B6D4]" />
                    {metadata.channel}
                  </span>
                  <span className="inline-flex items-center gap-1.5">
                    <Clock className="h-3.5 w-3.5 text-[#10B981]" />
                    {formatDuration(metadata.durationSeconds)}
                  </span>
                  <span className="inline-flex items-center gap-1.5">
                    <HardDrive className="h-3.5 w-3.5 text-[#06B6D4]" />
                    {t.dashboard.estimatedSize}:{" "}
                    <strong className="text-[#FAFAFA]">
                      {formatBytes(activeQualityObj?.estimatedSizeBytes)}
                    </strong>
                  </span>
                </div>
              </div>

              {/* Selectors */}
              <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                <div>
                  <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
                    {t.dashboard.quality}
                  </label>
                  <select
                    value={isAudioFormat ? "audio" : selectedQuality}
                    disabled={isAudioFormat}
                    onChange={(e) => setSelectedQuality(e.target.value)}
                    className="h-10 w-full rounded-xl border border-white/10 bg-[#09090B] px-3 text-sm text-[#FAFAFA] focus:border-[#10B981] focus:outline-none disabled:opacity-50"
                  >
                    {isAudioFormat ? (
                      <option value="audio">{t.dashboard.audioOnly}</option>
                    ) : (
                      metadata.availableQualities.map((q) => (
                        <option key={q.formatId} value={q.label}>
                          {q.label}
                          {q.fps && q.fps > 30 ? ` ${q.fps}fps` : ""}
                          {q.estimatedSizeBytes
                            ? ` (${formatBytes(q.estimatedSizeBytes)})`
                            : ""}
                        </option>
                      ))
                    )}
                  </select>
                </div>

                <div>
                  <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
                    {t.dashboard.format}
                  </label>
                  <select
                    value={selectedFormat}
                    onChange={(e) =>
                      setSelectedFormat(e.target.value as OutputFormat)
                    }
                    className="h-10 w-full rounded-xl border border-white/10 bg-[#09090B] px-3 text-sm uppercase text-[#FAFAFA] focus:border-[#10B981] focus:outline-none"
                  >
                    {metadata.availableFormats.map((fmt) => (
                      <option key={fmt} value={fmt}>
                        {fmt.toUpperCase()}
                      </option>
                    ))}
                  </select>
                </div>
              </div>

              {/* Save Location & Primary Download Button */}
              <div className="flex flex-col gap-3 sm:flex-row sm:items-end">
                <div className="flex-1">
                  <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
                    {t.dashboard.saveLocation}
                  </label>
                  <div className="flex gap-2">
                    <Input
                      value={saveDir}
                      readOnly
                      className="h-10 text-xs text-[#A1A1AA]"
                    />
                    <Button
                      type="button"
                      variant="secondary"
                      size="md"
                      onClick={handleBrowseDir}
                    >
                      <FolderOpen className="h-4 w-4" />
                    </Button>
                  </div>
                </div>

                <Button
                  type="button"
                  variant="primary"
                  size="lg"
                  className="h-10 min-w-[160px]"
                  disabled={isEnqueuing}
                  onClick={() => void handleDownload()}
                >
                  {isEnqueuing ? (
                    <>
                      <Loader2 className="h-4 w-4 animate-spin" />
                      {t.dashboard.addingQueue}
                    </>
                  ) : (
                    <>
                      <Download className="h-4 w-4" />
                      {t.dashboard.downloadNow}
                    </>
                  )}
                </Button>
              </div>
            </div>
          </div>
        </Card>
      ) : (
        <Card className="flex flex-col items-center justify-center border-dashed border-white/10 bg-[#18181B]/45 py-12 text-center">
          <div className="flex h-12 w-12 items-center justify-center rounded-2xl bg-gradient-to-br from-[#10B981]/15 to-[#06B6D4]/15 text-[#10B981]">
            <Film className="h-6 w-6" />
          </div>
          <h3 className="mt-4 text-sm font-semibold text-[#FAFAFA]">
            {t.dashboard.emptyPreviewTitle}
          </h3>
          <p className="mt-1 max-w-md text-xs text-[#A1A1AA]">
            {t.dashboard.emptyPreviewDesc}
          </p>
          <div className="mt-4 flex flex-wrap justify-center gap-2">
            <Badge variant="emerald">360p — 4K (2160p)</Badge>
            <Badge variant="cyan">MP4 / WebM / MP3 / WAV</Badge>
            <Badge>FFmpeg Sidecar</Badge>
          </div>
        </Card>
      )}

      {/* Statistics Cards */}
      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        {statCards.map((stat) => {
          const Icon = stat.icon;
          return (
            <Card key={stat.label} className="p-4">
              <div className="flex items-center justify-between">
                <span className="text-xs font-medium text-[#A1A1AA]">
                  {stat.label}
                </span>
                <Icon className={`h-4 w-4 ${stat.accent}`} />
              </div>
              <p className="mt-2.5 text-2xl font-semibold tracking-tight text-[#FAFAFA]">
                {stat.value}
              </p>
            </Card>
          );
        })}
      </div>
    </div>
  );
}
