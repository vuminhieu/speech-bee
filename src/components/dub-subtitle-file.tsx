import { CheckIcon, FileTextIcon, WarningCircleIcon } from "@phosphor-icons/react";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import { shouldLookupBeside } from "@/lib/dub-start";
import { type DubbingLanguage, type SubtitleSource, subtitlesBeside } from "@/lib/dubbing-api";
import { errorMessage, fileName } from "@/lib/format";

interface Props {
  video: string;
  language: DubbingLanguage;
  value: SubtitleSource;
  disabled?: boolean;
  onChange: (value: SubtitleSource, auto: boolean) => void;
}

/** Picks a subtitle file for a single video, looking for a matching file beside the video first. */
export function SubtitleFileButton({ video, language, value, disabled = false, onChange }: Props) {
  const { vietnamese } = value;
  const needsSearch = shouldLookupBeside(value.path);
  const [checking, setChecking] = useState(needsSearch);
  const [autoFound, setAutoFound] = useState(false);
  const [pickError, setPickError] = useState<string | null>(null);
  const requestId = useRef(0);
  const mounted = useRef(true);
  const pathRef = useRef(value.path);
  pathRef.current = value.path;

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);

  // Look beside the video whenever no file is selected; re-runs if `value.path` resets to null on the same video.
  useEffect(() => {
    requestId.current += 1;
    const current = requestId.current;
    setPickError(null);
    if (!needsSearch) {
      setChecking(false);
      return;
    }
    setChecking(true);
    setAutoFound(false);
    void subtitlesBeside([video], language, vietnamese).then(
      ([found]) => {
        if (!mounted.current || requestId.current !== current || pathRef.current !== null) return;
        setChecking(false);
        if (found) {
          setAutoFound(true);
          onChange({ path: found, vietnamese }, true);
        }
      },
      () => {
        if (!mounted.current || requestId.current !== current) return;
        setChecking(false);
      },
    );
    return () => {
      requestId.current += 1;
    };
    // Re-runs when target video, language, subtitle kind, or presence of a selected file changes.
  }, [video, language, vietnamese, needsSearch]);

  const browse = async () => {
    setPickError(null);
    try {
      const picked = await open({ filters: [{ name: "Phụ đề", extensions: ["srt", "vtt"] }] });
      // Only cancel an in-flight beside lookup once the user actually picked a file; cancelling the dialog keeps it running.
      if (!mounted.current || !picked) return;
      requestId.current += 1;
      setChecking(false);
      setAutoFound(false);
      onChange({ ...value, path: picked }, false);
    } catch (error) {
      if (mounted.current) setPickError(errorMessage(error));
    }
  };

  if (value.path) {
    return (
      <div className="grid min-w-0 grid-cols-[minmax(0,1fr)] gap-1.5">
        <div className="bg-surface-elevated/80 flex min-w-0 flex-wrap items-center gap-2 rounded-lg border px-2.5 py-1.5 text-sm">
          <CheckIcon className="text-success size-4 shrink-0" weight="bold" aria-hidden />
          <span className="min-w-0 flex-1 truncate" title={value.path}>
            {autoFound ? `Đã chọn sẵn: ${fileName(value.path)}` : fileName(value.path)}
          </span>
          <Button variant="outline" size="sm" className="shrink-0" disabled={disabled} onClick={() => void browse()}>
            Đổi tệp…
          </Button>
        </div>
        {pickError && <p className="text-destructive text-xs" role="alert">{pickError}</p>}
      </div>
    );
  }

  return (
    <div className="grid min-w-0 grid-cols-[minmax(0,1fr)] gap-1.5">
      {checking ? (
        <p className="text-muted-foreground text-xs" role="status">Đang tìm tệp phụ đề cùng tên…</p>
      ) : (
        <p className="text-warning flex items-start gap-1.5 text-xs" role="status">
          <WarningCircleIcon className="mt-0.5 size-4 shrink-0" aria-hidden />
          <span>Chưa có tệp phụ đề. Chọn tệp hoặc nguồn khác.</span>
        </p>
      )}
      <div className="min-w-0">
        <Button variant="outline" size="sm" className="max-w-full" disabled={disabled} onClick={() => void browse()}>
          <FileTextIcon /> <span className="truncate">Chọn tệp .srt hoặc .vtt</span>
        </Button>
      </div>
      {pickError && <p className="text-destructive text-xs" role="alert">{pickError}</p>}
    </div>
  );
}
