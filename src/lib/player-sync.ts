/** Playback speed, audio-video sync, volume validation and seek clamping for `DubPlayer`. */

export const SPEEDS = [1, 1.25, 1.5] as const;
export type Speed = (typeof SPEEDS)[number];

/** Up to this proportional speed adjustment is not noticed and avoids audible seek clicks. */
export const CATCH_UP = 0.08;

/** Seconds the picture and voice may drift apart before the voice jumps to the picture. */
export const farFor = (speed: Speed) => (speed === 1 ? 0.8 : 0.25);

/**
 * Playback rate for the Vietnamese voice track so it catches up smoothly to the video.
 * `behind = picture.currentTime - voice.currentTime`, in video seconds.
 */
export function voiceRate(speed: Speed, behind: number): number {
  const fix = Math.abs(behind) < 0.03 ? 0 : Math.min(CATCH_UP, Math.max(-CATCH_UP, behind / 2));
  return speed * (1 + fix);
}

export interface PlayerSound {
  volume: number;
  muted: boolean;
}

export const DEFAULT_SOUND: PlayerSound = { volume: 1, muted: false };

export function isPlayerSound(value: unknown): value is PlayerSound {
  return (
    typeof value === "object" &&
    value !== null &&
    "volume" in value &&
    "muted" in value &&
    typeof value.volume === "number" &&
    Number.isFinite(value.volume) &&
    value.volume >= 0 &&
    value.volume <= 1 &&
    typeof value.muted === "boolean"
  );
}

/** Clamps a target time to `[0, length]` when `length` is known and positive. */
export function clampTime(seconds: number, length: number): number {
  if (!Number.isFinite(seconds) || seconds <= 0) return 0;
  return Number.isFinite(length) && length > 0 ? Math.min(length, seconds) : seconds;
}
