/** Keeps the app to one sound at a time, whichever component plays it. */
let stopCurrent: (() => void) | null = null;

/** Call when a sound starts. `stop` runs once another sound takes over. */
export function claimPlayback(stop: () => void) {
  if (stopCurrent === stop) return;
  const previous = stopCurrent;
  stopCurrent = stop;
  previous?.();
}

export function releasePlayback(stop: () => void) {
  if (stopCurrent === stop) stopCurrent = null;
}

export function stopPlayback() {
  const stop = stopCurrent;
  stopCurrent = null;
  stop?.();
}
