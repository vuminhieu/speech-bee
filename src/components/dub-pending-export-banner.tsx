import { PlayIcon, WarningCircleIcon, XIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { Button } from "@/components/ui/button";

interface Props {
  disabled?: boolean;
  className?: string;
  onResume: () => void;
  onDismiss: () => void;
}

/** Banner shown after startup recovered an export interrupted by an abrupt app exit. */
export function DubPendingExportBanner({ disabled = false, className, onResume, onDismiss }: Props) {
  return (
    <div
      role="status"
      className={cn(
        "bg-warning-soft text-warning border-warning/25 flex flex-wrap items-center justify-between gap-2 rounded-xl border py-2.5 pr-2 pl-4 text-sm short:py-1.5 short:text-xs",
        className,
      )}
    >
      <p className="flex min-w-0 flex-1 items-start gap-2">
        <WarningCircleIcon weight="fill" className="mt-0.5 size-4 shrink-0" aria-hidden />
        <span>
          Lần xuất trước chưa xong vì ứng dụng đã đóng giữa chừng. Lời và giọng đã làm vẫn được giữ.
        </span>
      </p>
      <div className="flex shrink-0 items-center gap-1.5">
        <Button type="button" variant="default" size="sm" disabled={disabled} onClick={onResume}>
          <PlayIcon weight="fill" /> Làm tiếp
        </Button>
        <Button
          type="button"
          variant="ghost"
          size="icon-sm"
          aria-label="Đóng thông báo lần xuất trước chưa xong"
          onClick={onDismiss}
        >
          <XIcon />
        </Button>
      </div>
    </div>
  );
}
