import { useEffect, useState } from "react";
import { TitleBar } from "@/components/layout/TitleBar";
import { Sidebar } from "@/components/layout/Sidebar";
import { ClipboardBanner } from "@/components/layout/ClipboardBanner";
import { DashboardPage } from "@/components/dashboard/DashboardPage";
import { DownloadsPage } from "@/components/downloads/DownloadsPage";
import { VideoToolsPage } from "@/components/tools/VideoToolsPage";
import { HistoryPage } from "@/components/history/HistoryPage";
import { SettingsPage } from "@/components/settings/SettingsPage";
import { ToastContainer } from "@/components/ui/toast";
import { useAppStore } from "@/store/useAppStore";
import { api } from "@/lib/tauri";
import { isValidMediaUrl } from "@/lib/utils";

export default function App() {
  const activeTab = useAppStore((s) => s.activeTab);
  const setActiveTab = useAppStore((s) => s.setActiveTab);
  const clipboardDetection = useAppStore((s) => s.settings.clipboardDetection);
  const lastDismissedClipboardUrl = useAppStore(
    (s) => s.lastDismissedClipboardUrl
  );
  const setClipboardCandidate = useAppStore((s) => s.setClipboardCandidate);
  const bootstrap = useAppStore((s) => s.bootstrap);
  const applyDownloadProgress = useAppStore((s) => s.applyDownloadProgress);

  const [pendingExternalUrl, setPendingExternalUrl] = useState<string | null>(
    null
  );

  // Initial load & real-time Tauri event subscription
  useEffect(() => {
    void bootstrap();
    let unlisten: (() => void) | undefined;
    void api
      .onDownloadProgress((evt) => {
        applyDownloadProgress(evt);
      })
      .then((fn) => {
        unlisten = fn;
      });
    return () => {
      unlisten?.();
    };
  }, [bootstrap, applyDownloadProgress]);

  // Consent-based clipboard URL detection on window focus
  useEffect(() => {
    if (!clipboardDetection) return;
    const handleFocus = async () => {
      const text = (await api.readClipboardText()).trim();
      if (isValidMediaUrl(text) && text !== lastDismissedClipboardUrl) {
        setClipboardCandidate(text);
      }
    };
    window.addEventListener("focus", handleFocus);
    return () => window.removeEventListener("focus", handleFocus);
  }, [clipboardDetection, lastDismissedClipboardUrl, setClipboardCandidate]);

  const handleAcceptClipboardUrl = (url: string) => {
    setPendingExternalUrl(url);
    setActiveTab("dashboard");
  };

  return (
    <div className="flex h-screen w-screen flex-col overflow-hidden bg-[#09090B] text-[#FAFAFA]">
      <TitleBar />

      <div className="flex min-h-0 flex-1 overflow-hidden">
        <Sidebar />

        <main className="min-w-0 flex-1 overflow-y-auto px-6 py-6">
          <ClipboardBanner onAcceptUrl={handleAcceptClipboardUrl} />

          {activeTab === "dashboard" && (
            <DashboardPage
              externalUrl={pendingExternalUrl}
              onConsumeExternalUrl={() => setPendingExternalUrl(null)}
            />
          )}
          {activeTab === "downloads" && <DownloadsPage />}
          {activeTab === "tools" && <VideoToolsPage />}
          {activeTab === "history" && <HistoryPage />}
          {activeTab === "settings" && <SettingsPage />}
        </main>
      </div>

      <ToastContainer />
    </div>
  );
}
