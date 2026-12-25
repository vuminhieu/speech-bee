import { BroomIcon, TrashIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { Button } from "@/components/ui/button";
import { fileSize } from "@/lib/format";
import { type StorageItem, sum } from "@/lib/storage-items";

interface Props {
  picked: StorageItem[];
  /** Those among them with large working files. */
  trimmable: StorageItem[];
  disabled: boolean;
  onTrim: () => void;
  onRemove: () => void;
}

/** What can be done with the chosen items: a card beside the list, or a bar below it when the screen is narrow. */
export function StorageSelection({ picked, trimmable, disabled, onTrim, onRemove }: Props) {
  const some = picked.length > 0;
  const chosen = `Đã chọn ${picked.length.toLocaleString("vi-VN")} mục`;
  return (
    <section aria-label="Mục đã chọn" className="order-last">
      {/* Always there, because screen readers only announce changes in it. */}
      <p className="sr-only" role="status">
        {some && `${chosen}, ${fileSize(sum(picked))}`}
      </p>
      <div
        className={cn(
          "bg-surface-elevated studio-elevated items-center gap-2.5 border-t px-7 py-3 @min-[62rem]/screen:flex @min-[62rem]/screen:flex-col @min-[62rem]/screen:items-stretch @min-[62rem]/screen:rounded-2xl @min-[62rem]/screen:border @min-[62rem]/screen:p-4",
          some ? "flex" : "hidden @min-[62rem]/screen:bg-transparent @min-[62rem]/screen:shadow-none",
        )}
      >
        {some ? (
          <>
            <p className="mr-auto font-medium tabular-nums">
              {chosen} · {fileSize(sum(picked))}
            </p>
            {trimmable.length > 0 && (
              <Button variant="outline" disabled={disabled} onClick={onTrim}>
                <BroomIcon /> Dọn tệp nặng, lấy lại {fileSize(sum(trimmable, "freeableBytes"))}
              </Button>
            )}
            <Button variant="destructive" disabled={disabled} onClick={onRemove}>
              <TrashIcon /> Xóa
            </Button>
          </>
        ) : (
          <p className="text-muted-foreground text-sm">Đánh dấu ô ở đầu dòng để chọn những mục muốn xóa hoặc dọn.</p>
        )}
      </div>
    </section>
  );
}
