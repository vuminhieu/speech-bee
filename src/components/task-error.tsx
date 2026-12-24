import { WarningCircleIcon } from "@phosphor-icons/react";
import { Button } from "@/components/ui/button";

/** A failed task, shown where its result would be until the user retries or starts another. */
export function TaskError({ message, onRetry }: { message: string; onRetry?: () => void }) {
  return (
    <div role="alert" className="border-destructive/40 flex items-center gap-3 rounded-lg border px-3 py-2 text-sm">
      <WarningCircleIcon className="text-destructive size-5 shrink-0" />
      <p className="selectable text-destructive mr-auto min-w-0 break-words">{message}</p>
      {onRetry && (
        <Button type="button" variant="outline" onClick={onRetry}>
          Thử lại
        </Button>
      )}
    </div>
  );
}
