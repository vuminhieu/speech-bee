/** How wide a pane beside a screen's content is: in rem, or in percent of the screen when both parts are large. */
export interface PaneSize {
  unit: "rem" | "%";
  usual: number;
  min: number;
  max: number;
}

export const PANE: PaneSize = { unit: "rem", usual: 22.5, min: 20, max: 32 };

const clamp = (width: number, { min, max }: PaneSize) => Math.min(max, Math.max(min, width));

/** The pane is on the right: moving its edge to the left makes it wider. */
export const draggedPane = (start: number, movedPixels: number, pixelsPerUnit: number, size = PANE) => clamp(start - movedPixels / pixelsPerUnit, size);

export const isPaneWidth =
  (size = PANE) =>
  (value: unknown): value is number =>
    typeof value === "number" && value >= size.min && value <= size.max;

/** The width after a key on the edge, or null when the key does nothing there. */
export function paneAfterKey(width: number, key: string, size = PANE): number | null {
  if (key === "ArrowLeft") return clamp(width + 1, size);
  if (key === "ArrowRight") return clamp(width - 1, size);
  if (key === "Home") return size.min;
  if (key === "End") return size.max;
  return null;
}
