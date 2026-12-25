import { getCurrentWebview } from "@tauri-apps/api/webview";
import { useEffect, useRef, useState } from "react";

interface Options {
  /** Lower case, without the dot. */
  extensions: string[];
  /** Only the visible screen may react to files dropped on the window. */
  enabled: boolean;
  /** Gets the first usable file, and how many files were dropped. */
  onFile: (path: string, count: number) => void;
  /** Gets everything that was dropped, also folders, instead of `onFile`. */
  onAll?: (paths: string[]) => void;
  /** Gets the name of a file of another type. */
  onReject: (fileName: string) => void;
}

/** Returns whether files are being dragged over the window. */
export function useFileDrop({ extensions, enabled, onFile, onAll, onReject }: Options): boolean {
  const [hovering, setHovering] = useState(false);
  const latest = useRef({ extensions, onFile, onAll, onReject });
  latest.current = { extensions, onFile, onAll, onReject };

  useEffect(() => {
    if (!enabled) return;
    const stop = getCurrentWebview().onDragDropEvent(({ payload }) => {
      setHovering(payload.type === "enter" || payload.type === "over");
      if (payload.type !== "drop") return;
      const { extensions, onFile, onAll, onReject } = latest.current;
      if (onAll) return onAll(payload.paths);
      const usable = payload.paths.find((path) => extensions.includes(path.split(".").pop()?.toLowerCase() ?? ""));
      if (usable) onFile(usable, payload.paths.length);
      else if (payload.paths.length > 0) onReject(payload.paths[0].split(/[\\/]/).pop() ?? "");
    });
    return () => {
      setHovering(false);
      void stop.then((unlisten) => unlisten());
    };
  }, [enabled]);

  return hovering;
}
