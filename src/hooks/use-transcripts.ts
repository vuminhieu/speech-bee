import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { toast } from "sonner";
import { deleteWithUndo } from "@/lib/delete-with-undo";
import { baseName, errorMessage, excerpt } from "@/lib/format";
import { changeTranscript, deletingTranscripts, listTranscripts, openTranscript, renameTranscript, type SavedTranscript, type TranscriptEntry } from "@/lib/saved-api";

const PAGE = 200;

export interface ListedTranscript extends TranscriptEntry {
  /** Will be gone when the app closes. */
  unsaved?: boolean;
}

/** What the app calls it. */
export const titleOf = ({ name, path }: Pick<TranscriptEntry, "name" | "path">) => name ?? baseName(path);

export interface Transcripts {
  /** Newest first. */
  entries: ListedTranscript[];
  total: number;
  notice: string | null;
  /** Lists a new one and returns it with its id. */
  add: (transcript: SavedTranscript, notSaved: string | null) => SavedTranscript;
  /** An empty name brings back the one of the file. Resolves to false when it could not be saved. */
  rename: (id: string, name: string) => Promise<boolean>;
  /** Resolves to false when it could not be saved. */
  changeLine: (id: string, index: number, text: string) => Promise<boolean>;
  open: (id: string) => Promise<SavedTranscript>;
  remove: (entry: ListedTranscript) => void;
  showMore: () => void;
  reload: () => Promise<void>;
}

export const withLine = (transcript: SavedTranscript, index: number, text: string): SavedTranscript => ({
  ...transcript,
  segments: transcript.segments.map((segment, i) => (i === index ? { ...segment, text } : segment)),
});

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
      const message = `Đã xóa bản chép “${titleOf(entry)}”, không đụng tới tệp gốc`;
      if (!entry.unsaved) return void deleteWithUndo(entry.id, message, deletingTranscripts, () => void reload());
      const removed = unsaved.filter(({ id }) => id === entry.id);
      setUnsaved((previous) => previous.filter(({ id }) => id !== entry.id));
      toast(message, { action: { label: "Hoàn tác", onClick: () => setUnsaved((previous) => [...removed, ...previous]) } });
    },
    [reload, unsaved],
  );

  const add = useCallback(
    (transcript: SavedTranscript, notSaved: string | null) => {
      if (notSaved === null) {
        void reload();
        return transcript;
      }
      const listed = { ...transcript, id: crypto.randomUUID(), createdAt: Date.now() };
      setUnsaved((previous) => [listed, ...previous]);
      toast.warning(`Bản chép này sẽ mất khi đóng ứng dụng, hãy lưu tệp TXT nếu cần. ${notSaved}`, { duration: 15_000 });
      return listed;
    },
    [reload],
  );

  /** Changes one that is only here, or saves the change. */
  const change = useCallback(
    async (id: string, here: (transcript: SavedTranscript) => SavedTranscript, save: () => Promise<void>) => {
      if (unsaved.some((transcript) => transcript.id === id)) {
        setUnsaved((previous) => previous.map((transcript) => (transcript.id === id ? here(transcript) : transcript)));
        return true;
      }
      try {
        await save();
        void reload();
        return true;
      } catch (e) {
        toast.error(errorMessage(e));
        return false;
      }
    },
    [reload, unsaved],
  );
  const rename = useCallback((id: string, name: string) => change(id, (it) => ({ ...it, name: name || null }), () => renameTranscript(id, name)), [change]);
  const changeLine = useCallback((id: string, index: number, text: string) => change(id, (it) => withLine(it, index, text), () => changeTranscript(id, index, text)), [change]);

  const open = useCallback(async (id: string) => unsaved.find((transcript) => transcript.id === id) ?? (await openTranscript(id)), [unsaved]);

  const entries = useMemo(() => {
    const own = unsaved.map(({ segments, ...rest }) => ({ ...rest, excerpt: excerpt(segments.map(({ text }) => text).join(" ")), unsaved: true }));
    return own.length === 0 ? list.transcripts : [...own, ...list.transcripts].sort((a, b) => b.createdAt - a.createdAt);
  }, [unsaved, list]);

  const showMore = useCallback(() => {
    limit.current += PAGE;
    void reload();
  }, [reload]);

  return { entries, total: list.total + unsaved.length, notice: list.notice, add, rename, changeLine, open, remove, showMore, reload };
}
