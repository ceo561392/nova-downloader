import { useEffect, useState } from "react";
import {
  Repeat,
  Music,
  Scissors,
  Smartphone,
  Minimize2,
  FolderOpen,
  FileVideo,
  Cpu,
  Play,
  Loader2,
  CheckCircle2,
} from "lucide-react";
import { Card } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Badge } from "@/components/ui/badge";
import { Switch } from "@/components/ui/switch";
import { ProgressBar } from "@/components/ui/progress";
import { useAppStore } from "@/store/useAppStore";
import { getTranslations } from "@/i18n/translations";
import { api } from "@/lib/tauri";
import { isValidTimestamp } from "@/lib/utils";
import type { FfmpegProgressEvent, HardwareCapabilities } from "@/types";

type ToolTab = "convert" | "extract" | "trim" | "vertical" | "compress";

export function VideoToolsPage() {
  const settings = useAppStore((s) => s.settings);
  const addToast = useAppStore((s) => s.addToast);
  const t = getTranslations(settings.language);

  const [activeTool, setActiveTool] = useState<ToolTab>("convert");
  const [inputPath, setInputPath] = useState("");
  const [outputDir, setOutputDir] = useState(settings.defaultDownloadDir);
  const [hwCaps, setHwCaps] = useState<HardwareCapabilities | null>(null);

  // Tool-specific options
  const [targetVideoFormat, setTargetVideoFormat] = useState<
    "mp4" | "webm" | "mkv" | "mov"
  >("mp4");
  const [audioFormat, setAudioFormat] = useState<"mp3" | "wav">("mp3");
  const [startTime, setStartTime] = useState("00:00:00");
  const [endTime, setEndTime] = useState("00:00:30");
  const [aspectRatio, setAspectRatio] = useState<"9:16" | "1:1" | "16:9">("9:16");
  const [blurredBg, setBlurredBg] = useState(true);
  const [crf, setCrf] = useState(26);

  // Job state
  const [isRunning, setIsRunning] = useState(false);
  const [jobProgress, setJobProgress] = useState<FfmpegProgressEvent | null>(null);

  useEffect(() => {
    void api
      .detectHardwareEncoders()
      .then(setHwCaps)
      .catch(() => {});
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void api.onFfmpegProgress((evt) => {
      setJobProgress(evt);
      if (evt.status === "completed") {
        setIsRunning(false);
        addToast({
          title: t.tools.completed,
          description: evt.outputPath ?? undefined,
          variant: "success",
        });
      } else if (evt.status === "failed") {
        setIsRunning(false);
        addToast({
          title: "FFmpeg Error",
          description: evt.errorMessage ?? undefined,
          variant: "error",
        });
      }
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      unlisten?.();
    };
  }, [addToast, t.tools.completed]);

  const handleSelectFile = async () => {
    const picked = await api.pickVideoFile();
    if (picked) setInputPath(picked);
  };

  const handleSelectDir = async () => {
    const picked = await api.pickDirectory(outputDir || undefined);
    if (picked) setOutputDir(picked);
  };

  const handleRun = async () => {
    if (!inputPath) return;
    if (
      activeTool === "trim" &&
      (!isValidTimestamp(startTime) || !isValidTimestamp(endTime))
    ) {
      addToast({
        title: t.tools.tabs.trim,
        description: "Invalid timestamp format (use HH:MM:SS)",
        variant: "error",
      });
      return;
    }

    setIsRunning(true);
    setJobProgress({
      jobId: "pending",
      percent: 0,
      speed: "0x",
      status: "running",
      outputPath: null,
      errorMessage: null,
    });

    const targetDir = outputDir || settings.defaultDownloadDir;

    try {
      if (activeTool === "convert") {
        await api.convertVideo({
          inputPath,
          outputDir: targetDir,
          targetFormat: targetVideoFormat,
        });
      } else if (activeTool === "extract") {
        await api.extractAudio({
          inputPath,
          outputDir: targetDir,
          format: audioFormat,
        });
      } else if (activeTool === "trim") {
        await api.trimVideo({
          inputPath,
          outputDir: targetDir,
          startTime,
          endTime,
        });
      } else if (activeTool === "vertical") {
        await api.convertAspectRatio({
          inputPath,
          outputDir: targetDir,
          aspectRatio,
          blurredBackground: blurredBg,
        });
      } else if (activeTool === "compress") {
        await api.compressVideo({
          inputPath,
          outputDir: targetDir,
          crf,
        });
      }
    } catch (err) {
      setIsRunning(false);
      addToast({
        title: "FFmpeg Error",
        description: String(err),
        variant: "error",
      });
    }
  };

  const toolTabs: { id: ToolTab; label: string; icon: typeof Repeat }[] = [
    { id: "convert", label: t.tools.tabs.convert, icon: Repeat },
    { id: "extract", label: t.tools.tabs.extract, icon: Music },
    { id: "trim", label: t.tools.tabs.trim, icon: Scissors },
    { id: "vertical", label: t.tools.tabs.vertical, icon: Smartphone },
    { id: "compress", label: t.tools.tabs.compress, icon: Minimize2 },
  ];

  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-5">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <h2 className="text-2xl font-semibold tracking-tight text-[#FAFAFA]">
            {t.tools.title}
          </h2>
          <p className="mt-1 text-sm text-[#A1A1AA]">{t.tools.subtitle}</p>
        </div>

        <div className="flex items-center gap-2 rounded-xl border border-white/[0.08] bg-[#18181B] px-3 py-2 text-xs">
          <Cpu className="h-4 w-4 text-[#10B981]" />
          <span className="text-[#A1A1AA]">{t.tools.hwAccelActive}:</span>
          <Badge variant="emerald">
            {(hwCaps?.recommended ?? settings.hardwareAcceleration).toUpperCase()}
          </Badge>
        </div>
      </div>

      {/* Tool Selector Tabs */}
      <div className="grid grid-cols-2 gap-2 sm:grid-cols-5">
        {toolTabs.map((tab) => {
          const Icon = tab.icon;
          const active = activeTool === tab.id;
          return (
            <button
              key={tab.id}
              type="button"
              onClick={() => setActiveTool(tab.id)}
              className={`flex items-center justify-center gap-2 rounded-xl border px-3 py-2.5 text-xs font-medium transition-all ${
                active
                  ? "border-[#10B981]/50 bg-[#10B981]/15 text-[#FAFAFA]"
                  : "border-white/[0.08] bg-[#18181B] text-[#A1A1AA] hover:text-[#FAFAFA]"
              }`}
            >
              <Icon className={`h-4 w-4 ${active ? "text-[#10B981]" : ""}`} />
              <span>{tab.label}</span>
            </button>
          );
        })}
      </div>

      {/* Tool Workspace Card */}
      <Card className="flex flex-col gap-5 p-5">
        {/* Source File & Output Dir */}
        <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
          <div>
            <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
              {t.tools.selectInput}
            </label>
            <div className="flex gap-2">
              <Input
                readOnly
                value={inputPath}
                placeholder={t.tools.noFileSelected}
                className="text-xs"
              />
              <Button variant="secondary" onClick={handleSelectFile}>
                <FileVideo className="h-4 w-4" />
              </Button>
            </div>
          </div>

          <div>
            <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
              {t.tools.outputFolder}
            </label>
            <div className="flex gap-2">
              <Input
                readOnly
                value={outputDir}
                className="text-xs text-[#A1A1AA]"
              />
              <Button variant="secondary" onClick={handleSelectDir}>
                <FolderOpen className="h-4 w-4" />
              </Button>
            </div>
          </div>
        </div>

        {/* Dynamic Tool Options */}
        {activeTool === "convert" && (
          <div>
            <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
              {t.tools.targetFormat}
            </label>
            <div className="flex gap-2">
              {(["mp4", "webm", "mkv", "mov"] as const).map((fmt) => (
                <Button
                  key={fmt}
                  variant={targetVideoFormat === fmt ? "primary" : "secondary"}
                  onClick={() => setTargetVideoFormat(fmt)}
                >
                  {fmt.toUpperCase()}
                </Button>
              ))}
            </div>
          </div>
        )}

        {activeTool === "extract" && (
          <div>
            <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
              {t.tools.targetFormat}
            </label>
            <div className="flex gap-2">
              {(["mp3", "wav"] as const).map((fmt) => (
                <Button
                  key={fmt}
                  variant={audioFormat === fmt ? "primary" : "secondary"}
                  onClick={() => setAudioFormat(fmt)}
                >
                  {fmt.toUpperCase()}
                </Button>
              ))}
            </div>
          </div>
        )}

        {activeTool === "trim" && (
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <div>
              <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
                {t.tools.startTime}
              </label>
              <Input
                value={startTime}
                onChange={(e) => setStartTime(e.target.value)}
                placeholder="00:00:00"
                className="font-mono"
              />
            </div>
            <div>
              <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
                {t.tools.endTime}
              </label>
              <Input
                value={endTime}
                onChange={(e) => setEndTime(e.target.value)}
                placeholder="00:00:30"
                className="font-mono"
              />
            </div>
          </div>
        )}

        {activeTool === "vertical" && (
          <div className="flex flex-col gap-4">
            <div>
              <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
                {t.tools.aspectRatio}
              </label>
              <div className="flex gap-2">
                {(["9:16", "1:1", "16:9"] as const).map((ratio) => (
                  <Button
                    key={ratio}
                    variant={aspectRatio === ratio ? "primary" : "secondary"}
                    onClick={() => setAspectRatio(ratio)}
                  >
                    {ratio}
                  </Button>
                ))}
              </div>
            </div>

            <div className="flex items-center justify-between rounded-xl border border-white/[0.08] bg-[#09090B]/60 p-3.5">
              <div>
                <p className="text-sm font-medium text-[#FAFAFA]">
                  {t.tools.blurredBg}
                </p>
                <p className="text-xs text-[#A1A1AA]">{t.tools.blurredBgDesc}</p>
              </div>
              <Switch checked={blurredBg} onCheckedChange={setBlurredBg} />
            </div>
          </div>
        )}

        {activeTool === "compress" && (
          <div>
            <label className="mb-2 block text-xs font-medium text-[#A1A1AA]">
              {t.tools.compressionLevel}: <strong className="text-[#FAFAFA]">CRF {crf}</strong>
            </label>
            <div className="flex flex-wrap gap-2">
              <Button
                variant={crf === 20 ? "primary" : "secondary"}
                onClick={() => setCrf(20)}
              >
                {t.tools.compressionLow} (20)
              </Button>
              <Button
                variant={crf === 26 ? "primary" : "secondary"}
                onClick={() => setCrf(26)}
              >
                {t.tools.compressionBalanced} (26)
              </Button>
              <Button
                variant={crf === 32 ? "primary" : "secondary"}
                onClick={() => setCrf(32)}
              >
                {t.tools.compressionHigh} (32)
              </Button>
            </div>
          </div>
        )}

        {/* Action & Live Progress */}
        <div className="flex flex-col gap-3 border-t border-white/[0.06] pt-4">
          <div className="flex items-center justify-between">
            <Button
              variant="primary"
              size="lg"
              disabled={!inputPath || isRunning}
              onClick={() => void handleRun()}
            >
              {isRunning ? (
                <>
                  <Loader2 className="h-4 w-4 animate-spin" />
                  {t.tools.processing}
                </>
              ) : (
                <>
                  <Play className="h-4 w-4" />
                  {t.tools.startProcess}
                </>
              )}
            </Button>

            {jobProgress?.status === "completed" && jobProgress.outputPath && (
              <Button
                variant="secondary"
                onClick={() =>
                  void api.openContainingFolder(jobProgress.outputPath!)
                }
              >
                <CheckCircle2 className="h-4 w-4 text-[#10B981]" />
                {t.downloads.openFolder}
              </Button>
            )}
          </div>

          {jobProgress && (
            <div className="space-y-1.5">
              <ProgressBar value={jobProgress.percent} />
              <div className="flex justify-between font-mono text-xs text-[#A1A1AA]">
                <span>{jobProgress.percent.toFixed(1)}%</span>
                <span>{jobProgress.speed}</span>
              </div>
            </div>
          )}
        </div>
      </Card>
    </div>
  );
}
