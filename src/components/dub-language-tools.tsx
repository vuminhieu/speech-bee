import { DubToolsInstall } from "@/components/dub-tools-install";
import { type LanguageTools, toolsFor } from "@/hooks/use-dubbing-tools";
import { type DubbingLanguage, LANGUAGE_NAMES, languageName } from "@/lib/dubbing-api";
import { fileSize } from "@/lib/format";

/** What only videos in this language need. Shows nothing once it is installed. */
export function DubLanguageTools({ language, tools }: { language: DubbingLanguage | null; tools: LanguageTools }) {
  const own = toolsFor(tools, language);
  if (!own || !language) return null;
  // It could not be found out: then the message is all there is.
  if (!own.status) return own.error && <p className="text-destructive text-sm">{own.error}</p>;
  if (!own.needed) return null;
  return (
    <div className="bg-accent/50 grid gap-3 rounded-lg p-4">
      <p>{LANGUAGE_NAMES[language]} cần tải thêm mô hình nghe, {fileSize(own.status.totalBytes)}. Chỉ tải một lần.</p>
      <DubToolsInstall label={`Đang tải mô hình ${languageName(language)}`} tools={own} />
    </div>
  );
}
