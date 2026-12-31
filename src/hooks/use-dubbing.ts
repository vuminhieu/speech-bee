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
  dismissPendingExport,
  type Dubbing,
  type DubbingLanguage,
  type DubbingProgress,
  type DubbingSettings,
  type DubLine,
  type DubbingSummary,
  editDubbingLine,
  type ExportChoice,
  exportDubbing,
  type LineChange,
  type LineEdit,
  listDubbings,
  moveDubbingVideo,
  openDubbing,
  readDubbingAgain,
  redoDubbing,
  renameDubbing,
  runDubbing,
  swapDubbingTexts,
  trimDubbing,
  type SubtitleSource,
  type TextSwap,
  type VideoAdds,
} from "@/lib/dubbing-api";
import { exportStopNotice, stoppedBeforeSaveNotice } from "@/lib/dub-export";
import { placesOf } from "@/lib/dub-line-edit";
import type { Redo } from "@/lib/dub-redo";
import { hasVideo } from "@/lib/dub-state";
import { keptText, trashedText } from "@/lib/deleted-text";
import { errorMessage, fileSize } from "@/lib/format";
import { stopPlayback } from "@/lib/playback";
import {
  FailedChangeTracker,
  type FailedChangeSpec,
  finalizeSaveAll,
  keysForLineChanges,
  keysForTextSwaps,
  onBeforeClose,
  onFieldDiscarded,
  type SaveResult,
  saveTypedInOrder,
} from "@/lib/unsaved-text";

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

