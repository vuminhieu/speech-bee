/** How subtitles look when they are drawn into the picture. The same as `src-tauri/src/dubbing/look.rs`. */

/** Part of the picture, in shares of its width and height. */
export interface Area {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface Cover extends Area {
  /** Black instead of blurred. */
  solid: boolean;
  /** Only while subtitles of the original are there, not all the time. */
  timed: boolean;
}

export interface SubtitleLook {
  /** Height of the letters and distance from the lower edge, in 288 parts of the height of the picture. */
  size: number;
  bottom: number;
  colour: "white" | "yellow";
  behind: "edges" | "box";
  /** Hides subtitles that are part of the picture already. */
  cover: Cover | null;
}

const PARTS = 288;
export const USUAL_LOOK: SubtitleLook = { size: 16, bottom: 10, colour: "white", behind: "edges", cover: null };
/** Where most videos have their subtitles. */
export const USUAL_COVER: Area = { x: 0.1, y: 0.82, width: 0.8, height: 0.12 };
/** Highest place for subtitles, in per cent. */
export const HIGHEST = 80;

export const SIZES = [
  { id: "13", name: "Nhỏ" },
  { id: "16", name: "Vừa" },
  { id: "20", name: "Lớn" },
  { id: "25", name: "Rất lớn" },
];

export const bottomPercent = (look: SubtitleLook) => Math.round((look.bottom / PARTS) * 100);
export const fromPercent = (percent: number) => Math.round((percent / 100) * PARTS);

const within = (value: number, least: number, most: number) => Math.min(most, Math.max(least, value));
const SMALLEST = 0.03;

/** One row of text sits in the middle of the area, and a second one still near it. */
export const bottomInside = (cover: Area, size: number) =>
  Math.round((1 - cover.y - cover.height) * PARTS + Math.max(0, (cover.height * PARTS - size * 1.2) / 2));

/** Covers another area, and moves the subtitles there. */
export function withCover(look: SubtitleLook, area: Area | null, { solid = look.cover?.solid ?? false, timed = look.cover?.timed ?? true }: Partial<Pick<Cover, "solid" | "timed">> = {}): SubtitleLook {
  if (!area) return { ...look, cover: null, bottom: look.cover ? USUAL_LOOK.bottom : look.bottom };
  const { x, y, width, height } = area;
  return { ...look, cover: { x, y, width, height, solid, timed }, bottom: bottomInside(area, look.size) };
}

/** The area between two points, given in shares of the picture. */
export function areaBetween(from: { x: number; y: number }, to: { x: number; y: number }): Area {
  const [left, right] = [from.x, to.x].map((x) => within(x, 0, 1)).sort((a, b) => a - b);
  const [top, bottom] = [from.y, to.y].map((y) => within(y, 0, 1)).sort((a, b) => a - b);
  const [width, height] = [Math.max(SMALLEST, right - left), Math.max(SMALLEST, bottom - top)];
  return { x: Math.min(left, 1 - width), y: Math.min(top, 1 - height), width, height };
}

/** For the keyboard: arrows move the area, and with Shift its lower right corner. Null for other keys. */
export function nudged(area: Area, key: string, resize: boolean): Area | null {
  const step = 0.01;
  const by = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[key];
  if (!by) return null;
  const { x, y, width, height } = area;
  if (resize) return { x, y, width: within(width + by[0], SMALLEST, 1 - x), height: within(height + by[1], SMALLEST, 1 - y) };
  return { x: within(x + by[0], 0, 1 - width), y: within(y + by[1], 0, 1 - height), width, height };
}

/** What is worth keeping for the next video. The area to cover belongs to one video, or to one series. */
export const lookToKeep = (look: SubtitleLook): SubtitleLook => ({ ...look, cover: null, bottom: look.cover ? USUAL_LOOK.bottom : look.bottom });

export const describeLook = (look: SubtitleLook) =>
  [
    `Chữ ${(SIZES.find(({ id }) => id === String(look.size))?.name ?? "tự chọn").toLowerCase()}`,
    look.colour === "yellow" ? "vàng" : "trắng",
    look.behind === "box" ? "nền đen mờ" : "viền đen",
    look.cover ? "có che chữ trong hình" : "",
  ]
    .filter(Boolean)
    .join(", ");
