import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import {
  addDownloads,
  type AddedLinks,
  chooseDownloadFolder,
  deleteDownload,
  type Download,
  type DownloadProgress,
  type DownloadTools,
  downloadTools,
  listDownloads,
  removeDownload,
  runDownload,
  stopDownload,
  updateDownloadTools,
} from "@/lib/download-api";
import { overallShare } from "@/lib/download-text";
import { keptText, trashedText } from "@/lib/deleted-text";
import { errorMessage } from "@/lib/format";

export interface ActiveDownload {
  /** Null while it waits for its turn. */
  progress: DownloadProgress | null;
  stopping: boolean;
}

interface Work {
  active: Record<string, ActiveDownload>;
  /** Finished since nothing was running, for the overall progress. */
  finished: number;
}

export function useDownloads() {
  const [tools, setTools] = useState<DownloadTools | null>(null);
  const [folder, setFolder] = useState("");
  const [list, setList] = useState<Download[]>([]);
  const [{ active, finished }, setWork] = useState<Work>({ active: {}, finished: 0 });
  const [updating, setUpdating] = useState(false);
  /** Set at the click itself, before the button is gone. */
  const busy = useRef(new Set<string>());

  const reload = useCallback(async () => {
    try {
      const saved = await listDownloads();
      setFolder(saved.folder);
      setList(saved.downloads);
      setTools(await downloadTools());
    } catch (e) {
      toast.error(errorMessage(e));
    }
  }, []);
  useEffect(() => void reload(), [reload]);

  /** Changes a running one. Messages that arrive after its end are ignored. */
  const change = useCallback((id: string, part: Partial<ActiveDownload>) => {
    setWork((work) => (work.active[id] ? { ...work, active: { ...work.active, [id]: { ...work.active[id], ...part } } } : work));
  }, []);

  const start = useCallback(
    async (id: string) => {
      if (busy.current.has(id)) return;
      busy.current.add(id);
      setWork((work) => ({ ...work, active: { ...work.active, [id]: { progress: null, stopping: false } } }));
      let isFinished = false;
      try {
        const done = await runDownload(id, (progress) => change(id, { progress }));
        isFinished = done.bytes !== null;
        setList((all) => all.map((download) => (download.id === id ? done : download)));
      } catch (e) {
        toast.error(errorMessage(e));
      } finally {
        busy.current.delete(id);
        setWork(({ active: { [id]: _ended, ...rest }, finished }) => ({
          active: rest,
          finished: Object.keys(rest).length === 0 ? 0 : finished + (isFinished ? 1 : 0),
        }));
      }
    },
    [change],
  );

  return {
    tools,
    folder,
    list,
    active,
    updating,
    /** Of everything that runs or waits, 0 to 1, or null when nothing does. */
    share: overallShare(
      Object.values(active).map(({ progress }) => progress?.share ?? 0),
      finished,
    ),
    reload,
    start,
    /** Downloads every link in the text. Returns the links that cannot be, or null when nothing was understood. */
    add: async (text: string): Promise<AddedLinks["refused"] | null> => {
      try {
        const added = await addDownloads(text);
        setList(added.downloads);
        if (added.known > 0) toast.info(added.known === 1 ? "Có một video đã nằm trong danh sách." : `Có ${added.known} video đã nằm trong danh sách.`);
        for (const id of added.start) void start(id);
        return added.refused;
      } catch (e) {
        toast.error(errorMessage(e));
        return null;
      }
    },
    stop: (id: string) => {
      change(id, { stopping: true });
      void stopDownload(id);
    },
    remove: async (id: string) => {
      try {
        await removeDownload(id);
        setList((all) => all.filter((download) => download.id !== id));
      } catch (e) {
        toast.error(errorMessage(e));
      }
    },
    /** With its files. */
    deleteVideos: async (id: string) => {
      try {
        const result = await deleteDownload(id);
        if (result.deleted) toast.success(trashedText(result) || "Đã bỏ khỏi danh sách");
        else toast.error(`${keptText(result)} ${trashedText(result)}`, { duration: 20_000 });
      } catch (e) {
        toast.error(errorMessage(e));
      }
      await reload();
    },
    chooseFolder: async () => {
      try {
        const chosen = await chooseDownloadFolder();
        if (chosen !== null) setFolder(chosen);
      } catch (e) {
        toast.error(errorMessage(e));
      }
    },
    updateTools: async () => {
      setUpdating(true);
      try {
        const version = await updateDownloadTools();
        toast.success(version === tools?.version ? `Bộ tải ${version} đã là bản mới nhất.` : `Đã cập nhật bộ tải lên ${version}.`);
        setTools({ missing: [], version });
      } catch (e) {
        toast.error(errorMessage(e));
      } finally {
        setUpdating(false);
      }
    },
  };
}
