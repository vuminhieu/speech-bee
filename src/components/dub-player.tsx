import { type Ref, useCallback, useEffect, useImperativeHandle, useRef, useState } from "react";
import { DubPlayerControls } from "@/components/dub-player-controls";
import { DubSubtitleOverlay, type OverlayMode } from "@/components/dub-subtitle-overlay";
import { DubTimeline } from "@/components/dub-timeline";
import { usePlayerKeys } from "@/hooks/use-player-keys";
import { useStoredState } from "@/hooks/use-stored-state";
import { cueAt, cueTimeForFrame, shouldSyncCueOnTimeUpdate } from "@/lib/dub-cues";
import { hasSubtitles, hasVoice } from "@/lib/dub-result";
import { type Cue, type Dubbing, type DubLine, fileUrl, soundUrl } from "@/lib/dubbing-api";
import { claimPlayback, releasePlayback } from "@/lib/playback";
import { clampTime, DEFAULT_SOUND, farFor, isPlayerSound, type Speed, voiceRate } from "@/lib/player-sync";

export interface PlayerHandle {
  /** Plays from there. */
  play: (seconds: number) => void;
  /** Moves to there without changing whether it is playing. */
  seek: (seconds: number) => void;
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
  const root = useRef<HTMLDivElement>(null);
  const video = useRef<HTMLVideoElement>(null);
  const sound = useRef<HTMLAudioElement>(null);
  /** The sound is being started, and the picture waits for it. */
  const starting = useRef(false);
  const [seconds, setSeconds] = useState(0);
  const secondsRef = useRef(0);
  const [length, setLength] = useState(0);
  const [ratio, setRatio] = useState<number | null>(null);
  const [playing, setPlaying] = useState(false);
  const [wanted, setWanted] = useState<"dubbed" | "original">("dubbed");
  const [soundFailed, setSoundFailed] = useState(false);
  const [speed, setSpeed] = useState<Speed>(1);
  const speedRef = useRef<Speed>(1);
  const [soundLevel, setSoundLevel] = useStoredState("dubPlayer.sound", DEFAULT_SOUND, isPlayerSound);
  const [coverHidden, setCoverHidden] = useState(false);
  const cuesRef = useRef(project.cues);
  cuesRef.current = project.cues;
  const lastFrameTimeRef = useRef<number | null>(null);
  const [activeCue, setActiveCue] = useState<Cue | null>(() => cueAt(project.cues, 0));
  const volume = soundLevel.muted ? 0 : soundLevel.volume;
  const volumeRef = useRef(volume);
  volumeRef.current = volume;

  const syncCue = useCallback((time: number) => {
    const next = cueAt(cuesRef.current, time);
    setActiveCue((prev) => (prev === next ? prev : next));
  }, []);

  const readRatio = useCallback((media: HTMLVideoElement | null) => {
    if (media && media.videoWidth > 0 && media.videoHeight > 0) {
      setRatio(media.videoWidth / media.videoHeight);
    } else {
      setRatio(null);
    }
  }, []);

  // Re-evaluate active cue immediately when lines/options change in Rust.
  useEffect(() => {
    syncCue(video.current?.currentTime ?? secondsRef.current);
  }, [project.cues, syncCue]);

  // Reset cover visibility if the project no longer has a cover area.
  const hasLookCover = project.look.cover !== null;
  useEffect(() => {
    if (!hasLookCover) setCoverHidden(false);
  }, [hasLookCover]);

  // Refresh natural video aspect ratio when the source video path changes.
  useEffect(() => {
    readRatio(video.current);
  }, [project.video, readRatio]);

