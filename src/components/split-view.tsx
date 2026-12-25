import { cn } from "cn";
import { type CSSProperties, type PointerEvent, type ReactNode, useEffect, useRef, useState } from "react";
import { useStoredState } from "@/hooks/use-stored-state";
import { draggedPane, isPaneWidth, PANE, type PaneSize, paneAfterKey } from "@/lib/pane-width";

interface Props {
  /** The width the user gave the pane is kept under this name. */
  id: string;
  /** Names the pane for screen readers. */
  label: string;
  /** What the pane on the right shows. */
  side: ReactNode;
  /**
   * Where the pane goes when the screen is too narrow for both. With "around" its children stand
   * directly beside the content and choose their place with `order-first` and `order-last`.
   * With "keep" it stays, and both parts scroll in themselves.
   */
  narrow: "hide" | "before" | "after" | "around" | "keep";
  /** How wide the pane is and may become. */
  size?: PaneSize;
  children: ReactNode;
}

/** The pane beside the content, once there is room for both. */
const BESIDE = "@min-[62rem]/screen:block @min-[62rem]/screen:w-[min(var(--pane),42cqw)] @min-[62rem]/screen:overflow-y-auto";

/**
 * Either the content scrolls in itself, or both parts scroll as one page.
 * Parts that change places are also reached in the order they are seen, see `reading-flow` below.
 */
const NARROW = {
  hide: { root: "", content: "min-h-0 flex-1", pane: cn("hidden", BESIDE) },
  around: { root: "flex-col", content: "min-h-0 flex-1", pane: cn("contents", BESIDE) },
  before: { root: "flex-col overflow-y-auto @min-[62rem]/screen:overflow-visible", content: "@min-[62rem]/screen:overflow-y-auto", pane: cn("order-first @min-[62rem]/screen:order-none", BESIDE) },
  after: { root: "flex-col overflow-y-auto @min-[62rem]/screen:overflow-visible", content: "@min-[62rem]/screen:overflow-y-auto", pane: BESIDE },
  keep: { root: "", content: "min-h-0 flex-1", pane: "flex min-h-0 flex-col" },
};

const rootPixels = () => Number.parseFloat(getComputedStyle(document.documentElement).fontSize);

/**
 * A screen's content with a pane on its right, whose edge can be dragged.
 * Whether both fit depends on the room of the screen, not of the window, because the sidebar can be narrow.
 */
export function SplitView({ id, label, side, narrow, size = PANE, children }: Props) {
  const [width, setWidth] = useStoredState(`pane.${id}`, size.usual, isPaneWidth(size));
  const root = useRef<HTMLDivElement>(null);
  const pane = useRef<HTMLElement>(null);
  const drag = useRef<{ x: number; from: number; to: number | null } | null>(null);

  const pixelsPerUnit = () => (size.unit === "rem" ? rootPixels() : (root.current?.clientWidth ?? 0) / 100);
  // It may be narrower than was asked for, when the window is small.
  const shownWidth = () => (pane.current?.getBoundingClientRect().width ?? 0) / pixelsPerUnit();

  const edge = useRef<HTMLDivElement>(null);
  /** Screen readers hear the width that is there, not the one that was asked for. */
  const [told, setTold] = useState(width);
  useEffect(() => {
    // Nothing to tell while the screen is hidden, or the pane has gone below the content.
    const observer = new ResizeObserver(() => edge.current?.checkVisibility() && setTold(Math.round(shownWidth())));
    if (pane.current) observer.observe(pane.current);
    return () => observer.disconnect();
  }, []);

  const move = (e: PointerEvent) => {
    if (!drag.current) return;
    drag.current.to = draggedPane(drag.current.from, e.clientX - drag.current.x, pixelsPerUnit(), size);
    // Not through React, so that long lists are not drawn anew for every pixel.
    root.current?.style.setProperty("--pane", `${drag.current.to}${size.unit}`);
  };

  const drop = () => {
    const to = drag.current?.to ?? null;
    drag.current = null;
    if (to !== null) setWidth(to);
  };

  const reset = () => {
    root.current?.style.setProperty("--pane", `${size.usual}${size.unit}`);
    setWidth(size.usual);
  };

  return (
    <div
      ref={root}
      style={{ "--pane": `${width}${size.unit}` } as CSSProperties}
      className={cn("flex h-full [reading-flow:flex-visual] @min-[62rem]/screen:flex-row", NARROW[narrow].root)}
    >
      <div className={cn("min-w-0 @min-[62rem]/screen:min-h-0 @min-[62rem]/screen:flex-1", NARROW[narrow].content)}>
        {children}
      </div>
      <div
        ref={edge}
        role="separator"
        tabIndex={0}
        aria-orientation="vertical"
        aria-label={`Bề rộng khung ${label}`}
        aria-valuemin={size.min}
        aria-valuemax={size.max}
        aria-valuenow={Math.round(told)}
        title="Kéo để đổi bề rộng, bấm đúp để về mặc định"
        onPointerDown={(e) => {
          if (e.button !== 0) return;
          e.currentTarget.setPointerCapture(e.pointerId);
          drag.current = { x: e.clientX, from: shownWidth(), to: null };
        }}
        onPointerMove={move}
        onLostPointerCapture={drop}
        onDoubleClick={reset}
        onKeyDown={(e) => {
          if (e.ctrlKey || e.metaKey || e.altKey) return;
          const next = paneAfterKey(shownWidth(), e.key, size);
          if (next === null) return;
          e.preventDefault();
          setWidth(next);
        }}
        className={cn("group relative z-10 -mx-1 w-2 shrink-0 cursor-col-resize touch-none outline-none", narrow !== "keep" && "hidden @min-[62rem]/screen:block")}
      >
        <span className="bg-border group-hover:bg-ring group-focus-visible:bg-ring group-active:bg-ring absolute inset-y-0 left-1/2 w-px -translate-x-1/2 transition-[width,background-color] duration-150 group-hover:w-0.5 group-focus-visible:w-1" />
      </div>
      <aside
        ref={pane}
        aria-label={label}
        className={cn("shrink-0", NARROW[narrow].pane, narrow === "keep" && (size.unit === "%" ? "w-(--pane)" : "w-[min(var(--pane),48cqw)]"))}
      >
        {side}
      </aside>
    </div>
  );
}
