/**
 * Active subtitle cue lookup and timestamp selection for `DubPlayer` preview.
 * Cues are generated in Rust (`src-tauri/src/dubbing/subtitles.rs`) so preview and export share one splitting source.
 */
import { TIME_EPSILON } from "./dub-lines.ts";
import type { Cue } from "./dubbing-api.ts";

export type { Cue };

/** How many earlier cues to scan back when cues overlap in time (e.g. a reading starts early). */
const OVERLAP_LOOKBACK = 4;

/**
 * Returns the cue active at `seconds` (inclusive of `start`, exclusive of `end`, tolerant of browser microsecond
 * truncation via `TIME_EPSILON`), or null when none applies.
 * Expects `cues` sorted by `start` ascending, as produced by `cues_for_preview`.
 * Cues with blank or zero-duration text are ignored so no empty subtitle box is drawn.
 */
export function cueAt(cues: readonly Cue[], seconds: number): Cue | null {
  if (cues.length === 0 || !Number.isFinite(seconds)) return null;
  const at = seconds + TIME_EPSILON;

  // Binary search for the last cue with `cue.start <= at`.
  let low = 0;
  let high = cues.length;
  while (low < high) {
    const mid = (low + high) >> 1;
    if (cues[mid].start <= at) low = mid + 1;
    else high = mid;
  }

  const last = low - 1;
  if (last < 0) return null;

  const stop = Math.max(0, last - OVERLAP_LOOKBACK);
  for (let i = last; i >= stop; i--) {
    const cue = cues[i];
    if (cue.start <= at && at < cue.end && cue.text.trim().length > 0) {
      return cue;
    }
  }
  return null;
}

/** Maximum drift allowed between `currentTime` and the last presented video frame before falling back to `currentTime`. */
export const MAX_FRAME_DRIFT_SECONDS = 0.25;

/**
 * Chooses which timestamp to use inside `requestVideoFrameCallback`:
 * while paused or seeking, `currentTime` reflects the exact requested jump (avoiding a frame-boundary timestamp
 * earlier than the cue start); while playing, `mediaTime` matches the presented video frame unless the frame
 * trails `currentTime` by more than `MAX_FRAME_DRIFT_SECONDS` (e.g. sparse slides or audio longer than video).
 */
export function cueTimeForFrame(state: {
  paused: boolean;
  seeking: boolean;
  currentTime: number;
  mediaTime: number;
}): number {
  if (state.paused || state.seeking) return state.currentTime;
  if (!Number.isFinite(state.mediaTime) || Math.abs(state.currentTime - state.mediaTime) > MAX_FRAME_DRIFT_SECONDS) {
    return state.currentTime;
  }
  return state.mediaTime;
}

/**
 * Whether `timeupdate` should update the active subtitle cue.
 * During active playback with `requestVideoFrameCallback` available, `timeupdate` is skipped while frames keep up
 * so its slightly different clock cannot flicker the subtitle backward by one frame; once `currentTime` drifts past
 * the last presented frame by more than `MAX_FRAME_DRIFT_SECONDS`, `timeupdate` takes over so cues never stall.
 */
export function shouldSyncCueOnTimeUpdate(state: {
  paused: boolean;
  seeking: boolean;
  hasVideoFrameCallback: boolean;
  currentTime: number;
  lastFrameTime: number | null;
}): boolean {
  if (state.paused || state.seeking || !state.hasVideoFrameCallback) return true;
  if (state.lastFrameTime === null || !Number.isFinite(state.lastFrameTime)) return true;
  return Math.abs(state.currentTime - state.lastFrameTime) > MAX_FRAME_DRIFT_SECONDS;
}
