import { cn } from "cn";
import { type CSSProperties, type PointerEvent, type ReactNode, useRef } from "react";
import { useStoredState } from "@/hooks/use-stored-state";
import { draggedPane, isPaneWidth, PANE, paneAfterKey } from "@/lib/pane-width";

interface Props {
  /** The width the user gave the pane is kept under this name. */
  id: string;
  /** Names the pane for screen readers. */
  label: string;
  /** What the pane on the right shows. */
  side: ReactNode;
  /** Where the pane goes when the screen is too narrow for both. */
  narrow: "hide" | "after";
  children: ReactNode;
}

const rootPixels = () => Number.parseFloat(getComputedStyle(document.documentElement).fontSize);

/**
 * A screen's content with a pane on its right, whose edge can be dragged.
 * Whether both fit depends on the room of the screen, not of the window, because the sidebar can be narrow.
 */
export function SplitView({ id, label, side, narrow, children }: Props) {
  const [width, setWidth] = useStoredState(`pane.${id}`, PANE.usual, isPaneWidth);
  const root = useRef<HTMLDivElement>(null);
  const pane = useRef<HTMLElement>(null);
  const drag = useRef<{ x: number; from: number; to: number | null } | null>(null);

  // It may be narrower than was asked for, when the window is small.
  const shownWidth = () => (pane.current?.getBoundingClientRect().width ?? 0) / rootPixels();

  const move = (e: PointerEvent) => {
    if (!drag.current) return;
    drag.current.to = draggedPane(drag.current.from, e.clientX - drag.current.x, rootPixels());
    // Not through React, so that long lists are not drawn anew for every pixel.
    root.current?.style.setProperty("--pane", `${drag.current.to}rem`);
  };

  const drop = () => {
    const to = drag.current?.to ?? null;
    drag.current = null;
    if (to !== null) setWidth(to);
  };

  const reset = () => {
    root.current?.style.setProperty("--pane", `${PANE.usual}rem`);
    setWidth(PANE.usual);
  };

  return (
    <div
      ref={root}
      style={{ "--pane": `${width}rem` } as CSSProperties}
      className={cn("flex h-full @min-[62rem]/screen:flex-row", narrow === "after" && "flex-col overflow-y-auto @min-[62rem]/screen:overflow-visible")}
    >
      <div className={cn("min-w-0 @min-[62rem]/screen:min-h-0 @min-[62rem]/screen:flex-1", narrow === "hide" ? "min-h-0 flex-1" : "@min-[62rem]/screen:overflow-y-auto")}>
        {children}
      </div>
      <div
        role="separator"
        tabIndex={0}
        aria-orientation="vertical"
        aria-label={`Bề rộng khung ${label}`}
        aria-valuemin={PANE.min}
        aria-valuemax={PANE.max}
        aria-valuenow={Math.round(width)}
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
          const next = paneAfterKey(shownWidth(), e.key);
          if (next === null) return;
          e.preventDefault();
          setWidth(next);
        }}
        className="group relative z-10 -mx-1 hidden w-2 shrink-0 cursor-col-resize touch-none outline-none @min-[62rem]/screen:block"
      >
        <span className="bg-border group-hover:bg-ring group-focus-visible:bg-ring group-active:bg-ring absolute inset-y-0 left-1/2 w-px -translate-x-1/2 transition-[width,background-color] duration-150 group-hover:w-0.5 group-focus-visible:w-1" />
      </div>
      <aside
        ref={pane}
        aria-label={label}
        className={cn("shrink-0 @min-[62rem]/screen:block @min-[62rem]/screen:w-[min(var(--pane),42cqw)] @min-[62rem]/screen:overflow-y-auto", narrow === "hide" && "hidden")}
      >
        {side}
      </aside>
    </div>
  );
}
