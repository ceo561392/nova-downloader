import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X, Languages } from "lucide-react";
import { useAppStore } from "@/store/useAppStore";

export function TitleBar() {
  const language = useAppStore((s) => s.settings.language);
  const setLanguage = useAppStore((s) => s.setLanguage);

  const handleMinimize = async () => {
    try {
      await getCurrentWindow().minimize();
    } catch {
      // Browser preview fallback
    }
  };

  const handleToggleMaximize = async () => {
    try {
      await getCurrentWindow().toggleMaximize();
    } catch {
      // Browser preview fallback
    }
  };

  const handleClose = async () => {
    try {
      await getCurrentWindow().close();
    } catch {
      // Browser preview fallback
    }
  };

  return (
    <header
      data-tauri-drag-region
      className="titlebar-drag flex h-10 shrink-0 select-none items-center justify-between border-b border-white/[0.06] bg-[#101014] px-4"
    >
      <div className="flex items-center gap-2.5" data-tauri-drag-region>
        <div className="h-2 w-2 rounded-full bg-gradient-to-r from-[#10B981] to-[#06B6D4]" />
        <span className="text-xs font-medium tracking-wide text-[#A1A1AA]">
          Nova Downloader
        </span>
        <span className="rounded bg-white/[0.05] px-1.5 py-0.5 text-[10px] font-medium text-[#A1A1AA]">
          v1.0.0
        </span>
      </div>

      <div className="titlebar-no-drag flex items-center gap-1">
        <button
          type="button"
          onClick={() => setLanguage(language === "th" ? "en" : "th")}
          className="mr-2 flex h-7 items-center gap-1.5 rounded-lg px-2 text-xs text-[#A1A1AA] transition-colors hover:bg-white/[0.06] hover:text-[#FAFAFA]"
          title="Switch Language"
        >
          <Languages className="h-3.5 w-3.5" />
          <span className="uppercase">{language}</span>
        </button>

        <button
          type="button"
          onClick={handleMinimize}
          className="flex h-8 w-10 items-center justify-center rounded-lg text-[#A1A1AA] transition-colors hover:bg-white/[0.07] hover:text-[#FAFAFA]"
          aria-label="Minimize"
        >
          <Minus className="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          onClick={handleToggleMaximize}
          className="flex h-8 w-10 items-center justify-center rounded-lg text-[#A1A1AA] transition-colors hover:bg-white/[0.07] hover:text-[#FAFAFA]"
          aria-label="Maximize"
        >
          <Square className="h-3 w-3" />
        </button>
        <button
          type="button"
          onClick={handleClose}
          className="flex h-8 w-10 items-center justify-center rounded-lg text-[#A1A1AA] transition-colors hover:bg-red-500/80 hover:text-white"
          aria-label="Close"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      </div>
    </header>
  );
}