/** What swapping line texts did. */
export interface SwappedTexts {
  now: Dubbing;
  swaps: TextSwap[];
  skipped: number[];
  gone: number;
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
  /** Changes that failed to save since the last work, keyed by target so a later success clears only that key. */
  const failedChanges = useRef(new FailedChangeTracker());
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
  const update = useCallback(
    (request: (markKeys: (specs: FailedChangeSpec[]) => void) => Promise<Dubbing | null>, typed = false) => {
      const next = saving.current.then(async () => {
        let specs: FailedChangeSpec[] = [];
        try {
          const changed = await request((nextSpecs) => {
            specs = nextSpecs;
          });
          if (changed) show(changed);
          if (typed && specs.length > 0) failedChanges.current.clearKeys(specs.map((spec) => spec.key));
          setError(null);
          return true;
        } catch (e) {
          const message = errorMessage(e);
          toast.error(message);
          if (typed) failedChanges.current.record(specs, message);
          return false;
        }
      });
      saving.current = next;
      return next;
    },
    [show],
  );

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
      const isLost = failedChanges.current.hasAny();
      failedChanges.current.clear();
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
      const saved = await update(async (markKeys) => {
        const open = newest.current;
        // Another dubbing may have been opened meanwhile, which has to stay on the screen.
        if (open?.id !== id) return null;
        const from = kind === "remove" ? open.lines : open.removed;
        const places = placesOf(shown, from);
        const indices = wanted.flatMap((index) => places[index] ?? []);
        if (indices.length === 0) return null;
        markKeys([{ key: `lines:${kind}`, kind: "other" }]);
        const now = await editDubbingLine(id, { kind, indices });
        done = { moved: indices.map((index) => from[index]), before: open.lines, now };
        return now;
      }, true);
      return saved ? done : null;
    },
    [update],
  );

  /**
   * Swaps `vi`, `spoken` and `edited` of lines in one atomic command. `make` runs against the newest lines
   * when it is this call's turn. Resolves to null on failure or if another dubbing is open.
   */
  const swapTexts = useCallback(
    async (id: string, make: (lines: DubLine[]) => { swaps: TextSwap[]; gone: number }) => {
      let done = null as SwappedTexts | null;
      const saved = await update(async (markKeys) => {
        const open = newest.current;
        if (open?.id !== id) return null;
        const { swaps, gone } = make(open.lines);
        if (swaps.length === 0) {
          done = { now: open, swaps: [], skipped: [], gone };
          return null;
        }
        markKeys(keysForTextSwaps(swaps));
        const result = await swapDubbingTexts(id, swaps);
        done = { now: result.dubbing, swaps, skipped: result.skipped, gone };
        return result.dubbing;
      }, true);
      return saved ? done : null;
    },
    [update],
  );

  /** Runs `exportDubbing` and shows accurate notices for post-save stop, verified pre-save stop, and `.srt` warnings. */
  const runExportCall = async (id: string, choice: ExportChoice, onProgress: (progress: DubbingProgress) => void) => {
    const res = await exportDubbing(id, choice, onProgress);
    const stopNotice = exportStopNotice(res);
    if (stopNotice?.stoppedBeforeSave) {
      toast.info(stopNotice.message);
      return { dubbing: null, notifiedStop: true };
    }
    if (stopNotice) toast.info(stopNotice.message, { duration: 10_000 });
    if (res.warning) toast.warning(res.warning, { duration: 10_000 });
    return { dubbing: res.dubbing, notifiedStop: false };
  };

  /** Everything up to the finished video, or to a translation that has to be approved first. */
  const run = (id: string) => work((onProgress) => runDubbing(id, true, onProgress), id, newest.current?.approved === false ? TRANSLATION : VIDEO);

  /** Flushes dirty line fields and pending saves before closing or updating the app, without showing the retry toast. */
  const saveAll = useCallback(async (): Promise<SaveResult> => {
    const typedResult = await saveTypedInOrder(() => saving.current);
    return finalizeSaveAll(typedResult, failedChanges.current);
  }, []);

  useEffect(() => onBeforeClose(saveAll), [saveAll]);
  useEffect(() => onFieldDiscarded((key) => failedChanges.current.clearKeys([key])), []);

  return {
    list,
    current,
    running,
    finished,
    error,
    reload,
    run,
    /** Goes on with what was stopped. A video that was made before gets the new one beside it, wherever that is. */
    goOn: async (id: string) => {
      const project = newest.current;
      let notifiedStop = false;
      let failed = false;
      const done = await (project?.approved && hasVideo(project)
        ? work(
            async (onProgress) => {
              try {
                const out = await runExportCall(
                  id,
                  { adds: project.adds, burnSubtitles: project.burnSubtitles, place: { kind: "new", at: null } },
                  onProgress,
                );
                notifiedStop = out.notifiedStop;
                return out.dubbing;
              } catch (e) {
                failed = true;
                throw e;
              }
            },
            id,
            VIDEO,
          )
        : work(
            async (onProgress) => {
              try {
                return await runDubbing(id, true, onProgress);
              } catch (e) {
                failed = true;
                throw e;
              }
            },
            id,
            newest.current?.approved === false ? TRANSLATION : VIDEO,
          ));
      if (!done && !notifiedStop && !failed && stopped.current) {
        toast.info(stoppedBeforeSaveNotice(false));
      }
      return done;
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
      failedChanges.current.clear();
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
      failedChanges.current.clear();
      return update(() => openDubbing(id));
    },
    close: async () => {
      stopPlayback();
      await saving.current;
      failedChanges.current.clear();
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
    dismissPendingExport: (id: string) => update(() => dismissPendingExport(id)),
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
      (id: string, changesFor: (lines: DubLine[]) => LineChange[]) =>
        update((markKeys) => {
          const changes = changesFor(newest.current?.lines ?? []);
          markKeys(keysForLineChanges(changes));
          return changeDubbingLines(id, changes);
        }, true),
      [update],
    ),
    swapTexts,
    moveLines,
    /** Its number is that of a line in `shown`, and others may have been deleted before it is its turn. */
    editLine: (id: string, shown: DubLine[], edit: Extract<LineEdit, { index: number }>) =>
      update(async (markKeys) => {
        const index = placesOf(shown, newest.current?.lines ?? [])[edit.index];
        if (index === undefined) throw new Error("Câu này vừa thay đổi. Hãy xem lại.");
        markKeys([{ key: `line:${index}:edit`, kind: "other" }]);
        return editDubbingLine(id, { ...edit, index });
      }, true),
    changeSettings: (id: string, settings: DubbingSettings) =>
      update((markKeys) => {
        markKeys([{ key: "settings", kind: "other" }]);
        return changeDubbingSettings(id, settings);
      }, true),
    /** Makes it again with these options: always writes a new file (never overwrites), or stops for review. */
    redo: async (id: string, settings: DubbingSettings, redo: Redo, stopForReview: boolean) => {
      const stops = stopForReview && redo.from !== "video";
      const before = newest.current;
      const hadVideo = before !== null && hasVideo(before);
      const language = redo.from === "words" ? redo.language : before?.language;
      if (busy.current) return null;
      // First, so that nothing the user chose is lost when the rest is refused.
      void update((markKeys) => {
        markKeys([{ key: "settings", kind: "other" }]);
        return changeDubbingSettings(id, settings);
      }, true);
      let notifiedStop = false;
      let failed = false;
      const done = await work(
        async (onProgress) => {
          try {
            await redoDubbing(id, settings, redo, stops);
            if (stopped.current) return null;
            if (hadVideo && !stops) {
              const out = await runExportCall(
                id,
                { adds: settings.adds, burnSubtitles: settings.burnSubtitles, place: { kind: "new", at: null } },
                onProgress,
              );
              notifiedStop = out.notifiedStop;
              return out.dubbing;
            }
            return await runDubbing(id, !stops, onProgress);
          } catch (e) {
            failed = true;
            throw e;
          }
        },
        id,
        stops ? TRANSLATION : VIDEO,
        settings.adds,
        language,
        redo.from === "words" ? redo.subtitles?.inVideo === true : undefined,
      );
      if (!done && !notifiedStop && !failed && stopped.current) {
        toast.info(stoppedBeforeSaveNotice(false));
      }
      return done;
    },
    moveVideo: (id: string, video: string) => update(() => moveDubbingVideo(id, video)),
    exportVideo: async (id: string, choice: ExportChoice) => {
      let notifiedStop = false;
      let failed = false;
      const done = await work(
        async (onProgress) => {
          try {
            const out = await runExportCall(id, choice, onProgress);
            notifiedStop = out.notifiedStop;
            return out.dubbing;
          } catch (e) {
            failed = true;
            throw e;
          }
        },
        id,
        VIDEO,
        choice.adds,
      );
      if (!done && !notifiedStop && !failed && stopped.current) {
        toast.info(stoppedBeforeSaveNotice(false));
      }
      return done;
    },
    /** Resolves when everything the user typed so far was saved, or could not be. */
    settled: async () => void (await saving.current),
    /** The same, and tells the user when something could not be. Resolves to whether all of it was saved. */
    allSaved: async () => {
      await saving.current;
      const isLost = failedChanges.current.hasAny();
      failedChanges.current.clear();
      if (isLost) toast.error("Có thay đổi chưa lưu được. Hãy xem lại lời, rồi bấm lần nữa.");
      return !isLost;
    },
    saveAll,
    cancel: () => {
      stopped.current = true;
      setRunning((previous) => previous && { ...previous, cancelling: true });
      void cancelDubbing();
    },
  };
}

export type DubbingState = ReturnType<typeof useDubbing>;
