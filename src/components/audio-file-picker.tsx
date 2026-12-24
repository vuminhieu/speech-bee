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
  /** Audio files unless told otherwise. Lower case, without the dot. */
  extensions?: string[];
  /** What the open dialog calls these files. */
  fileKind?: string;
  icon?: Icon;
  className?: string;
}

export function AudioFilePicker({ active, disabled = false, label, hint, onPick, extensions = EXTENSIONS, fileKind = "Âm thanh", icon: FileIcon = FileAudioIcon, className }: Props) {
  const [rejected, setRejected] = useState<string | null>(null);
  const pick = (path: string) => {
    setRejected(null);
    onPick(path);
  };
  const hovering = useFileDrop({ extensions, enabled: active && !disabled, onFile: pick, onReject: setRejected });

  const browse = async () => {
    const path = await open({ filters: [{ name: fileKind, extensions }] });
    if (path) pick(path);
  };

  return (
    <button
      type="button"
      disabled={disabled}
      onClick={() => void browse()}
      className={cn(
        "border-input hover:bg-accent/50 focus-visible:ring-ring/50 flex w-full items-center gap-4 rounded-xl border-2 border-dashed px-5 py-5 text-left transition-colors outline-none focus-visible:ring-3 disabled:opacity-50",
        hovering && "border-ring bg-accent",
        className,
      )}
    >
      <FileIcon weight="duotone" className="text-ring size-9 shrink-0" />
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
