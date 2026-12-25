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

interface Props {
  /** How many videos could use them. Null while nothing is asked. */
  count: number | null;
  onAnswer: (share: boolean) => void;
  onClose: () => void;
}

/** Asked when one episode is approved whose names the others do not have. */
export function DubShareNames({ count, onAnswer, onClose }: Props) {
  return (
    <AlertDialog open={count !== null} onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Dùng tên và ghi chú của tập này cho {count ?? 0} video chưa duyệt?</AlertDialogTitle>
          <AlertDialogDescription>
            Video nào đã dịch thì được dịch lại theo tên mới. Câu bạn đã tự sửa được giữ nguyên, tên riêng và ghi chú sẵn có của từng video vẫn còn.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={() => onAnswer(false)}>Chỉ tập này</AlertDialogCancel>
          <AlertDialogAction onClick={() => onAnswer(true)}>Dùng cho {count ?? 0} video</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
