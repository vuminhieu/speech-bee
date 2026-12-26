import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { keptText } from "@/lib/deleted-text";
import type { DubbingSettings, DubbingSummary } from "@/lib/dubbing-api";
import { changeFilmFolder, changeFilmSettings, deleteFilm, type Film, listFilms, renameFilm, ungroupFilm } from "@/lib/film-api";
import { errorMessage } from "@/lib/format";

/** Films with their options. `list` are the dubbings, which tell when a film may have come or gone. `onChange`: names of dubbings changed. */
export function useFilms(list: DubbingSummary[], onChange: () => Promise<void>) {
  const [films, setFilms] = useState<Film[]>([]);
  /** Options that were not saved yet, by film. Someone may still be typing. */
  const unsaved = useRef(new Map<string, { settings: DubbingSettings; timer: ReturnType<typeof setTimeout> }>());

  const reload = useCallback(async () => {
    try {
      const found = await listFilms();
      setFilms(found.map((film) => ({ ...film, settings: unsaved.current.get(film.id)?.settings ?? film.settings })));
    } catch (e) {
      toast.error(errorMessage(e));
    }
  }, []);
  useEffect(() => void reload(), [reload, list]);

  const save = useCallback(async (id: string) => {
    const waiting = unsaved.current.get(id);
    if (!waiting) return;
    clearTimeout(waiting.timer);
    unsaved.current.delete(id);
    await changeFilmSettings(id, waiting.settings).catch((e) => toast.error(errorMessage(e)));
  }, []);

  /** Tells the user when it fails. Resolves to whether it worked. */
  const attempt = async (work: () => Promise<unknown>) => {
    try {
      await work();
      return true;
    } catch (e) {
      toast.error(errorMessage(e));
      return false;
    } finally {
      await onChange();
      await reload();
    }
  };

  return {
    films,
    change: (id: string, settings: DubbingSettings) => {
      setFilms((previous) => previous.map((film) => (film.id === id ? { ...film, settings } : film)));
      clearTimeout(unsaved.current.get(id)?.timer);
      unsaved.current.set(id, { settings, timer: setTimeout(() => void save(id), 600) });
    },
    /** Resolves when all that was changed is saved. */
    settled: save,
    rename: (id: string, name: string) => attempt(() => renameFilm(id, name)),
    move: (id: string, folder: string) => attempt(() => changeFilmFolder(id, folder)),
    ungroup: (id: string) => attempt(() => ungroupFilm(id)),
    remove: (id: string, withVideos: boolean) =>
      attempt(async () => {
        const { deleted, trashed, kept } = await deleteFilm(id, withVideos);
        const moved = trashed.length > 0 ? ` Đã chuyển ${trashed.length} tệp vào Thùng rác.` : "";
        if (deleted) toast.success(`Đã xóa phim.${moved}`);
        else toast.error(`Còn tập chưa xóa được. ${keptText({ kept })}${moved}`, { duration: 20_000 });
      }),
  };
}

export type FilmsState = ReturnType<typeof useFilms>;
