import { cn } from "cn";
import type { ReactNode } from "react";

/** Crisp spring for sliding tab/nav indicators and segmented pills. */
export const SPRING_SNAPPY = {
  type: "spring" as const,
  stiffness: 480,
  damping: 36,
  mass: 0.8,
};

/** Gentle spring for cards, panels, and floating action bars. */
export const SPRING_GENTLE = {
  type: "spring" as const,
  stiffness: 340,
  damping: 30,
};

/** Tactile pop spring for celebratory badges and honeycomb cells. */
export const SPRING_POP = {
  type: "spring" as const,
  stiffness: 420,
  damping: 22,
};

interface StudioProgressProps {
  /** Progress from 0 to 1, or null for indeterminate shimmer. */
  value: number | null;
  label: string;
  size?: "sm" | "md" | "lg";
  className?: string;
}

/** Smooth GPU-accelerated progress bar with an animated honey sheen. */
export function StudioProgress({ value, label, size = "md", className }: StudioProgressProps) {
  const clamped = value === null ? null : Math.max(0, Math.min(1, value));
  const heights = { sm: "h-1.5", md: "h-2", lg: "h-3" };

  return (
    <div
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={clamped === null ? undefined : Math.round(clamped * 100)}
      className={cn("bg-muted relative w-full overflow-hidden rounded-full", heights[size], className)}
    >
      {clamped === null ? (
        <span className="bg-primary animate-studio-indeterminate absolute inset-y-0 left-0 w-1/2 rounded-full" />
      ) : (
        <span
          className="bg-primary relative block h-full w-full origin-left overflow-hidden rounded-full transition-transform duration-300 ease-out"
          style={{ transform: `scaleX(${clamped})` }}
        >
          {clamped > 0 && clamped < 1 && (
            <span className="animate-studio-shimmer absolute inset-y-0 left-0 w-1/2 bg-gradient-to-r from-transparent via-white/40 to-transparent" />
          )}
        </span>
      )}
    </div>
  );
}

/** Tactile keyboard shortcut keycap badge. */
export function Kbd({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <kbd
      className={cn(
        "border-border/80 bg-background/80 text-muted-foreground inline-flex h-5 items-center rounded border px-1.5 font-sans text-[0.6875rem] font-medium tracking-tight shadow-[0_1px_0_var(--border)]",
        className,
      )}
    >
      {children}
    </kbd>
  );
}