  // Track frame-accurate subtitle timing via requestVideoFrameCallback (timeupdate only fires ~4 Hz).
  useEffect(() => {
    lastFrameTimeRef.current = null;
    const media = video.current;
    if (!media || typeof media.requestVideoFrameCallback !== "function") return;
    let alive = true;
    let handle = 0;
    const onFrame: VideoFrameRequestCallback = (_now, metadata) => {
      if (!alive) return;
      lastFrameTimeRef.current = metadata.mediaTime;
      syncCue(
        cueTimeForFrame({
          paused: media.paused,
          seeking: media.seeking,
          currentTime: media.currentTime,
          mediaTime: metadata.mediaTime,
        }),
      );
      handle = media.requestVideoFrameCallback(onFrame);
    };
    handle = media.requestVideoFrameCallback(onFrame);
    return () => {
      alive = false;
      media.cancelVideoFrameCallback(handle);
    };
  }, [project.video, syncCue]);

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
    const rate = speedRef.current;
    const silent = picture.paused || picture.seeking || picture.readyState < HTMLMediaElement.HAVE_FUTURE_DATA;
    const behind = picture.currentTime - voice.currentTime;
    // Jumping takes time in a long file. Asking again before it is done would never let it finish.
    if (!voice.seeking && Math.abs(behind) > (silent ? 0.02 : farFor(rate))) voice.currentTime = picture.currentTime;
    voice.playbackRate = voiceRate(rate, behind);
    if (silent) voice.pause();
    else if (voice.paused && !voice.ended) void voice.play().catch(() => {});
  }, []);

  const move = useCallback(
    (to: number) => {
      const picture = video.current;
      if (!picture) return;
      const clamped = clampTime(to, picture.duration);
      picture.currentTime = clamped;
      secondsRef.current = clamped;
      setSeconds(clamped);
      syncCue(clamped);
      onTime(clamped);
    },
    [onTime, syncCue],
  );

  /** The sound takes a moment to be heard after it is started, so it goes first. */
  const start = useCallback(async () => {
    const [picture, voice] = [video.current, sound.current];
    if (!picture || starting.current) return;
    if (voice) {
      starting.current = true;
      picture.pause();
      if (picture.seeking) await new Promise((resolve) => picture.addEventListener("seeked", resolve, { once: true }));
      const rate = speedRef.current;
      voice.currentTime = picture.currentTime;
      voice.defaultPlaybackRate = rate;
      voice.playbackRate = rate;
      voice.preservesPitch = true;
      voice.volume = volumeRef.current;
      await voice.play().catch(() => {});
      starting.current = false;
    }
    // The player may be gone by now. Re-read `speedRef.current` in case speed changed while awaiting voice startup.
    if (video.current) {
      const rate = speedRef.current;
      if (voice) {
        voice.defaultPlaybackRate = rate;
        voice.playbackRate = rate;
      }
      picture.defaultPlaybackRate = rate;
      picture.playbackRate = rate;
      picture.preservesPitch = true;
      picture.volume = volumeRef.current;
      await picture.play().catch(() => {});
    } else {
      voice?.pause();
    }
  }, []);

  useImperativeHandle(
    ref,
    () => ({
      play: (to) => {
        move(to);
        void start();
      },
      seek: (to) => move(to),
    }),
    [move, start],
  );

  useEffect(() => {
    speedRef.current = speed;
    for (const media of [video.current, sound.current]) {
      if (!media) continue;
      media.defaultPlaybackRate = speed;
      media.playbackRate = speed;
      media.preservesPitch = true;
    }
    follow();
  }, [speed, url, follow]);

  useEffect(() => {
    for (const media of [video.current, sound.current]) {
      if (media) media.volume = volume;
    }
  }, [volume, url]);

  useEffect(() => () => releasePlayback(pause), [pause]);

  const hasSubs = hasSubtitles(project.adds);
  const drawn = hasSubs && project.burnSubtitles;
  const hasCues = project.cues.length > 0;
  const isShown = project.waitsForReview || !readAloud || (heard === "dubbed" && hasSubs);
  const overlayMode: OverlayMode = !isShown ? "none" : drawn ? "styled" : "simple";
  const hasCover = drawn && project.look.cover !== null && hasCues;
  const coverDisabled = !isShown;
  const previewNote =
    overlayMode === "styled" && hasCover && coverHidden
      ? "Đang tạm ẩn vùng che để xem hình gốc (video xuất vẫn có vùng che)."
      : overlayMode === "styled" && hasCover && project.look.cover?.timed
        ? "Vùng che “Khi có chữ” chỉ là gần đúng khi xem thử."
        : overlayMode === "simple" && hasSubs && !project.burnSubtitles
          ? "Phụ đề lớp rời — cỡ và kiểu chữ do trình phát video quyết định."
          : overlayMode === "simple" && project.adds === "voice"
            ? "Chỉ hiện để duyệt — video xuất sẽ không có phụ đề."
            : null;
  const toggle = useCallback(() => {
    if (video.current?.paused ?? true) void start();
    else pause();
  }, [pause, start]);

  const step = useCallback(
    (by: number) => {
      const picture = video.current;
      if (!picture) return;
      move(picture.currentTime + by);
    },
    [move],
  );

  usePlayerKeys({ root, onToggle: toggle, onStep: step });

  return (
    <div ref={root}>
      <div className="relative aspect-video max-h-[60vh] short:max-h-[42vh] w-full overflow-hidden rounded-xl bg-black">
        <video
          ref={video}
          src={fileUrl(project.video)}
          muted={heard === "dubbed"}
          preload="auto"
          aria-label="Video"
          className="size-full"
          onClick={toggle}
          onError={onFail}
          onLoadedMetadata={(e) => {
            const media = e.currentTarget;
            media.volume = volumeRef.current;
            media.defaultPlaybackRate = speedRef.current;
            media.playbackRate = speedRef.current;
            media.preservesPitch = true;
            setLength(media.duration);
            readRatio(media);
          }}
          onResize={(e) => readRatio(e.currentTarget)}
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
            const media = e.currentTarget;
            const now = media.currentTime;
            follow();
            secondsRef.current = now;
            setSeconds(now);
            if (
              shouldSyncCueOnTimeUpdate({
                paused: media.paused,
                seeking: media.seeking,
                hasVideoFrameCallback: typeof media.requestVideoFrameCallback === "function",
                currentTime: now,
                lastFrameTime: lastFrameTimeRef.current,
              })
            ) {
              syncCue(now);
            }
            onTime(now);
          }}
        />
        <DubSubtitleOverlay cue={activeCue} look={project.look} ratio={ratio} mode={overlayMode} coverHidden={coverHidden} allowCover={hasCues} />
      </div>
      {url && (
        <audio
          ref={sound}
          src={url}
          muted={heard !== "dubbed"}
          preload="auto"
          onError={() => setSoundFailed(true)}
          onCanPlay={(e) => {
            const media = e.currentTarget;
            media.volume = volumeRef.current;
            media.defaultPlaybackRate = speedRef.current;
            media.playbackRate = speedRef.current;
            media.preservesPitch = true;
            follow();
          }}
        />
      )}
      <DubPlayerControls
        seconds={seconds}
        length={length}
        playing={playing}
        speed={speed}
        sound={soundLevel}
        hasDubbed={url !== null}
        heard={heard}
        hasCover={hasCover}
        coverHidden={coverHidden}
        coverDisabled={coverDisabled}
        coverDisabledReason={coverDisabled ? "Đang nghe tiếng gốc" : undefined}
        previewNote={previewNote}
        onToggle={toggle}
        onSeek={move}
        onSpeed={setSpeed}
        onSound={setSoundLevel}
        onHeard={setWanted}
        onToggleCover={() => setCoverHidden((hidden) => !hidden)}
      />
      <DubTimeline lines={lines} readAloud={readAloud} seconds={seconds} onSeek={move} />
    </div>
  );
}
