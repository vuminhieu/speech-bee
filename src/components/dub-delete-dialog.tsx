import { FolderOpenIcon } from "@phosphor-icons/react";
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
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { type FinishedVideos, finishedVideos, showDubbedVideo } from "@/lib/dubbing-api";
import { errorMessage, fileSize } from "@/lib/format";

interface Props {
  /** Mount it with `key={id}`, so that the choice is never carried over to another dubbing. */
  id: string;
  name: string;
  /** Its file is damaged, so nothing is known about its videos. */
  damaged: boolean;
  onClose: () => void;
  onDelete: (withVideos: boolean) => void;
}

export function DubDeleteDialog({ id, name, damaged, onClose, onDelete }: Props) {
  const [found, setFound] = useState<FinishedVideos | null>(null);
  const [withVideos, setWithVideos] = useState(false);

  useEffect(() => {
    let left = false;
    if (!damaged) finishedVideos(id).then((videos) => !left && setFound(videos), (e) => !left && toast.error(errorMessage(e)));
    return () => {
      left = true;
    };
  }, [id, damaged]);

  const offered = found?.videos.filter((video) => video.keptBecause === null) ?? [];
  const kept = found?.videos.filter((video) => video.keptBecause !== null) ?? [];

  return (
    <AlertDialog open onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Xóa bản lồng tiếng “{name}”?</AlertDialogTitle>
          <AlertDialogDescription>Lời đã sửa và giọng đã đọc sẽ mất. Video gốc luôn được giữ nguyên.</AlertDialogDescription>
        </AlertDialogHeader>
        {offered.length > 0 && (
          <div className="text-sm">
            <label className="flex cursor-pointer items-center gap-2.5 font-medium">
              <Checkbox checked={withVideos} onCheckedChange={(checked) => setWithVideos(checked === true)} />
              Xóa cả video đã xuất, chuyển vào Thùng rác
            </label>
            <ul className="text-muted-foreground mt-1.5 grid gap-1 pl-6.5">
              {offered.map(({ path, bytes, subtitles }) => (
                <li key={path} className="selectable [overflow-wrap:anywhere]">
                  {path} ({fileSize(bytes)}
                  {subtitles && ", kèm tệp phụ đề"})
                </li>
              ))}
            </ul>
          </div>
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
        {found?.unknown && (
          <div className="text-sm">
            <p className="text-muted-foreground">Ứng dụng không chắc video này do bản lồng tiếng này tạo ra, nên giữ lại:</p>
            <p className="selectable mt-1 [overflow-wrap:anywhere]">{found.unknown}</p>
            <Button variant="outline" size="sm" className="mt-2" onClick={() => void showDubbedVideo(id).catch((e) => toast.error(errorMessage(e)))}>
              <FolderOpenIcon /> Mở thư mục
            </Button>
          </div>
        )}
        <AlertDialogFooter>
          <AlertDialogCancel>Giữ lại</AlertDialogCancel>
          <AlertDialogAction variant="destructive" onClick={() => onDelete(withVideos)}>
            {withVideos ? "Xóa cả video" : "Xóa bản này"}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
