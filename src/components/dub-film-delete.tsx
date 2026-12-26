import { useState } from "react";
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
import { Checkbox } from "@/components/ui/checkbox";

interface Props {
  name: string;
  episodes: number;
  /** Episodes with a finished video. */
  exported: number;
  onClose: () => void;
  onDelete: (withVideos: boolean) => void;
}

export function DubFilmDelete({ name, episodes, exported, onClose, onDelete }: Props) {
  const [withVideos, setWithVideos] = useState(false);
  return (
    <AlertDialog open onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            Xóa phim “{name}”{episodes > 0 && ` và ${episodes} tập`}?
          </AlertDialogTitle>
          <AlertDialogDescription>
            {episodes > 0 && "Lời đã sửa và giọng đã đọc của mọi tập sẽ mất. "}Tùy chọn chung và tên riêng của phim cũng mất. Video gốc luôn được giữ nguyên.
          </AlertDialogDescription>
        </AlertDialogHeader>
        {exported > 0 && (
          <label className="flex cursor-pointer items-center gap-2.5 text-sm font-medium">
            <Checkbox checked={withVideos} onCheckedChange={(checked) => setWithVideos(checked === true)} />
            Xóa cả video đã xuất của {exported} tập, chuyển vào Thùng rác
          </label>
        )}
        <AlertDialogFooter>
          <AlertDialogCancel>Giữ lại</AlertDialogCancel>
          <AlertDialogAction variant="destructive" onClick={() => onDelete(withVideos)}>
            {withVideos ? "Xóa cả video" : "Xóa phim"}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

export function DubFilmUngroup({ name, episodes, onClose, onUngroup }: Pick<Props, "name" | "episodes" | "onClose"> & { onUngroup: () => void }) {
  return (
    <AlertDialog open onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Bỏ nhóm phim “{name}”?</AlertDialogTitle>
          <AlertDialogDescription>
            {episodes} tập vẫn còn nguyên, giữ tên đang có, và thành các video riêng ở trang đầu. Tùy chọn chung của phim sẽ mất. Không gom lại thành phim được nữa.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Để nguyên</AlertDialogCancel>
          <AlertDialogAction onClick={onUngroup}>Bỏ nhóm</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
