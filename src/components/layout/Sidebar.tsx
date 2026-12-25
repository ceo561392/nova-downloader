import {
  LayoutDashboard,
  Download,
  SlidersHorizontal,
  History,
  Settings,
  ShieldCheck,
} from "lucide-react";
import { useAppStore } from "@/store/useAppStore";
import { getTranslations } from "@/i18n/translations";
import type { NavTab } from "@/types";
import { cn } from "@/lib/utils";

export function Sidebar() {
  const activeTab = useAppStore((s) => s.activeTab);
  const setActiveTab = useAppStore((s) => s.setActiveTab);
  const language = useAppStore((s) => s.settings.language);
  const activeCount = useAppStore(
    (s) =>
      s.downloads.filter(
        (d) =>
          d.status === "downloading" ||
          d.status === "queued" ||
          d.status === "merging"
      ).length
  );

  const t = getTranslations(language);

  const items: { id: NavTab; label: string; icon: typeof LayoutDashboard; badge?: number }[] = [
    { id: "dashboard", label: t.nav.dashboard, icon: LayoutDashboard },
    { id: "downloads", label: t.nav.downloads, icon: Download, badge: activeCount },
    { id: "tools", label: t.nav.tools, icon: SlidersHorizontal },
    { id: "history", label: t.nav.history, icon: History },
    { id: "settings", label: t.nav.settings, icon: Settings },
  ];

  return (
    <aside className="flex w-60 shrink-0 flex-col border-r border-white/[0.06] bg-[#101014] p-3.5">
      {/* Brand Logo */}
      <div className="mb-6 flex items-center gap-3 px-2 pt-1">
        <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-gradient-to-br from-[#10B981] to-[#06B6D4] shadow-glow">
          <svg
            viewBox="0 0 24 24"
            className="h-5 w-5 text-[#09090B]"
            fill="none"
            stroke="currentColor"
            strokeWidth="2.4"
            strokeLinecap="round"
            strokeLinejoin="round"
          >
            <path d="M12 3v12" />
            <path d="m7 11 5 5 5-5" />
            <path d="M5 20h14" />
          </svg>
        </div>
        <div>
          <h1 className="text-sm font-semibold tracking-tight text-[#FAFAFA]">
            Nova Downloader
          </h1>
          <p className="text-[11px] text-[#A1A1AA]">Media Manager</p>
        </div>
      </div>

      {/* Navigation */}
      <nav className="flex flex-1 flex-col gap-1">
        {items.map((item) => {
          const Icon = item.icon;
          const isActive = activeTab === item.id;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => setActiveTab(item.id)}
              className={cn(
                "group relative flex items-center justify-between rounded-xl px-3 py-2.5 text-sm font-medium transition-all",
                isActive
                  ? "bg-white/[0.08] text-[#FAFAFA]"
                  : "text-[#A1A1AA] hover:bg-white/[0.04] hover:text-[#FAFAFA]"
              )}
            >
              {isActive && (
                <span className="absolute left-0 top-2 bottom-2 w-1 rounded-r-full bg-gradient-to-b from-[#10B981] to-[#06B6D4]" />
              )}
              <span className="flex items-center gap-3">
                <Icon
                  className={cn(
                    "h-4 w-4 transition-colors",
                    isActive
                      ? "text-[#10B981]"
                      : "text-[#A1A1AA] group-hover:text-[#FAFAFA]"
                  )}
                />
                {item.label}
              </span>
              {item.badge !== undefined && item.badge > 0 && (
                <span className="flex h-5 min-w-5 items-center justify-center rounded-full bg-[#10B981]/20 px-1.5 text-[11px] font-semibold text-[#10B981]">
                  {item.badge}
                </span>
              )}
            </button>
          );
        })}
      </nav>

      {/* Compliance Footer */}
      <div className="mt-4 rounded-xl border border-white/[0.06] bg-[#18181B]/70 p-3">
        <div className="flex items-center gap-2 text-xs font-medium text-[#10B981]">
          <ShieldCheck className="h-3.5 w-3.5 shrink-0" />
          <span>Authorized Media</span>
        </div>
        <p className="mt-1 text-[11px] leading-relaxed text-[#A1A1AA]">
          {t.app.legalNotice}
        </p>
      </div>
    </aside>
  );
}
