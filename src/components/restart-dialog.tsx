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
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onRestart: () => void;
}

/** Asked before the installer closes the app. */
export function RestartDialog({ open, onOpenChange, onRestart }: Props) {
  return (
    <AlertDialog open={open} onOpenChange={onOpenChange}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Khởi động lại để cập nhật?</AlertDialogTitle>
          <AlertDialogDescription>
            Việc đang chạy sẽ dừng lại. Bản đọc và lời chép đã lưu, văn bản đang nhập và giọng của bạn vẫn còn.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Để sau</AlertDialogCancel>
          <AlertDialogAction onClick={onRestart}>Khởi động lại</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
