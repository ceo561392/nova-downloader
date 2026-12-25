import * as React from "react";
import { cn } from "@/lib/utils";

export const Input = React.forwardRef<
  HTMLInputElement,
  React.InputHTMLAttributes<HTMLInputElement>
>(({ className, ...props }, ref) => (
  <input
    ref={ref}
    className={cn(
      "flex h-11 w-full rounded-xl bg-[#09090B]/80 border border-white/10 px-3.5 py-2 text-sm text-[#FAFAFA] placeholder:text-[#A1A1AA]/70 transition-colors focus:outline-none focus:border-[#10B981]/60 focus:ring-2 focus:ring-[#10B981]/20 disabled:cursor-not-allowed disabled:opacity-50",
      className
    )}
    {...props}
  />
));
Input.displayName = "Input";
