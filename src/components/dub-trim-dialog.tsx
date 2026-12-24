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
import { fileSize } from "@/lib/format";

/** Said wherever large files can be removed. */
export const TRIM_MEANS = "Lời, giọng đã đọc và video đã xuất vẫn còn. Khi cần sửa hoặc xuất lại, ứng dụng dựng lại các tệp này, cần video gốc và card đồ họa.";

export function DubTrimDialog({ name, bytes, onClose, onTrim }: { name: string; bytes: number; onClose: () => void; onTrim: () => void }) {
  return (
    <AlertDialog open onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            Dọn {fileSize(bytes)} tệp nặng của “{name}”?
          </AlertDialogTitle>
          <AlertDialogDescription>{TRIM_MEANS}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Để nguyên</AlertDialogCancel>
          <AlertDialogAction onClick={onTrim}>Dọn tệp nặng</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
