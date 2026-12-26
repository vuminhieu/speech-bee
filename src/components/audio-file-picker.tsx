import { FileAudioIcon, type Icon } from "@phosphor-icons/react";
import { open } from "@tauri-apps/plugin-dialog";
import { cn } from "cn";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { useFileDrop } from "@/hooks/use-file-drop";

const EXTENSIONS = ["wav", "mp3", "m4a", "mp4", "aac", "flac", "ogg"];

interface PickProps {
  /** Only the visible screen may react to files dropped on the window. */
  active: boolean;
  disabled?: boolean;
  onPick: (path: string) => void;
  /** Gets all files at once, and folders that were dropped, instead of `onPick`. */
  onPickMany?: (paths: string[]) => void;
  /** Audio files unless told otherwise. Lower case, without the dot. */
  extensions?: string[];
  /** What the open dialog calls these files. */
  fileKind?: string;
}

/** Opens the dialog for files, and takes those dropped on the window. */
function useFilePick({ active, disabled = false, onPick, onPickMany, extensions = EXTENSIONS, fileKind = "Âm thanh" }: PickProps) {
  /** Name of a file that cannot be used. */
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
  const browseFolders = async () => {
    const paths = await open({ directory: true, multiple: true });
    if (paths) onPickMany?.(paths);
  };
  return { rejected, hovering, browse, browseFolders };
}

/** The same in one small button, for a file that takes the place of another. */
export function FilePickButton({ label, icon: FileIcon = FileAudioIcon, ...pick }: PickProps & { label: string; icon?: Icon }) {
  const { hovering, browse } = useFilePick(pick);
  return (
    <Button variant={hovering ? "default" : "outline"} size="lg" disabled={pick.disabled} title="Bấm để chọn, hoặc kéo tệp vào cửa sổ" onClick={() => void browse()}>
      <FileIcon /> {hovering ? "Thả vào đây" : label}
    </Button>
  );
}

interface Props extends PickProps {
  label: string;
  hint: string;
  icon?: Icon;
  /** A low blue band, where the user already knows what it is for. What its button says. */
  band?: string;
  /** Also offers to choose whole folders. Needs `onPickMany`. */
  folders?: boolean;
  className?: string;
}

export function AudioFilePicker({ label, hint, icon: FileIcon = FileAudioIcon, band, folders = false, className, ...pick }: Props) {
  const { rejected, hovering, browse, browseFolders } = useFilePick(pick);
  const picker = (
    <button
      type="button"
      disabled={pick.disabled}
      onClick={() => void browse()}
      className={cn(
        "group bg-background/60 border-border hover:border-ring/70 hover:bg-accent/35 focus-visible:ring-ring/50 flex w-full cursor-pointer items-center gap-4 rounded-2xl border-2 border-dashed px-5 py-5 text-left transition-[background-color,border-color,transform,box-shadow] duration-200 outline-none focus-visible:ring-3 active:scale-[0.99] disabled:pointer-events-none disabled:opacity-50",
        // The ring lies outside the band, where white would not be seen.
        band && "on-shell focus-visible:ring-primary/50 border-solid border-transparent bg-(image:--hero) bg-origin-border",
        band && folders && "pr-44",
        hovering && "border-ring bg-accent/80 scale-[1.01] shadow-(--shadow-elevated)",
        className,
      )}
    >
      <span
        className={cn(
          "grid size-12 shrink-0 place-items-center rounded-full transition-transform duration-200 group-hover:scale-105",
          band ? "bg-white/16" : "bg-accent/80 text-ring",
          hovering && (band ? "scale-110" : "bg-primary text-primary-foreground scale-110"),
        )}
      >
        <FileIcon weight="duotone" className="size-6" />
      </span>
      <span className={cn("min-w-0", band && "flex-1")}>
        <span className={cn("block font-medium", band && "text-lg leading-snug")}>{hovering ? "Thả tệp vào đây" : label}</span>
        {rejected !== null && (
          <span role="alert" className={cn("block text-sm break-words", band ? "font-medium" : "text-destructive")}>
            Không dùng được “{rejected}”. Hãy chọn một trong các định dạng sau:
          </span>
        )}
        <span className="text-muted-foreground block text-sm">{hint}</span>
      </span>
      {band && <span className="shrink-0 rounded-full bg-white px-4 py-2 text-sm font-medium text-[#1c2bb8]">{band}</span>}
    </button>
  );
  if (!folders) return picker;
  // A button cannot be inside another one, so it lies over the band.
  return (
    <div className="relative">
      {picker}
      <button
        type="button"
        disabled={pick.disabled}
        onClick={() => void browseFolders()}
        className={cn(
          "focus-visible:ring-ring/50 cursor-pointer rounded-full px-4 py-2 text-sm font-medium outline-none focus-visible:ring-3 disabled:pointer-events-none disabled:opacity-50",
          band ? "absolute top-1/2 right-5 -translate-y-1/2 bg-white text-[#1c2bb8] hover:bg-white/90" : "bg-secondary text-secondary-foreground hover:bg-accent mx-auto mt-3 block",
        )}
      >
        Chọn thư mục
      </button>
    </div>
  );
}
