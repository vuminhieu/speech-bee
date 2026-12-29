import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import {
  acceptDubbedVideo,
  approveDubbing,
  cancelDubbing,
  changeDubbingLines,
  changeDubbingSettings,
  createDubbing,
  deleteDubbing,
  deleteDubbingAndVideos,
  type Dubbing,
  type DubbingLanguage,
  type DubbingProgress,
  type DubbingSettings,
  type DubLine,
  type DubbingSummary,
  editDubbingLine,
  exportDubbing,
  type LineChange,
  type LineEdit,
  listDubbings,
  moveDubbingVideo,
  openDubbing,
  readDubbingAgain,
  redoDubbing,
  remakeDubbing,
  renameDubbing,
  runDubbing,
  trimDubbing,
  type SubtitleSource,
  type VideoAdds,
} from "@/lib/dubbing-api";
import { placesOf } from "@/lib/dub-line-edit";
import type { Redo } from "@/lib/dub-redo";
import { canRemake } from "@/lib/dub-state";
import { keptText, trashedText } from "@/lib/deleted-text";
import { errorMessage, fileSize } from "@/lib/format";
import { stopPlayback } from "@/lib/playback";

export interface RunningDubbing {
  id: string;
  /** Known once the first step starts. */
  progress: DubbingProgress | null;
  secondsLeft: number | null;
  cancelling: boolean;
  /** Writes the video too, instead of only making its sound. */
  writing: boolean;
  /** Ends with a translation the user has to approve. */
  stopsForReview: boolean;
  /** Without a voice there are fewer steps. */
  adds: VideoAdds;
  language: DubbingLanguage;
  /** The words are taken from the subtitles in the video, not listened for. */
  inVideo: boolean;
}

/** What the running work is for. */
type Purpose = Pick<RunningDubbing, "writing" | "stopsForReview">;
const VIDEO: Purpose = { writing: true, stopsForReview: false };
const SOUND: Purpose = { writing: false, stopsForReview: false };
const TRANSLATION: Purpose = { writing: false, stopsForReview: true };

/** What deleting lines or bringing them back did. */
interface MovedLines {
  moved: DubLine[];
  before: DubLine[];
  now: Dubbing;
}

