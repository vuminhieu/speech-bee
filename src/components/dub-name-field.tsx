import { useId } from "react";
import { Input } from "@/components/ui/input";
import type { VideoAdds } from "@/lib/dubbing-api";
import { baseName, fileName } from "@/lib/format";
import { finishedName } from "@/lib/new-film";

interface Props {
  video: string;
  /** Empty for the name of the file. */
  value: string;
  adds: VideoAdds;
  disabled: boolean;
  onChange: (name: string) => void;
}

/** The title of the page for one video, which is also what its finished file is called. */
export function DubNameField({ video, value, adds, disabled, onChange }: Props) {
  const about = useId();
  const result = finishedName(value.trim() || null, video, adds);
  return (
    <div className="min-w-0 flex-1">
      <Input
        aria-label="Tên video"
        aria-describedby={about}
        aria-invalid={result === null}
        className="h-11 border-transparent bg-transparent px-2 font-heading text-2xl font-semibold tracking-tight hover:border-input focus-visible:border-ring md:text-2xl dark:bg-transparent"
        value={value}
        placeholder={baseName(video)}
        maxLength={200}
        disabled={disabled}
        spellCheck={false}
        onChange={(e) => onChange(e.target.value)}
      />
      <p id={about} className="text-muted-foreground mt-0.5 truncate px-2.5 text-sm" title={fileName(video)}>
        {result === null ? (
          <span className="text-warning">Tên này không dùng làm tên tệp được. Hãy đặt tên có chữ hoặc số.</span>
        ) : (
          <>
            Tệp mới: <span className="text-foreground font-medium">{result}</span>. Tệp gốc giữ nguyên tên.
          </>
        )}
      </p>
    </div>
  );
}
