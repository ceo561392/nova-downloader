import * as React from "react";
import { cn } from "@/lib/utils";

export const Card = React.forwardRef<
  HTMLDivElement,
  React.HTMLAttributes<HTMLDivElement>
>(({ className, ...props }, ref) => (
  <div
    ref={ref}
    className={cn(
      "rounded-2xl bg-[#18181B] border border-white/[0.08] shadow-subtle",
      className
    )}
    {...props}
  />
));
Card.displayName = "Card";
