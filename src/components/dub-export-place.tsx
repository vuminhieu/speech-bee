import { FolderOpenIcon } from "@phosphor-icons/react";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { cn } from "cn";
import { useEffect, useId, useRef } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { nameTakenNotice } from "@/lib/dub-export";
import type { Refusal } from "@/lib/dubbing-api";

interface Props {
  stem: string;
  extension: string;
  folder: string;
  newPlace: string | null;
  nameTaken: boolean;
  refusal: Refusal | null;
  onStemChange: (stem: string) => void;
  onFolderChange: (folder: string) => void;
  onReset: () => void;
  onCollapse: () => void;
  onEnter: () => void;
}

/** Inline custom filename and folder editor inside the "Lưu thành tệp mới" card. */
export function DubExportPlace({
  stem,
  extension,
  folder,
  newPlace,
  nameTaken,
  refusal,
  onStemChange,
  onFolderChange,
  onReset,
  onCollapse,
  onEnter,
}: Props) {
  const inputId = useId();
  const statusId = useId();
  const extHintId = useId();
  const stemInput = useRef<HTMLInputElement>(null);
  const folderButton = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    const input = stemInput.current;
    if (!input) return;
    input.focus();
    input.select();
  }, []);

  const hasBadName = refusal?.code === "badName";
  const hasFolderGone = refusal?.code === "folderGone";
  const showNameTaken = !hasBadName && !hasFolderGone && nameTaken && newPlace !== null;
  const describedBy = [hasBadName || showNameTaken ? statusId : null, extension ? extHintId : null].filter(Boolean).join(" ") || undefined;

  const pickFolder = async () => {
    try {
      const picked = await openDialog({ directory: true, defaultPath: folder || undefined });
      if (typeof picked === "string" && picked.length > 0) {
        onFolderChange(picked);
      }
    } finally {
      folderButton.current?.focus();
    }
  };

  return (
    <div className="mt-3 grid min-w-0 grid-cols-1 gap-3 border-t pt-3">
      <div className="grid min-w-0 grid-cols-1 gap-1.5">
        <Label htmlFor={inputId} className="text-xs font-medium">
          Tên tệp
        </Label>
        <div className="flex min-w-0 items-center gap-1.5">
          <Input
            ref={stemInput}
            id={inputId}
            value={stem}
            aria-label="Tên tệp video, không cần ghi đuôi"
            aria-invalid={hasBadName || undefined}
            aria-describedby={describedBy}
            className={cn("min-w-0 flex-1", hasBadName && "border-destructive focus-visible:border-destructive")}
            onChange={(e) => onStemChange(e.target.value)}
            onKeyDown={(e) => {
              if (e.nativeEvent.isComposing || e.keyCode === 229) return;
              if (e.key === "Enter") {
                e.preventDefault();
                if (!hasBadName && !hasFolderGone) onEnter();
              }
            }}
          />
          {extension && (
            <span className="bg-muted text-muted-foreground shrink-0 rounded-md border px-2.5 py-1.5 text-sm font-medium select-none" aria-hidden="true">
              {extension}
            </span>
          )}
        </div>
        {extension && (
          <span id={extHintId} className="sr-only">
            Đuôi tệp giữ nguyên là {extension}
          </span>
        )}
        {hasBadName && (
          <p id={statusId} role="alert" className="text-destructive text-xs">
            {refusal.message}
          </p>
        )}
        {showNameTaken && (
          <p id={statusId} role="status" aria-live="polite" className="bg-accent/50 text-accent-foreground rounded-md px-2.5 py-1.5 text-xs [overflow-wrap:anywhere]">
            {nameTakenNotice(newPlace)}
          </p>
        )}
      </div>

      <div className="grid min-w-0 grid-cols-1 gap-1.5">
        <span className="text-xs font-medium">Thư mục lưu</span>
        <div className="flex min-w-0 flex-wrap items-center gap-2">
          <div
            title={folder}
            className={cn(
              "bg-muted/60 min-w-0 flex-1 truncate rounded-md border px-2.5 py-1.5 text-xs",
              hasFolderGone && "border-destructive/40 text-destructive",
            )}
          >
            {folder}
          </div>
          <Button ref={folderButton} type="button" variant="outline" size="sm" onClick={() => void pickFolder()}>
            <FolderOpenIcon /> Chọn thư mục…
          </Button>
        </div>
        {hasFolderGone && (
          <p role="alert" className="text-destructive text-xs">
            {refusal.message}
          </p>
        )}
      </div>

      <div className="flex flex-wrap items-center justify-between gap-2">
        <Button type="button" variant="ghost" size="xs" onClick={onReset}>
          Dùng lại chỗ mặc định
        </Button>
        <Button type="button" variant="ghost" size="xs" onClick={onCollapse}>
          Thu gọn
        </Button>
      </div>
    </div>
  );
}
