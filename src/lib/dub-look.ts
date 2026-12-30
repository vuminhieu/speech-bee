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

export const PARTS = 288;
/** libass scales FontSize by winAscent + winDescent (2048 / 2288 for Arial). */
export const PREVIEW_FONT_SCALE = 0.8951;
export const MIN_LOOK_SIZE = 8;
export const MAX_LOOK_SIZE = 60;
/** Matches `(PARTS * 0.85) as u16` in `src-tauri/src/dubbing/look.rs`. */
export const MAX_LOOK_BOTTOM = Math.floor(PARTS * 0.85);
/** Box padding in 288-parts (`Shadow=5` with `BorderStyle=4` in `look.rs`). */
export const BOX_PADDING_PARTS = 5;
/** Horizontal margin share from ffmpeg's default 384x288 ASS script (`MarginL=10, MarginR=10`). */
export const SIDE_MARGIN_PERCENT = (10 / 384) * 100;
const MIN_COVER_SHARE = 0.02;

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

const clampFinite = (value: number, min: number, max: number, fallback = min) =>
  Number.isFinite(value) ? Math.min(max, Math.max(min, value)) : fallback;

export interface PreviewTextMetrics {
  size: number;
  bottom: number;
  fontSizeParts: number;
  lineHeightParts: number;
  bottomParts: number;
  strokeParts: number;
  paddingParts: number;
  colour: string;
  background: string | null;
}

export interface PreviewCoverMetrics {
  leftPercent: number;
  topPercent: number;
  widthPercent: number;
  heightPercent: number;
  /** Blur radius in `cqh` units (`height * 20`), or 0 when `solid` is true. */
  blurCqh: number;
  solid: boolean;
}

/** Clamps and converts `SubtitleLook` into 288-part CSS preview measurements matching `look.rs`. */
export function previewTextMetrics(look: SubtitleLook): PreviewTextMetrics {
  const size = clampFinite(look.size, MIN_LOOK_SIZE, MAX_LOOK_SIZE);
  const bottom = clampFinite(look.bottom, 0, MAX_LOOK_BOTTOM);
  const isBox = look.behind === "box";
  return {
    size,
    bottom,
    fontSizeParts: size * PREVIEW_FONT_SCALE,
    lineHeightParts: size,
    bottomParts: isBox ? bottom - BOX_PADDING_PARTS : bottom,
    strokeParts: isBox ? 0 : 2,
    paddingParts: isBox ? BOX_PADDING_PARTS : 0,
    colour: look.colour === "yellow" ? "#FFE633" : "#FFFFFF",
    background: isBox ? "rgb(0 0 0 / 0.78)" : null,
  };
}

/** Clamps `Cover` coordinates to stay inside the video picture, matching `Cover::filter` in `look.rs`. */
export function previewCoverMetrics(cover: Cover): PreviewCoverMetrics {
  const width = clampFinite(cover.width, MIN_COVER_SHARE, 1);
  const height = clampFinite(cover.height, MIN_COVER_SHARE, 1);
  const x = clampFinite(cover.x, 0, 1 - width);
  const y = clampFinite(cover.y, 0, 1 - height);
  return {
    leftPercent: x * 100,
    topPercent: y * 100,
    widthPercent: width * 100,
    heightPercent: height * 100,
    blurCqh: cover.solid ? 0 : height * 20,
    solid: cover.solid,
  };
}

/**
 * CSS left/right inset for the subtitle wrapper.
 * For boxed subtitles, expands the outer box by its padding so the inner text keeps the full margin width,
 * matching libass `BorderStyle=4` where the box extends outside the text margin.
 */
export function previewSubtitleMarginCss(paddingParts: number): string {
  if (paddingParts > 0) {
    return `calc(${SIDE_MARGIN_PERCENT}% - ${(paddingParts / PARTS) * 100}cqh)`;
  }
  return `${SIDE_MARGIN_PERCENT}%`;
}