export function useDubbing() {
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

  /** Runs one request after the ones before it and shows the project it returns, if any. `typed`: it saves what the user wrote or chose. */
  const update = useCallback((request: () => Promise<Dubbing | null>, typed = false) => {
    const next = saving.current.then(async () => {
      try {
        const changed = await request();
        if (changed) show(changed);
        setError(null);
        return true;
      } catch (e) {
        toast.error(errorMessage(e));
        if (typed) lost.current = true;
        return false;
      }
    });
    saving.current = next;
    return next;
  }, [show]);

  const work = async (start: (onProgress: (progress: DubbingProgress) => void) => Promise<Dubbing | null>, id: string, purpose: Purpose, adds = newest.current?.adds ?? "both", language = newest.current?.language ?? "english", inVideo = newest.current?.wordsFrom === "video") => {
    if (busy.current) return null;
    busy.current = true;
    stopped.current = false;
    stopPlayback();
    setRunning({ id, progress: null, secondsLeft: null, cancelling: false, adds, language, inVideo, ...purpose });
    setError(null);
    try {
      // A change that could not be saved would be missing from the result.
      await saving.current;
      // Only once: the user was told and may go on with what is saved.
      const isLost = lost.current;
      lost.current = false;
      if (isLost) toast.error("Có thay đổi chưa lưu được. Hãy xem lại lời, rồi bấm lần nữa.");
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
      if (done) setFinished(purpose.writing && done.exported);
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

  /**
   * Deletes lines or brings them back. `wanted` are numbers in `shown`, the list the user chose them from. Where they are
   * is looked up when it is their turn, because a change before this one may have moved them. Resolves to null when
   * nothing was changed, and otherwise to what moved and how the lines were `before` and are `now`.
   */
  const moveLines = useCallback(
    async (id: string, kind: "remove" | "restore", shown: DubLine[], wanted: number[]) => {
      let done = null as MovedLines | null;
      const saved = await update(async () => {
        const open = newest.current;
        // Another dubbing may have been opened meanwhile, which has to stay on the screen.
        if (open?.id !== id) return null;
        const from = kind === "remove" ? open.lines : open.removed;
        const places = placesOf(shown, from);
        const indices = wanted.flatMap((index) => places[index] ?? []);
        if (indices.length === 0) return null;
        const now = await editDubbingLine(id, { kind, indices });
        done = { moved: indices.map((index) => from[index]), before: open.lines, now };
        return now;
      }, true);
      return saved ? done : null;
    },
    [update],
  );

  /** Everything up to the finished video, or to a translation that has to be approved first. */
  const run = (id: string) => work((onProgress) => runDubbing(id, true, onProgress), id, newest.current?.approved === false ? TRANSLATION : VIDEO);

  return {
    list,
    current,
    running,
    finished,
    error,
    reload,
    run,
    /** Goes on with what was stopped. A video that was made before gets the new one beside it, wherever that is. */
    goOn: (id: string) => {
      const project = newest.current;
      return project?.approved && canRemake({ ...project, waitsForReview: false }) ? work((onProgress) => remakeDubbing(id, false, onProgress), id, VIDEO) : run(id);
    },
    /** Only the sound, to listen to changes before the video is written again. */
    makeSound: (id: string) => work((onProgress) => runDubbing(id, false, onProgress), id, SOUND),
    /** Only the lines whose words are read differently now. */
    readAgain: (id: string) =>
      work(async (onProgress) => {
        await readDubbingAgain(id);
        return stopped.current ? null : runDubbing(id, false, onProgress);
      }, id, SOUND),
    /** Only the lines whose original words were corrected. */
    translateMissing: (id: string) => work((onProgress) => runDubbing(id, false, onProgress), id, TRANSLATION),
    /** Goes on to the video. One that was exported before only gets its new sound, and the user exports it again. */
    approve: (id: string) => {
      const write = !newest.current?.output;
      return work(
        async (onProgress) => {
          await approveDubbing(id);
          return stopped.current ? null : runDubbing(id, write, onProgress);
        },
        id,
        write ? VIDEO : SOUND,
      );
    },
    edit: () => setFinished(false),
    create: async (video: string, name: string | null, language: DubbingLanguage, settings: DubbingSettings, stopForReview: boolean, subtitles: SubtitleSource | null, onCreated: () => void) => {
      lost.current = false;
      setError(null);
      try {
        const dubbing = await createDubbing(video, name, language, settings, stopForReview, subtitles);
        show(dubbing);
        onCreated();
        await run(dubbing.id);
      } catch (e) {
        setError(errorMessage(e));
      }
    },
    open: (id: string) => {
      // Whatever was lost belonged to another one.
      lost.current = false;
      return update(() => openDubbing(id));
    },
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
    acceptVideo: (id: string) => update(() => acceptDubbedVideo(id)),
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
    /** After something was deleted, or a word is read differently, on another screen. */
    refresh,
    changeLines: useCallback(
      (id: string, changesFor: (lines: DubLine[]) => LineChange[]) => update(() => changeDubbingLines(id, changesFor(newest.current?.lines ?? [])), true),
      [update],
    ),
    moveLines,
    /** Its number is that of a line in `shown`, and others may have been deleted before it is its turn. */
    editLine: (id: string, shown: DubLine[], edit: Extract<LineEdit, { index: number }>) =>
      update(async () => {
        const index = placesOf(shown, newest.current?.lines ?? [])[edit.index];
        if (index === undefined) throw new Error("Câu này vừa thay đổi. Hãy xem lại.");
        return editDubbingLine(id, { ...edit, index });
      }, true),
    changeSettings: (id: string, settings: DubbingSettings) => update(() => changeDubbingSettings(id, settings), true),
    /** Makes it again with these options: up to the video, or to a new translation that has to be approved. */
    redo: (id: string, settings: DubbingSettings, redo: Redo, stopForReview: boolean, replace: boolean) => {
      const stops = stopForReview && redo.from !== "video";
      const before = newest.current;
      const isRemake = before !== null && canRemake({ ...before, waitsForReview: false });
      const language = redo.from === "words" ? redo.language : before?.language;
      if (busy.current) return Promise.resolve(null);
      // First, so that nothing the user chose is lost when the rest is refused.
      void update(() => changeDubbingSettings(id, settings), true);
      return work(
        async (onProgress) => {
          await redoDubbing(id, settings, redo, stops, isRemake && !stops && replace);
          if (stopped.current) return null;
          return isRemake && !stops ? remakeDubbing(id, replace, onProgress) : runDubbing(id, !stops, onProgress);
        },
        id,
        stops ? TRANSLATION : VIDEO,
        settings.adds,
        language,
        redo.from === "words" ? redo.subtitles?.inVideo === true : undefined,
      );
    },
    moveVideo: (id: string, video: string) => update(() => moveDubbingVideo(id, video)),
    exportVideo: (id: string, adds: VideoAdds, burnSubtitles: boolean) => work((onProgress) => exportDubbing(id, adds, burnSubtitles, onProgress), id, VIDEO, adds),
    /** Resolves when everything the user typed so far was saved, or could not be. */
    settled: async () => void (await saving.current),
    /** The same, and tells the user when something could not be. Resolves to whether all of it was saved. */
    allSaved: async () => {
      await saving.current;
      const isLost = lost.current;
      lost.current = false;
      if (isLost) toast.error("Có thay đổi chưa lưu được. Hãy xem lại lời, rồi bấm lần nữa.");
      return !isLost;
    },
    /** The finished video once more, with what was changed since. */
    remake: (id: string, replace: boolean) => work((onProgress) => remakeDubbing(id, replace, onProgress), id, VIDEO),
    cancel: () => {
      stopped.current = true;
      setRunning((previous) => previous && { ...previous, cancelling: true });
      void cancelDubbing();
    },
  };
}

export type DubbingState = ReturnType<typeof useDubbing>;
