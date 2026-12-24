import type { DownloadProgress, VideoInfo } from "@/lib/download-api";

/** 1920 × 1080 -> "1080p". Upright and wide pictures are named after the usual size they belong to: 1920 × 800 -> "1080p". */
export function quality({ width, height }: Pick<VideoInfo, "width" | "height">): string | null {
  if (!width || !height) return null;
  return `${Math.max(Math.min(width, height), Math.round((Math.max(width, height) * 9) / 16))}p`;
}

/** Null while it cannot be told. */
export function secondsLeft({ bytes, total, speed }: Pick<DownloadProgress, "bytes" | "total" | "speed">): number | null {
  return total !== null && speed ? Math.max(0, total - bytes) / speed : null;
}

/** Finished fraction of everything started since the last rest, or null when nothing runs. `shares` belong to what still runs. */
export function overallShare(shares: number[], finished: number): number | null {
  if (shares.length === 0) return null;
  return (finished + shares.reduce((sum, share) => sum + share, 0)) / (finished + shares.length);
}
