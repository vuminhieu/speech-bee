import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import {
  cancelDubbing,
  changeDubbingLines,
  changeDubbingSettings,
  createDubbing,
  deleteDubbing,
  deleteDubbingAndVideos,
  type Dubbing,
  type DubbingProgress,
  type DubbingSettings,
  type DubLine,
  type DubbingSummary,
  exportDubbing,
  type LineChange,
  listDubbings,
  missingDubbingTools,
  moveDubbingVideo,
  openDubbing,
  renameDubbing,
  runDubbing,
  trimDubbing,
} from "@/lib/dubbing-api";
import { keptText, trashedText } from "@/lib/deleted-text";
import { errorMessage, fileSize } from "@/lib/format";
import { stopPlayback } from "@/lib/playback";

export interface RunningDubbing {
  /** Known once the first step starts. */
  progress: DubbingProgress | null;
  secondsLeft: number | null;
  cancelling: boolean;
  /** Writes the video too, instead of only making its sound. */
  writing: boolean;
}

export function useDubbing() {
  const [missing, setMissing] = useState<string[] | null>(null);
  const [list, setList] = useState<DubbingSummary[]>([]);
  const [current, setCurrent] = useState<Dubbing | null>(null);
  const [running, setRunning] = useState<RunningDubbing | null>(null);
  /** The video was just written, and the user has not gone on yet. */
  const [finished, setFinished] = useState(false);
  const [error, setError] = useState<string | null>(null);
  /** Saving one change after another keeps a slow answer from undoing a later one. */
  const saving = useRef<Promise<unknown>>(Promise.resolve());
  /** A change could not be saved since the last work, so the project has not all the user sees. */
  const lost = useRef(false);
  /** The project as last returned, for changes that build on it. */
  const newest = useRef<Dubbing | null>(null);
  const show = useCallback((dubbing: Dubbing | null) => {
    newest.current = dubbing;
    setCurrent(dubbing);
  }, []);
  /** Set at the click itself, before the buttons are gone. */
  const busy = useRef(false);
  const stopped = useRef(false);

  const reload = useCallback(async () => {
    try {
      setMissing(await missingDubbingTools());
      setList(await listDubbings());
    } catch (e) {
      setError(errorMessage(e));
    }
  }, []);
  useEffect(() => void reload(), [reload]);

  const refresh = useCallback(async () => {
    if (busy.current) return;
    await saving.current;
    const open = newest.current;
    if (open) {
      const again = await openDubbing(open.id).catch(() => null);
      // Something else may have been opened or started meanwhile.
      if (busy.current || newest.current !== open) return;
      show(again);
      if (!again) setFinished(false);
    }
    await reload();
  }, [reload, show]);

  /** Runs one request after the ones before it and shows the project it returns. */
  const update = useCallback((request: () => Promise<Dubbing>) => {
    const next = saving.current.then(async () => {
      try {
        show(await request());
        setError(null);
        return true;
      } catch (e) {
        toast.error(errorMessage(e));
        lost.current = true;
        return false;
      }
    });
    saving.current = next;
    return next;
  }, [show]);

  const work = async (start: (onProgress: (progress: DubbingProgress) => void) => Promise<Dubbing | null>, id: string, writing: boolean) => {
    if (busy.current) return null;
    busy.current = true;
    stopped.current = false;
    stopPlayback();
    setRunning({ progress: null, secondsLeft: null, cancelling: false, writing });
    setError(null);
    try {
      // A change that could not be saved would be missing from the result. The message about it is shown already.
      await saving.current;
      // Only once: the user was told and may go on with what is saved.
      const isLost = lost.current;
      lost.current = false;
      if (isLost || stopped.current) return null;
      const started = performance.now();
      const done = await start((progress) => {
        const elapsed = (performance.now() - started) / 1000;
        // Early guesses jump around too much to be of use.
        const secondsLeft = progress.share > 0.03 ? (elapsed / progress.share) * (1 - progress.share) : null;
        setRunning((previous) => previous && { ...previous, progress, secondsLeft });
      });
      // Cancelled work is saved up to where it stopped.
      show(done ?? (await openDubbing(id)));
      // A cancelled "save another copy" leaves the video that was there.
      if (done) setFinished(writing);
      return done;
    } catch (e) {
      setError(errorMessage(e));
      setFinished(false);
      show(await openDubbing(id).catch(() => null));
      return null;
    } finally {
      busy.current = false;
      setRunning(null);
    }
  };

  /** Everything up to the finished video. */
  const run = (id: string) => work((onProgress) => runDubbing(id, true, onProgress), id, true);

  return {
    missing,
    list,
    current,
    running,
    finished,
    error,
    reload,
    run,
    /** Only the sound, to listen to changes before the video is written again. */
    makeSound: (id: string) => work((onProgress) => runDubbing(id, false, onProgress), id, false),
    edit: () => setFinished(false),
    create: async (video: string, settings: DubbingSettings) => {
      lost.current = false;
      setError(null);
      try {
        const dubbing = await createDubbing(video, settings);
        show(dubbing);
        await run(dubbing.id);
      } catch (e) {
        setError(errorMessage(e));
      }
    },
    open: (id: string) => update(() => openDubbing(id)),
    close: async () => {
      stopPlayback();
      await saving.current;
      show(null);
      setFinished(false);
      setError(null);
      await reload();
    },
    remove: async (id: string, withVideos: boolean) => {
      try {
        if (withVideos) {
          const result = await deleteDubbingAndVideos(id);
          if (result.deleted) toast.success(`Đã xóa bản lồng tiếng. ${trashedText(result)}`);
          else toast.error(`Chưa xóa bản lồng tiếng. ${keptText(result)} ${trashedText(result)}`, { duration: 20_000 });
        } else await deleteDubbing(id);
      } catch (e) {
        toast.error(errorMessage(e));
      }
      await reload();
    },
    /** The one that is open. */
    rename: (id: string, name: string) => update(() => renameDubbing(id, name)),
    renameListed: async (id: string, name: string) => {
      try {
        await renameDubbing(id, name);
      } catch (e) {
        toast.error(errorMessage(e));
      }
      await reload();
    },
    trim: async (id: string) => {
      try {
        toast.success(`Đã dọn ${fileSize(await trimDubbing(id))}`);
      } catch (e) {
        toast.error(errorMessage(e));
      }
      await reload();
    },
    /** After something was deleted on another screen. */
    refresh,
    changeLines: useCallback(
      (id: string, changesFor: (lines: DubLine[]) => LineChange[]) => update(() => changeDubbingLines(id, changesFor(newest.current?.lines ?? []))),
      [update],
    ),
    changeSettings: (id: string, settings: DubbingSettings) => update(() => changeDubbingSettings(id, settings, false)),
    translateAgain: (id: string, settings: DubbingSettings) =>
      work(async (onProgress) => {
        await changeDubbingSettings(id, settings, true);
        return stopped.current ? null : runDubbing(id, false, onProgress);
      }, id, false),
    moveVideo: (id: string, video: string) => update(() => moveDubbingVideo(id, video)),
    exportVideo: (id: string, burnSubtitles: boolean) => work((onProgress) => exportDubbing(id, burnSubtitles, onProgress), id, true),
    cancel: () => {
      stopped.current = true;
      setRunning((previous) => previous && { ...previous, cancelling: true });
      void cancelDubbing();
    },
  };
}

export type DubbingState = ReturnType<typeof useDubbing>;
