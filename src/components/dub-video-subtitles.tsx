import { DubToolsInstall } from "@/components/dub-tools-install";
import { SegmentedChoice } from "@/components/segmented-choice";
import type { DubbingToolsState } from "@/hooks/use-dubbing-tools";
import { type DubbingLanguage, languageName } from "@/lib/dubbing-api";
import { fileSize } from "@/lib/format";

const ANSWERS = [
  { id: "no", name: "Không có" },
  { id: "yes", name: "Có, dùng luôn" },
] as const;

interface Props {
  many: boolean;
  language: DubbingLanguage;
  /** Null until it is answered. */
  value: boolean | null;
  onChange: (use: boolean) => void;
}

/** Asks whether the video shows its own words, which saves listening for them. */
export function DubVideoSubtitles({ many, language, value, onChange }: Props) {
  return (
    <div>
      <SegmentedChoice
        label={`${many ? "Các video này" : "Video này"} có sẵn phụ đề ${languageName(language)} không?`}
        options={[...ANSWERS]}
        value={value === null ? null : value ? "yes" : "no"}
        onChange={(answer) => onChange(answer === "yes")}
      />
      <p className="text-muted-foreground mt-1.5 text-sm">
        {value === null
          ? "Có thì máy lấy luôn phụ đề đó để dịch, không phải nghe nên không nghe nhầm."
          : value
            ? "Máy lấy phụ đề in trong hình hoặc đi kèm video rồi dịch. Lời nói không có phụ đề sẽ không được dịch. Không tìm thấy phụ đề thì máy tự nghe."
            : language === "chinese"
              ? "Máy nghe lời nói rồi dịch. Nếu thấy phụ đề in trong hình thì dùng để sửa chữ nghe nhầm."
              : "Máy nghe lời nói rồi dịch."}
      </p>
    </div>
  );
}

/** What reads subtitles in the picture. Shows nothing once it is installed. */
export function DubScreenTools({ tools }: { tools: DubbingToolsState }) {
  if (!tools.status) return tools.error && <p className="text-destructive text-sm">{tools.error}</p>;
  if (!tools.needed) return null;
  return (
    <div className="bg-accent/50 grid gap-3 rounded-lg p-4">
      <p>Cần tải thêm mô hình đọc phụ đề trong hình, {fileSize(tools.status.totalBytes)}. Chỉ tải một lần.</p>
      <DubToolsInstall label="Đang tải mô hình đọc phụ đề" tools={tools} />
    </div>
  );
}
