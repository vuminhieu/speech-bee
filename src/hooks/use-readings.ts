import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { toast } from "sonner";
import { deleteWithUndo } from "@/lib/delete-with-undo";
import { errorMessage } from "@/lib/format";
import { deletingReadings, listReadings, openReading, type ReadingDetails, renameReading, type SavedReading } from "@/lib/saved-api";

const PAGE = 200;

export interface Take extends SavedReading {
  /** Will be gone when the app closes. */
  unsaved?: boolean;
}

/** "Minh Đức, 1,2×" */
export const takeSettings = (take: Take) => `${take.voiceName}, ${take.speed.toLocaleString("vi-VN")}×`;

export interface Readings {
  /** Newest first. */
  takes: Take[];
  total: number;
  notice: string | null;
  /** Lists a new reading. */
  add: (take: SavedReading, details: ReadingDetails, notSaved: string | null) => Promise<void>;
  remove: (take: Take) => void;
  /** An empty name brings back the one of the voice. */
  rename: (take: Take, name: string) => Promise<void>;
  details: (id: string) => Promise<ReadingDetails>;
  showMore: () => void;
  reload: () => Promise<void>;
}

export function useReadings(): Readings {
  const [saved, setSaved] = useState<{ readings: SavedReading[]; total: number; notice: string | null }>({ readings: [], total: 0, notice: null });
  const [unsaved, setUnsaved] = useState<Take[]>([]);
  /** Those that are not in the database can only be found here. */
  const unsavedDetails = useRef(new Map<string, ReadingDetails>());
  const limit = useRef(PAGE);
  const newestReload = useRef(0);

  const reload = useCallback(async () => {
    const current = ++newestReload.current;
    try {
      const list = await listReadings(limit.current);
      if (current === newestReload.current) setSaved(list);
    } catch (e) {
      toast.error(errorMessage(e));
    }
  }, []);

  useEffect(() => void reload(), [reload]);

  const add = useCallback(
    async (take: SavedReading, details: ReadingDetails, notSaved: string | null) => {
      if (notSaved === null) return reload();
      unsavedDetails.current.set(take.id, details);
      setUnsaved((previous) => [{ ...take, unsaved: true }, ...previous]);
      toast.warning(`Bản đọc này sẽ mất khi đóng ứng dụng, hãy lưu tệp WAV nếu cần. ${notSaved}`, { duration: 15_000 });
    },
    [reload],
  );

  const remove = useCallback(
    (take: Take) => {
      const message = `Đã xóa bản đọc “${take.name ?? takeSettings(take)}”`;
      if (!take.unsaved) return void deleteWithUndo(take.id, message, deletingReadings, () => void reload());
      setUnsaved((previous) => previous.filter((other) => other.id !== take.id));
      // Its sound stays in the cache until the next start, so undo only has to list it again.
      toast(message, { action: { label: "Hoàn tác", onClick: () => setUnsaved((previous) => [take, ...previous]) } });
    },
    [reload],
  );

  const rename = useCallback(
    async (take: Take, name: string) => {
      if (take.unsaved) return setUnsaved((previous) => previous.map((other) => (other.id === take.id ? { ...other, name: name || null } : other)));
      try {
        await renameReading(take.id, name);
      } catch (e) {
        toast.error(errorMessage(e));
      }
      await reload();
    },
    [reload],
  );

  const details = useCallback(async (id: string) => unsavedDetails.current.get(id) ?? (await openReading(id)), []);

  const showMore = useCallback(() => {
    limit.current += PAGE;
    void reload();
  }, [reload]);

  const takes = useMemo(
    () => (unsaved.length === 0 ? saved.readings : [...unsaved, ...saved.readings].sort((a, b) => b.createdAt - a.createdAt)),
    [saved, unsaved],
  );
  return { takes, total: saved.total + unsaved.length, notice: saved.notice, add, remove, rename, details, showMore, reload };
}
