import { useState } from "react";
import {
  Search,
  Trash2,
  FolderOpen,
  ExternalLink,
  History as HistoryIcon,
  Film,
} from "lucide-react";
import { Card } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Badge } from "@/components/ui/badge";
import { useAppStore } from "@/store/useAppStore";
import { getTranslations } from "@/i18n/translations";
import { api } from "@/lib/tauri";
import { formatBytes } from "@/lib/utils";

export function HistoryPage() {
  const history = useAppStore((s) => s.history);
  const language = useAppStore((s) => s.settings.language);
  const refreshHistory = useAppStore((s) => s.refreshHistory);
  const refreshStats = useAppStore((s) => s.refreshStats);
  const addToast = useAppStore((s) => s.addToast);
  const t = getTranslations(language);

  const [query, setQuery] = useState("");

  const handleSearch = (value: string) => {
    setQuery(value);
    void refreshHistory(value);
  };

  const handleDelete = async (id: string) => {
    try {
      await api.deleteHistoryItem(id);
      await Promise.all([refreshHistory(query), refreshStats()]);
    } catch (err) {
      addToast({ title: t.history.delete, description: String(err), variant: "error" });
    }
  };

  const handleClearAll = async () => {
    try {
      await api.clearHistory();
      await Promise.all([refreshHistory(), refreshStats()]);
    } catch (err) {
      addToast({ title: t.history.clearAll, description: String(err), variant: "error" });
    }
  };

  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-5">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h2 className="text-2xl font-semibold tracking-tight text-[#FAFAFA]">
            {t.history.title}
          </h2>
          <p className="mt-1 text-sm text-[#A1A1AA]">{t.history.subtitle}</p>
        </div>

        {history.length > 0 && (
          <Button variant="danger" size="sm" onClick={() => void handleClearAll()}>
            <Trash2 className="h-3.5 w-3.5" />
            {t.history.clearAll}
          </Button>
        )}
      </div>

      <div className="relative">
        <Search className="pointer-events-none absolute left-3.5 top-1/2 h-4 w-4 -translate-y-1/2 text-[#A1A1AA]" />
        <Input
          value={query}
          onChange={(e) => handleSearch(e.target.value)}
          placeholder={t.history.searchPlaceholder}
          className="pl-10"
        />
      </div>

      {history.length === 0 ? (
        <Card className="flex flex-col items-center justify-center py-16 text-center">
          <div className="flex h-12 w-12 items-center justify-center rounded-2xl bg-white/[0.05] text-[#A1A1AA]">
            <HistoryIcon className="h-6 w-6" />
          </div>
          <h3 className="mt-4 text-sm font-semibold text-[#FAFAFA]">
            {t.history.emptyTitle}
          </h3>
          <p className="mt-1 text-xs text-[#A1A1AA]">{t.history.emptyDesc}</p>
        </Card>
      ) : (
        <div className="flex flex-col gap-2.5">
          {history.map((item) => (
            <Card
              key={item.id}
              className="flex flex-col gap-3 p-3.5 sm:flex-row sm:items-center"
            >
              <div className="h-14 w-24 shrink-0 overflow-hidden rounded-lg border border-white/[0.08] bg-[#09090B]">
                {item.thumbnailUrl ? (
                  <img
                    src={item.thumbnailUrl}
                    alt={item.title}
                    className="h-full w-full object-cover"
                  />
                ) : (
                  <div className="flex h-full w-full items-center justify-center text-[#A1A1AA]">
                    <Film className="h-5 w-5 opacity-40" />
                  </div>
                )}
              </div>

              <div className="min-w-0 flex-1">
                <h3 className="truncate text-sm font-medium text-[#FAFAFA]">
                  {item.title}
                </h3>
                <div className="mt-1 flex flex-wrap items-center gap-2 text-xs text-[#A1A1AA]">
                  <span>{item.channel}</span>
                  <Badge variant="emerald">{item.quality}</Badge>
                  <Badge>{item.format.toUpperCase()}</Badge>
                  <span className="font-mono">{formatBytes(item.fileSizeBytes)}</span>
                </div>
              </div>

              <div className="flex shrink-0 items-center gap-1.5">
                <Button
                  size="icon"
                  variant="secondary"
                  title={t.history.openFile}
                  onClick={() => void api.openDownloadedFile(item.filePath)}
                >
                  <ExternalLink className="h-4 w-4" />
                </Button>
                <Button
                  size="icon"
                  variant="secondary"
                  title={t.history.openFolder}
                  onClick={() => void api.openContainingFolder(item.filePath)}
                >
                  <FolderOpen className="h-4 w-4" />
                </Button>
                <Button
                  size="icon"
                  variant="ghost"
                  title={t.history.delete}
                  onClick={() => void handleDelete(item.id)}
                >
                  <Trash2 className="h-4 w-4" />
                </Button>
              </div>
            </Card>
          ))}
        </div>
      )}
    </div>
  );
}
