import { FileTextIcon } from "@phosphor-icons/react";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect } from "react";
import { SegmentedChoice } from "@/components/segmented-choice";
import { Button } from "@/components/ui/button";
import { type DubbingLanguage, languageName, type SubtitleSource, subtitlesBeside } from "@/lib/dubbing-api";
import { fileName } from "@/lib/format";

const KINDS = [
  { id: "none", name: "Không có" },
  { id: "source", name: "Tiếng gốc" },
  { id: "vietnamese", name: "Tiếng Việt" },
] as const;

interface Props {
  /** Null for several videos: then each one's file is looked for beside it. */
  video: string | null;
  language: DubbingLanguage;
  value: SubtitleSource | null;
  onChange: (value: SubtitleSource | null) => void;
}

/** Chooses the file. It looks for one beside the video first. */
export function SubtitleFileButton({ video, language, value, onChange }: { video: string; language: DubbingLanguage; value: SubtitleSource; onChange: (value: SubtitleSource) => void }) {
  const { vietnamese } = value;
  // Most have the same name as the video.
  useEffect(() => {
    // Chosen before this was shown again.
    if (value.path !== null) return;
    let left = false;
    void subtitlesBeside(video, language, vietnamese).then((path) => !left && path && onChange({ path, vietnamese }), () => {});
    return () => {
      left = true;
    };
    // Only when the kind changes: afterwards the user may have chosen another file.
  }, [video, language, vietnamese]);

  const browse = async () => {
    const path = await open({ filters: [{ name: "Phụ đề", extensions: ["srt", "vtt"] }] });
    if (path) onChange({ ...value, path });
  };

  return (
    <Button variant="outline" size="sm" className="mt-2 max-w-full" onClick={() => void browse()}>
      <FileTextIcon /> <span className="truncate">{value.path ? fileName(value.path) : "Chọn tệp .srt hoặc .vtt"}</span>
    </Button>
  );
}

/** Subtitles the user already has, instead of listening or even instead of translating. */
export function DubSubtitleFile({ video, language, value, onChange }: Props) {
  return (
    <div>
      <SegmentedChoice
        label="Tệp phụ đề có sẵn"
        options={[...KINDS]}
        value={!value ? "none" : value.vietnamese ? "vietnamese" : "source"}
        onChange={(kind) => onChange(kind === "none" ? null : { path: null, vietnamese: kind === "vietnamese" })}
      />
      {!value ? (
        <p className="text-muted-foreground mt-1.5 text-sm">Có tệp .srt thì máy không phải nghe, và lời đúng hơn.</p>
      ) : (
        <>
          {video !== null && <SubtitleFileButton video={video} language={language} value={value} onChange={onChange} />}
          <p className="text-muted-foreground mt-1.5 text-sm">
            {value.vietnamese ? "Máy không nghe và không dịch, chỉ đọc và ghi video." : `Máy không phải nghe, chỉ dịch từ ${languageName(language)}.`}
            {video === null && " Mỗi video dùng tệp cùng tên nằm cạnh nó; video nào không có thì máy nghe như thường."}
          </p>
        </>
      )}
    </div>
  );
}
