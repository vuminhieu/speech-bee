/** In rem, as the cells of the voice picker are drawn: one with the gap after it, and how far every second row is moved. */
const CELL = 4.75;
const GAP = 0.25;
const SHIFT = 2.375;
/** Padding on both sides, and room for a scrollbar whether there is one or not: otherwise it could come and go forever. */
const AROUND = 2.5 + 0.7;

/** How many voices fit next to each other in a pane of this width. */
export const cellsPerRow = (paneRem: number) => Math.max(2, Math.floor((paneRem - AROUND - SHIFT + GAP) / CELL));
