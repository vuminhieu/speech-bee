/** How wide the pane beside a screen's content is, in rem. */
export const PANE = { usual: 22.5, min: 20, max: 32 };

export const clampPane = (rem: number) => Math.min(PANE.max, Math.max(PANE.min, rem));

/** The pane is on the right: moving its edge to the left makes it wider. */
export const draggedPane = (startRem: number, movedPixels: number, rootPixels: number) => clampPane(startRem - movedPixels / rootPixels);

export const isPaneWidth = (value: unknown): value is number => typeof value === "number" && value >= PANE.min && value <= PANE.max;

/** The width after a key on the edge, or null when the key does nothing there. */
export function paneAfterKey(rem: number, key: string): number | null {
  if (key === "ArrowLeft") return clampPane(rem + 1);
  if (key === "ArrowRight") return clampPane(rem - 1);
  if (key === "Home") return PANE.min;
  if (key === "End") return PANE.max;
  return null;
}
