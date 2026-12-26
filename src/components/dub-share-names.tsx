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
import type { WithoutNames } from "@/lib/dub-queue-api";

interface Props {
  /** Who could use them. Null while nothing is asked. */
  count: WithoutNames | null;
  onAnswer: (share: boolean) => void;
  onClose: () => void;
}

/** Asked when one episode is approved whose names the others do not have. */
export function DubShareNames({ count, onAnswer, onClose }: Props) {
  const { videos, later } = count ?? { videos: 0, later: false };
  const others = [videos > 0 && `${videos} ${later ? "tập" : "video"} chưa duyệt`, later && "các tập thêm sau"].filter(Boolean).join(" và ");
  return (
    <AlertDialog open={count !== null} onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Dùng tên và ghi chú của tập này cho {others}?</AlertDialogTitle>
          <AlertDialogDescription>
            {videos > 0
              ? "Video nào đã dịch thì được dịch lại theo tên mới. Câu bạn đã tự sửa được giữ nguyên, tên riêng và ghi chú sẵn có của từng video vẫn còn."
              : "Tập bạn thêm vào phim này sau này sẽ có sẵn tên và ghi chú đó."}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={() => onAnswer(false)}>Chỉ tập này</AlertDialogCancel>
          <AlertDialogAction onClick={() => onAnswer(true)}>{videos > 0 ? `Dùng cho ${videos} video` : "Dùng cho tập sau"}</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
