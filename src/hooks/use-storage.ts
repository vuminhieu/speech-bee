import { useCallback, useEffect, useState } from "react";
import { toast } from "sonner";
import { keptText } from "@/lib/deleted-text";
import { deleteDownload } from "@/lib/download-api";
import { deleteDubbing, trimDubbing } from "@/lib/dubbing-api";
import { errorMessage, fileSize } from "@/lib/format";
import { type Deleting, deletingReadings, deletingTranscripts } from "@/lib/saved-api";
import { type StorageUsage, storageUsage } from "@/lib/storage-api";
import { forEach, type StorageItem } from "@/lib/storage-items";

const forGood = async (deleting: Deleting, id: string) => {
  await deleting.delete([id]);
  if ((await deleting.purge([id])) > 0) throw new Error("Chương trình khác đang dùng tệp này. Tệp sẽ được xóa khi bạn mở lại Speech Bee.");
};

const deleteVideos = async (id: string) => {
  const result = await deleteDownload(id);
  if (!result.deleted) throw new Error(keptText(result));
};

const deleteItem = ({ kind, id }: StorageItem) => {
  if (kind === "dubbing") return deleteDubbing(id);
  if (kind === "download") return deleteVideos(id);
  return forGood(kind === "reading" ? deletingReadings : deletingTranscripts, id);
};

/** `onChanged` is called when other screens may show what is gone. */
export function useStorage(active: boolean, onChanged: () => void) {
  const [usage, setUsage] = useState<StorageUsage | null>(null);
  const [working, setWorking] = useState(false);

  const reload = useCallback(async () => {
    try {
      setUsage(await storageUsage());
    } catch (e) {
      toast.error(errorMessage(e));
    }
  }, []);

  useEffect(() => {
    if (active) void reload();
  }, [active, reload]);

  const work = async (items: StorageItem[], change: (item: StorageItem) => Promise<unknown>, done: (count: number) => string) => {
    setWorking(true);
    const failed = await forEach(items, change);
    if (failed.length < items.length) toast.success(done(items.length - failed.length));
    for (const { item, error } of failed) toast.error(`${item.name}: ${errorMessage(error)}`, { duration: 15_000 });
    onChanged();
    await reload();
    setWorking(false);
  };

  return {
    usage,
    working,
    remove: (items: StorageItem[]) => work(items, deleteItem, (count) => `Đã xóa ${count.toLocaleString("vi-VN")} mục`),
    trim: (items: StorageItem[]) => {
      let freed = 0;
      const trimOne = async ({ id }: StorageItem) => {
        freed += await trimDubbing(id);
      };
      return work(items, trimOne, () => `Đã dọn ${fileSize(freed)}`);
    },
  };
}
