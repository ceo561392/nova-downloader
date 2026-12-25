import { AnimatePresence, motion } from "framer-motion";
import { ClipboardCheck, ArrowRight, X } from "lucide-react";
import { useAppStore } from "@/store/useAppStore";
import { getTranslations } from "@/i18n/translations";
import { Button } from "@/components/ui/button";

interface ClipboardBannerProps {
  onAcceptUrl: (url: string) => void;
}

export function ClipboardBanner({ onAcceptUrl }: ClipboardBannerProps) {
  const url = useAppStore((s) => s.clipboardCandidateUrl);
  const dismiss = useAppStore((s) => s.dismissClipboardCandidate);
  const language = useAppStore((s) => s.settings.language);
  const t = getTranslations(language);

  return (
    <AnimatePresence>
      {url && (
        <motion.div
          initial={{ opacity: 0, y: -12 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: -12 }}
          transition={{ duration: 0.18 }}
          className="mb-4 flex items-center justify-between gap-4 rounded-xl border border-[#10B981]/30 bg-[#10B981]/10 px-4 py-2.5"
        >
          <div className="flex min-w-0 items-center gap-3">
            <ClipboardCheck className="h-4 w-4 shrink-0 text-[#10B981]" />
            <div className="min-w-0">
              <p className="text-xs font-medium text-[#FAFAFA]">
                {t.clipboard.detected}
              </p>
              <p className="truncate text-xs text-[#A1A1AA]">{url}</p>
            </div>
          </div>

          <div className="flex shrink-0 items-center gap-2">
            <Button
              size="sm"
              variant="primary"
              onClick={() => {
                onAcceptUrl(url);
                dismiss(url);
              }}
            >
              {t.clipboard.analyzeAction}
              <ArrowRight className="h-3.5 w-3.5" />
            </Button>
            <Button
              size="icon"
              variant="ghost"
              onClick={() => dismiss(url)}
              aria-label={t.clipboard.dismiss}
            >
              <X className="h-4 w-4" />
            </Button>
          </div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
