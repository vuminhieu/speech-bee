import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { toast } from "sonner";
import { deleteWithUndo } from "@/lib/delete-with-undo";
import { baseName, errorMessage, excerpt } from "@/lib/format";
import { deletingTranscripts, listTranscripts, openTranscript, type SavedTranscript, type TranscriptEntry } from "@/lib/saved-api";

const PAGE = 200;

export interface ListedTranscript extends TranscriptEntry {
  /** Will be gone when the app closes. */
  unsaved?: boolean;
}

export interface Transcripts {
  /** Newest first. */
  entries: ListedTranscript[];
  total: number;
  notice: string | null;
  /** Lists a new one. */
  add: (transcript: SavedTranscript, notSaved: string | null) => void;
  open: (id: string) => Promise<SavedTranscript>;
  remove: (entry: ListedTranscript) => void;
  showMore: () => void;
  reload: () => Promise<void>;
}

export function useTranscripts(): Transcripts {
  const [list, setList] = useState<{ transcripts: TranscriptEntry[]; total: number; notice: string | null }>({ transcripts: [], total: 0, notice: null });
  /** Those the database would not take. */
  const [unsaved, setUnsaved] = useState<SavedTranscript[]>([]);
  const limit = useRef(PAGE);
  const newestReload = useRef(0);

  const reload = useCallback(async () => {
    const current = ++newestReload.current;
    try {
      const next = await listTranscripts(limit.current);
      if (current === newestReload.current) setList(next);
    } catch (e) {
      toast.error(errorMessage(e));
    }
  }, []);

  useEffect(() => void reload(), [reload]);

  const remove = useCallback(
    (entry: ListedTranscript) => {
      const message = `Đã xóa bản chép “${baseName(entry.path)}”, không đụng tới tệp gốc`;
      if (!entry.unsaved) return void deleteWithUndo(entry.id, message, deletingTranscripts, () => void reload());
      const removed = unsaved.filter(({ id }) => id === entry.id);
      setUnsaved((previous) => previous.filter(({ id }) => id !== entry.id));
      toast(message, { action: { label: "Hoàn tác", onClick: () => setUnsaved((previous) => [...removed, ...previous]) } });
    },
    [reload, unsaved],
  );

  const add = useCallback(
    (transcript: SavedTranscript, notSaved: string | null) => {
      if (notSaved === null) return void reload();
      setUnsaved((previous) => [{ ...transcript, id: crypto.randomUUID(), createdAt: Date.now() }, ...previous]);
      toast.warning(`Bản chép này sẽ mất khi đóng ứng dụng, hãy lưu tệp TXT nếu cần. ${notSaved}`, { duration: 15_000 });
    },
    [reload],
  );

  const open = useCallback(async (id: string) => unsaved.find((transcript) => transcript.id === id) ?? (await openTranscript(id)), [unsaved]);

  const entries = useMemo(() => {
    const own = unsaved.map(({ segments, ...rest }) => ({ ...rest, excerpt: excerpt(segments.map(({ text }) => text).join(" ")), unsaved: true }));
    return own.length === 0 ? list.transcripts : [...own, ...list.transcripts].sort((a, b) => b.createdAt - a.createdAt);
  }, [unsaved, list]);

  const showMore = useCallback(() => {
    limit.current += PAGE;
    void reload();
  }, [reload]);

  return { entries, total: list.total + unsaved.length, notice: list.notice, add, open, remove, showMore, reload };
}
