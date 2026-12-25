import { PauseIcon, PlayIcon } from "@phosphor-icons/react";
import { type Ref, useCallback, useEffect, useImperativeHandle, useRef, useState } from "react";
import { DubTimeline } from "@/components/dub-timeline";
import { SegmentedChoice } from "@/components/segmented-choice";
import { Button } from "@/components/ui/button";
import { Slider } from "@/components/ui/slider";
import { subtitleAt } from "@/lib/dub-lines";
import { hasSubtitles, hasVoice } from "@/lib/dub-result";
import { type Dubbing, type DubLine, fileUrl, soundUrl } from "@/lib/dubbing-api";
import { clock } from "@/lib/format";
import { claimPlayback, releasePlayback } from "@/lib/playback";

/** Seconds the two may be apart before the sound jumps to the picture. */
const FAR = 0.8;
/** Up to this difference in speed is not noticed. It lets the sound catch up without a jump, which is heard as a click. */
const CATCH_UP = 0.08;

const HEARD: { id: "dubbed" | "original"; name: string }[] = [
  { id: "dubbed", name: "Giọng Việt" },
  { id: "original", name: "Tiếng gốc" },
];

export interface PlayerHandle {
  /** Plays from there. */
  play: (seconds: number) => void;
}

interface Props {
  project: Dubbing;
  /** From `linesFor`. */
  lines: DubLine[];
  onTime: (seconds: number) => void;
  onFail: () => void;
  ref: Ref<PlayerHandle>;
}

/** Plays the original picture with the Vietnamese sound beside it, if there is one, so that nothing has to be exported to see the result. */
export function DubPlayer({ project, lines, onTime, onFail, ref }: Props) {
  const video = useRef<HTMLVideoElement>(null);
  const sound = useRef<HTMLAudioElement>(null);
  /** The sound is being started, and the picture waits for it. */
  const starting = useRef(false);
  const [seconds, setSeconds] = useState(0);
  const [length, setLength] = useState(0);
  const [playing, setPlaying] = useState(false);
  const [wanted, setWanted] = useState<"dubbed" | "original">("dubbed");
  const [soundFailed, setSoundFailed] = useState(false);
  // While a translation waits for review, any sound there is has the one before it.
  const readAloud = hasVoice(project.adds);
  const newest = readAloud && project.sound && !project.waitsForReview ? soundUrl(project.sound) : null;
  // Another one may work.
  useEffect(() => setSoundFailed(false), [newest]);
  const url = soundFailed ? null : newest;
  const heard = url ? wanted : "original";

  // The same function each time, so that it can be released again.
  const pause = useCallback(() => video.current?.pause(), []);

  /** Puts the sound where the picture is. */
  const follow = useCallback(() => {
    const [picture, voice] = [video.current, sound.current];
    if (!picture || !voice || starting.current) return;
    const silent = picture.paused || picture.seeking || picture.readyState < HTMLMediaElement.HAVE_FUTURE_DATA;
    const behind = picture.currentTime - voice.currentTime;
    // Jumping takes time in a long file. Asking again before it is done would never let it finish.
    if (!voice.seeking && Math.abs(behind) > (silent ? 0.02 : FAR)) voice.currentTime = picture.currentTime;
    voice.playbackRate = Math.abs(behind) < 0.03 ? 1 : 1 + Math.min(CATCH_UP, Math.max(-CATCH_UP, behind / 2));
    if (silent) voice.pause();
    else if (voice.paused && !voice.ended) void voice.play().catch(() => {});
  }, []);

  const move = useCallback(
    (to: number) => {
      if (!video.current) return;
      video.current.currentTime = to;
      setSeconds(to);
      onTime(to);
    },
    [onTime],
  );

  /** The sound takes a moment to be heard after it is started, so it goes first. */
  const start = useCallback(async () => {
    const [picture, voice] = [video.current, sound.current];
    if (!picture || starting.current) return;
    if (voice) {
      starting.current = true;
      picture.pause();
      if (picture.seeking) await new Promise((resolve) => picture.addEventListener("seeked", resolve, { once: true }));
      voice.currentTime = picture.currentTime;
      voice.playbackRate = 1;
      await voice.play().catch(() => {});
      starting.current = false;
    }
    // The player may be gone by now.
    if (video.current) await picture.play().catch(() => {});
    else voice?.pause();
  }, []);
  useImperativeHandle(ref, () => ({ play: (to) => { move(to); void start(); } }), [move, start]);

  // A new sound starts at zero.
  useEffect(follow, [url, follow]);
  useEffect(() => () => releasePlayback(pause), [pause]);

  const isShown = project.waitsForReview || !readAloud || (heard === "dubbed" && hasSubtitles(project.adds));
  const subtitle = isShown ? subtitleAt(lines, seconds) : null;
  const toggle = () => (playing ? pause() : void start());

  return (
    <div>
      <div className="relative aspect-video max-h-[60vh] w-full overflow-hidden rounded-xl bg-black">
        <video
          ref={video}
          src={fileUrl(project.video)}
          muted={heard === "dubbed"}
          preload="auto"
          aria-label="Video"
          className="size-full"
          onClick={toggle}
          onError={onFail}
          onLoadedMetadata={(e) => setLength(e.currentTarget.duration)}
          onPlay={() => {
            claimPlayback(pause);
            setPlaying(true);
          }}
          onPause={() => {
            releasePlayback(pause);
            setPlaying(false);
            follow();
          }}
          onPlaying={follow}
          onWaiting={follow}
          onSeeking={follow}
          onSeeked={follow}
          onTimeUpdate={(e) => {
            follow();
            setSeconds(e.currentTarget.currentTime);
            onTime(e.currentTarget.currentTime);
          }}
        />
        {subtitle && (
          <p className="pointer-events-none absolute inset-x-[8%] bottom-[5%] text-center text-lg font-medium text-balance text-white [text-shadow:0_0_4px_#000,0_1px_3px_#000]">
            {subtitle}
          </p>
        )}
      </div>
      {url && <audio ref={sound} src={url} muted={heard !== "dubbed"} preload="auto" onError={() => setSoundFailed(true)} onCanPlay={follow} />}
      <div className="my-2.5 flex flex-wrap items-center gap-x-3 gap-y-2">
        <Button variant="ghost" size="icon-lg" aria-label={playing ? "Dừng" : "Phát"} onClick={toggle}>
          {playing ? <PauseIcon weight="fill" className="size-5" /> : <PlayIcon weight="fill" className="size-5" />}
        </Button>
        <span className="text-sm whitespace-nowrap tabular-nums">
          {clock(seconds)} / {clock(length)}
        </span>
        <Slider aria-label="Vị trí trong video" className="min-w-10 flex-1" min={0} max={Math.max(1, length)} step={1} value={[seconds]} onValueChange={([to]) => move(to)} />
        {url && <SegmentedChoice label="Tiếng đang nghe" labelHidden options={HEARD} value={heard} onChange={setWanted} />}
      </div>
      <DubTimeline lines={lines} readAloud={readAloud} seconds={seconds} onSeek={move} />
    </div>
  );
}
