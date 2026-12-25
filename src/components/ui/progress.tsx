import { motion } from "framer-motion";
import { cn } from "@/lib/utils";

interface ProgressBarProps {
  value: number;
  className?: string;
  indeterminate?: boolean;
}

export function ProgressBar({
  value,
  className,
  indeterminate = false,
}: ProgressBarProps) {
  const clamped = Math.max(0, Math.min(100, value));
  return (
    <div
      className={cn(
        "relative h-2 w-full overflow-hidden rounded-full bg-white/[0.07]",
        className
      )}
    >
      {indeterminate ? (
        <motion.div
          className="h-full w-1/3 rounded-full bg-gradient-to-r from-[#10B981] to-[#06B6D4]"
          animate={{ x: ["-100%", "320%"] }}
          transition={{ duration: 1.4, repeat: Infinity, ease: "easeInOut" }}
        />
      ) : (
        <motion.div
          className="h-full rounded-full bg-gradient-to-r from-[#10B981] to-[#06B6D4]"
          initial={false}
          animate={{ width: `${clamped}%` }}
          transition={{ duration: 0.25, ease: "easeOut" }}
        />
      )}
    </div>
  );
}
