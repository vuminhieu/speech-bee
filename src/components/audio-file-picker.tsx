import { FileAudioIcon, type Icon } from "@phosphor-icons/react";
import { open } from "@tauri-apps/plugin-dialog";
import { cn } from "cn";
import { useState } from "react";
import { useFileDrop } from "@/hooks/use-file-drop";

const EXTENSIONS = ["wav", "mp3", "m4a", "mp4", "aac", "flac", "ogg"];

interface Props {
  /** Only the visible screen may react to files dropped on the window. */
  active: boolean;
  disabled?: boolean;
  label: string;
  hint: string;
  onPick: (path: string) => void;
  /** Gets all files at once, and folders that were dropped, instead of `onPick`. */
  onPickMany?: (paths: string[]) => void;
  /** Audio files unless told otherwise. Lower case, without the dot. */
  extensions?: string[];
  /** What the open dialog calls these files. */
  fileKind?: string;
  icon?: Icon;
  className?: string;
}

export function AudioFilePicker({
  active,
  disabled = false,
  label,
  hint,
  onPick,
  onPickMany,
  extensions = EXTENSIONS,
  fileKind = "Âm thanh",
  icon: FileIcon = FileAudioIcon,
  className,
}: Props) {
  const [rejected, setRejected] = useState<string | null>(null);
  const pick = (path: string) => {
    setRejected(null);
    onPick(path);
  };
  const hovering = useFileDrop({ extensions, enabled: active && !disabled, onFile: pick, onAll: onPickMany, onReject: setRejected });

  const browse = async () => {
    const filters = [{ name: fileKind, extensions }];
    if (onPickMany) {
      const paths = await open({ filters, multiple: true });
      if (paths) onPickMany(paths);
      return;
    }
    const path = await open({ filters });
    if (path) pick(path);
  };

  return (
    <button
      type="button"
      disabled={disabled}
      onClick={() => void browse()}
      className={cn(
        "group bg-background/60 border-border hover:border-ring/70 hover:bg-accent/35 focus-visible:ring-ring/50 flex w-full cursor-pointer items-center gap-4 rounded-2xl border-2 border-dashed px-5 py-5 text-left transition-[background-color,border-color,transform,box-shadow] duration-200 outline-none focus-visible:ring-3 active:scale-[0.99] disabled:pointer-events-none disabled:opacity-50",
        hovering && "border-ring bg-accent/80 scale-[1.01] shadow-(--shadow-elevated)",
        className,
      )}
    >
      <span
        className={cn(
          "hexagon bg-accent/80 text-ring grid h-12 w-11 shrink-0 place-items-center transition-transform duration-200 group-hover:scale-105",
          hovering && "bg-primary text-primary-foreground scale-110",
        )}
      >
        <FileIcon weight="duotone" className="size-6" />
      </span>
      <span className="min-w-0">
        <span className="block font-medium">{hovering ? "Thả tệp vào đây" : label}</span>
        {rejected !== null && (
          <span role="alert" className="text-destructive block text-sm break-words">
            Không dùng được “{rejected}”. Hãy chọn một trong các định dạng sau:
          </span>
        )}
        <span className="text-muted-foreground block text-sm">{hint}</span>
      </span>
    </button>
  );
}
