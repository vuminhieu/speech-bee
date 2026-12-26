import { PauseIcon, PlayIcon } from "@phosphor-icons/react";
import { type RefObject, useEffect, useRef, useState } from "react";
import WaveSurfer from "wavesurfer.js";
import RegionsPlugin from "wavesurfer.js/dist/plugins/regions.esm.js";
import { Button } from "@/components/ui/button";
import { type Clip, clipUrl } from "@/lib/api";
import { clock } from "@/lib/format";
import { claimPlayback, releasePlayback } from "@/lib/playback";

export interface Range {
  start: number;
  end: number;
}

/** Canvas cannot resolve CSS variables, so the current theme is read here. */
function themeColors() {
  const styles = getComputedStyle(document.documentElement);
  const color = (name: string) => styles.getPropertyValue(name).trim();
  return { waveColor: color("--wave"), progressColor: color("--wave-played"), cursorColor: color("--ring") };
}

interface Props {
  clip: Clip;
  /** Read when the audio is ready, so a screen hidden meanwhile stays silent. */
  autoPlay?: boolean;
  height?: number;
  /** Receives the play/pause action, for controls outside this component. */
  playToggle?: RefObject<() => void>;
  onPlayingChange?: (playing: boolean) => void;
  /** Shows a draggable selection; the play button then plays only that part. */
  selection?: { min: number; max: number; onChange: (range: Range) => void };
}

/** Mount with `key={clip.path}` so each clip gets a fresh player. */
export function Waveform({ clip, autoPlay = false, height = 64, playToggle: outerToggle, onPlayingChange, selection }: Props) {
  const container = useRef<HTMLDivElement>(null);
  const ownToggle = useRef<() => void>(() => {});
  const playToggle = outerToggle ?? ownToggle;
  const notifyPlaying = useRef(onPlayingChange);
  notifyPlaying.current = onPlayingChange;
  const onChange = useRef(selection?.onChange);
  onChange.current = selection?.onChange;
  const shouldAutoPlay = useRef(autoPlay);
  shouldAutoPlay.current = autoPlay;
  const [playing, setPlaying] = useState(false);
  const [time, setTime] = useState(0);
  const [ready, setReady] = useState(false);
  const [failed, setFailed] = useState(false);
  const { min, max } = selection ?? {};

  useEffect(() => {
    const regions = RegionsPlugin.create();
    const player = WaveSurfer.create({
      container: container.current!,
      url: clipUrl(clip),
      // With the outline known, the player streams the file instead of decoding all of it.
      peaks: [clip.peaks],
      duration: clip.seconds,
      height,
      barWidth: 3,
      barGap: 2,
      barRadius: 3,
      normalize: true,
      dragToSeek: min === undefined,
      ...themeColors(),
      plugins: [regions],
    });
    playToggle.current = () => void player.playPause();
    const showPlaying = (value: boolean) => {
      setPlaying(value);
      notifyPlaying.current?.(value);
    };

    const stop = () => player.pause();
    const themeWatcher = new MutationObserver(() => player.setOptions(themeColors()));
    themeWatcher.observe(document.documentElement, { attributeFilter: ["class"] });

    player.on("play", () => {
      claimPlayback(stop);
      showPlaying(true);
    });
    player.on("pause", () => showPlaying(false));
    player.on("timeupdate", setTime);
    player.on("error", () => setFailed(true));
    player.on("ready", (seconds) => {
      setReady(true);
      if (min !== undefined && max !== undefined) {
        const region = regions.addRegion({
          start: 0,
          end: Math.min(max, seconds),
          minLength: min,
          maxLength: max,
          color: "color-mix(in srgb, var(--ring) 28%, transparent)",
        });
        onChange.current?.({ start: region.start, end: region.end });
        region.on("update-end", () => onChange.current?.({ start: region.start, end: region.end }));
        playToggle.current = () => (player.isPlaying() ? player.pause() : void region.play(true));
      } else if (shouldAutoPlay.current) {
        void player.play().catch(() => showPlaying(false));
      }
    });
    return () => {
      themeWatcher.disconnect();
      releasePlayback(stop);
      notifyPlaying.current?.(false);
      player.destroy();
    };
  }, [clip, height, playToggle, min, max]);

  if (failed) return <p className="text-destructive text-sm">Không phát được âm thanh này. Hãy tạo lại.</p>;

  return (
    <div className="flex items-center gap-4">
      <Button
        type="button" // the player also sits inside a form, which it must not submit
        size="icon-lg"
        className="size-11 rounded-full"
        disabled={!ready}
        onClick={() => playToggle.current()}
        aria-label={playing ? "Tạm dừng" : selection ? "Nghe đoạn đã chọn" : "Phát"}
      >
        {playing ? <PauseIcon weight="fill" className="size-5" /> : <PlayIcon weight="fill" className="size-5" />}
      </Button>
      <div ref={container} className="min-w-0 flex-1" />
      <span className="text-muted-foreground min-w-20 text-right text-sm whitespace-nowrap tabular-nums">
        {clock(time)} / {clock(clip.seconds)}
      </span>
    </div>
  );
}
