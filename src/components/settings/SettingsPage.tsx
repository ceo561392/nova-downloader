import { useState } from "react";
import {
  FolderOpen,
  Save,
  RefreshCw,
  ShieldCheck,
  CheckCircle2,
  AlertCircle,
} from "lucide-react";
import { Card } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Switch } from "@/components/ui/switch";
import { Badge } from "@/components/ui/badge";
import { useAppStore } from "@/store/useAppStore";
import { getTranslations } from "@/i18n/translations";
import { api } from "@/lib/tauri";
import type {
  AppSettings,
  HardwareEncoder,
  LanguageCode,
  OutputFormat,
  SidecarIntegrityStatus,
  ThemeMode,
} from "@/types";

export function SettingsPage() {
  const settings = useAppStore((s) => s.settings);
  const updateSettings = useAppStore((s) => s.updateSettings);
  const addToast = useAppStore((s) => s.addToast);

  const [draft, setDraft] = useState<AppSettings>(settings);
  const [isSaving, setIsSaving] = useState(false);
  const [isCheckingUpdates, setIsCheckingUpdates] = useState(false);
  const [sidecars, setSidecars] = useState<SidecarIntegrityStatus[] | null>(null);

  const t = getTranslations(draft.language);

  const handleBrowse = async () => {
    const picked = await api.pickDirectory(draft.defaultDownloadDir || undefined);
    if (picked) {
      setDraft((prev) => ({ ...prev, defaultDownloadDir: picked }));
    }
  };

  const handleSave = async () => {
    setIsSaving(true);
    try {
      await updateSettings(draft);
      addToast({ title: t.settings.savedToast, variant: "success" });
    } catch (err) {
      addToast({
        title: t.settings.saveSettings,
        description: String(err),
        variant: "error",
      });
    } finally {
      setIsSaving(false);
    }
  };

  const handleCheckUpdates = async () => {
    setIsCheckingUpdates(true);
    try {
      const res = await api.checkForUpdates();
      addToast({
        title: t.settings.checkUpdates,
        description: res.message || t.settings.upToDate,
        variant: "info",
      });
    } catch (err) {
      addToast({
        title: t.settings.checkUpdates,
        description: String(err),
        variant: "error",
      });
    } finally {
      setIsCheckingUpdates(false);
    }
  };

  const handleVerifySidecars = async () => {
    try {
      const res = await api.verifySidecars();
      setSidecars(res);
    } catch (err) {
      addToast({
        title: t.settings.verifySidecars,
        description: String(err),
        variant: "error",
      });
    }
  };

  return (
    <div className="mx-auto flex max-w-4xl flex-col gap-5">
      <div>
        <h2 className="text-2xl font-semibold tracking-tight text-[#FAFAFA]">
          {t.settings.title}
        </h2>
        <p className="mt-1 text-sm text-[#A1A1AA]">{t.settings.subtitle}</p>
      </div>

      <Card className="flex flex-col gap-5 p-5">
        {/* Default Download Folder */}
        <div>
          <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
            {t.settings.defaultFolder}
          </label>
          <div className="flex gap-2">
            <Input
              value={draft.defaultDownloadDir}
              readOnly
              className="text-xs"
            />
            <Button variant="secondary" onClick={handleBrowse}>
              <FolderOpen className="h-4 w-4" />
            </Button>
          </div>
        </div>

        {/* Defaults Grid */}
        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div>
            <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
              {t.settings.defaultQuality}
            </label>
            <select
              value={draft.defaultQuality}
              onChange={(e) =>
                setDraft((p) => ({ ...p, defaultQuality: e.target.value }))
              }
              className="h-10 w-full rounded-xl border border-white/10 bg-[#09090B] px-3 text-sm text-[#FAFAFA]"
            >
              {["360p", "480p", "720p", "1080p", "1440p", "2160p"].map((q) => (
                <option key={q} value={q}>
                  {q}
                </option>
              ))}
            </select>
          </div>

          <div>
            <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
              {t.settings.defaultFormat}
            </label>
            <select
              value={draft.defaultFormat}
              onChange={(e) =>
                setDraft((p) => ({
                  ...p,
                  defaultFormat: e.target.value as OutputFormat,
                }))
              }
              className="h-10 w-full rounded-xl border border-white/10 bg-[#09090B] px-3 text-sm uppercase text-[#FAFAFA]"
            >
              {(["mp4", "webm", "mp3", "wav"] as const).map((fmt) => (
                <option key={fmt} value={fmt}>
                  {fmt.toUpperCase()}
                </option>
              ))}
            </select>
          </div>

          <div>
            <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
              {t.settings.concurrentDownloads}
            </label>
            <Input
              type="number"
              min={1}
              max={8}
              value={draft.maxConcurrentDownloads}
              onChange={(e) =>
                setDraft((p) => ({
                  ...p,
                  maxConcurrentDownloads: Math.max(
                    1,
                    Math.min(8, Number(e.target.value) || 1)
                  ),
                }))
              }
            />
          </div>

          <div>
            <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
              {t.settings.bandwidthLimit}
            </label>
            <Input
              type="number"
              min={0}
              step={256}
              value={draft.bandwidthLimitKbps}
              onChange={(e) =>
                setDraft((p) => ({
                  ...p,
                  bandwidthLimitKbps: Math.max(0, Number(e.target.value) || 0),
                }))
              }
            />
          </div>

          <div>
            <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
              {t.settings.hardwareAccel}
            </label>
            <select
              value={draft.hardwareAcceleration}
              onChange={(e) =>
                setDraft((p) => ({
                  ...p,
                  hardwareAcceleration: e.target.value as HardwareEncoder,
                }))
              }
              className="h-10 w-full rounded-xl border border-white/10 bg-[#09090B] px-3 text-sm text-[#FAFAFA]"
            >
              <option value="auto">Auto (NVENC / QSV / AMF / CPU)</option>
              <option value="nvenc">NVIDIA NVENC</option>
              <option value="qsv">Intel Quick Sync (QSV)</option>
              <option value="amf">AMD AMF</option>
              <option value="cpu">CPU (libx264 Fallback)</option>
            </select>
          </div>

          <div>
            <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
              {t.settings.language}
            </label>
            <select
              value={draft.language}
              onChange={(e) =>
                setDraft((p) => ({
                  ...p,
                  language: e.target.value as LanguageCode,
                }))
              }
              className="h-10 w-full rounded-xl border border-white/10 bg-[#09090B] px-3 text-sm text-[#FAFAFA]"
            >
              <option value="th">ไทย (Thai)</option>
              <option value="en">English</option>
            </select>
          </div>

          <div>
            <label className="mb-1.5 block text-xs font-medium text-[#A1A1AA]">
              {t.settings.theme}
            </label>
            <select
              value={draft.theme}
              onChange={(e) =>
                setDraft((p) => ({
                  ...p,
                  theme: e.target.value as ThemeMode,
                }))
              }
              className="h-10 w-full rounded-xl border border-white/10 bg-[#09090B] px-3 text-sm text-[#FAFAFA]"
            >
              <option value="dark">{t.settings.themeDark}</option>
              <option value="system">{t.settings.themeSystem}</option>
            </select>
          </div>
        </div>

        {/* Toggles */}
        <div className="space-y-3 border-t border-white/[0.06] pt-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm font-medium text-[#FAFAFA]">
                {t.settings.clipboardDetect}
              </p>
              <p className="text-xs text-[#A1A1AA]">
                {t.settings.clipboardDetectDesc}
              </p>
            </div>
            <Switch
              checked={draft.clipboardDetection}
              onCheckedChange={(v) =>
                setDraft((p) => ({ ...p, clipboardDetection: v }))
              }
            />
          </div>

          <div className="flex items-center justify-between">
            <p className="text-sm font-medium text-[#FAFAFA]">
              {t.settings.minimizeToTray}
            </p>
            <Switch
              checked={draft.minimizeToTray}
              onCheckedChange={(v) =>
                setDraft((p) => ({ ...p, minimizeToTray: v }))
              }
            />
          </div>
        </div>

        {/* Footer Actions */}
        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-white/[0.06] pt-4">
          <div className="flex flex-wrap gap-2">
            <Button
              variant="secondary"
              disabled={isCheckingUpdates}
              onClick={() => void handleCheckUpdates()}
            >
              <RefreshCw
                className={`h-4 w-4 ${isCheckingUpdates ? "animate-spin" : ""}`}
              />
              {isCheckingUpdates
                ? t.settings.checkingUpdates
                : t.settings.checkUpdates}
            </Button>

            <Button variant="secondary" onClick={() => void handleVerifySidecars()}>
              <ShieldCheck className="h-4 w-4 text-[#10B981]" />
              {t.settings.verifySidecars}
            </Button>
          </div>

          <Button
            variant="primary"
            disabled={isSaving}
            onClick={() => void handleSave()}
          >
            <Save className="h-4 w-4" />
            {t.settings.saveSettings}
          </Button>
        </div>

        {/* Sidecar Integrity Verification Output */}
        {sidecars && (
          <div className="rounded-xl border border-white/[0.08] bg-[#09090B]/70 p-4">
            <p className="mb-2.5 text-xs font-semibold text-[#FAFAFA]">
              {t.settings.sidecarStatus}
            </p>
            <div className="space-y-2">
              {sidecars.map((sc) => (
                <div
                  key={sc.name}
                  className="flex flex-wrap items-center justify-between gap-2 text-xs"
                >
                  <div className="flex items-center gap-2">
                    {sc.found ? (
                      <CheckCircle2 className="h-3.5 w-3.5 text-[#10B981]" />
                    ) : (
                      <AlertCircle className="h-3.5 w-3.5 text-red-400" />
                    )}
                    <span className="font-mono text-[#FAFAFA]">{sc.name}</span>
                  </div>
                  <Badge variant={sc.found ? "emerald" : "red"}>
                    {sc.sha256 ? `SHA256: ${sc.sha256.slice(0, 16)}...` : "Missing"}
                  </Badge>
                </div>
              ))}
            </div>
          </div>
        )}
      </Card>
    </div>
  );
}
