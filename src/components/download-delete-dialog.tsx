import { useEffect, useState } from "react";
import { toast } from "sonner";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { downloadedVideos } from "@/lib/download-api";
import type { FinishedVideo } from "@/lib/dubbing-api";
import { errorMessage, fileSize } from "@/lib/format";

/** Mount it with `key={id}`. */
export function DownloadDeleteDialog({ id, name, onClose, onDelete }: { id: string; name: string; onClose: () => void; onDelete: () => void }) {
  const [videos, setVideos] = useState<FinishedVideo[] | null>(null);

  useEffect(() => {
    let left = false;
    downloadedVideos(id).then((found) => !left && setVideos(found), (e) => !left && toast.error(errorMessage(e)));
    return () => {
      left = true;
    };
  }, [id]);

  const offered = videos?.filter((video) => video.keptBecause === null) ?? [];
  const kept = videos?.filter((video) => video.keptBecause !== null) ?? [];

  return (
    <AlertDialog open onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle className="[overflow-wrap:anywhere]">Xóa video “{name}”?</AlertDialogTitle>
          <AlertDialogDescription>
            {videos !== null && offered.length === 0
              ? "Không có tệp nào xóa được từ đây. Bạn vẫn bỏ được video khỏi danh sách bằng nút dấu nhân."
              : "Tệp được chuyển vào Thùng rác. Ổ đĩa chỉ trống ra khi bạn dọn Thùng rác."}
          </AlertDialogDescription>
        </AlertDialogHeader>
        {offered.length > 0 && (
          <ul className="text-muted-foreground grid gap-1 text-sm">
            {offered.map(({ path, bytes }) => (
              <li key={path} className="selectable [overflow-wrap:anywhere]">
                {path} ({fileSize(bytes)})
              </li>
            ))}
          </ul>
        )}
        {kept.length > 0 && (
          <div className="text-sm">
            <p className="font-medium">Video được giữ lại:</p>
            <ul className="text-muted-foreground mt-1.5 grid gap-1">
              {kept.map(({ path, keptBecause }) => (
                <li key={path} className="selectable [overflow-wrap:anywhere]">
                  {path}: {keptBecause}.
                </li>
              ))}
            </ul>
          </div>
        )}
        <AlertDialogFooter>
          <AlertDialogCancel>Giữ lại</AlertDialogCancel>
          <AlertDialogAction variant="destructive" disabled={offered.length === 0} onClick={onDelete}>
            Xóa video
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
