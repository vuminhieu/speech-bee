import { EarIcon, TranslateIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { DubLanguageTools } from "@/components/dub-language-tools";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import { lacksToolsFor, type LanguageTools, toolsFor } from "@/hooks/use-dubbing-tools";
import { type Dubbing, type DubbingLanguage, LANGUAGE_NAMES, LANGUAGES, languageName } from "@/lib/dubbing-api";

interface Props {
  project: Dubbing;
  languageTools: LanguageTools;
  /** Gets the language to listen for. The same one again uses names that were added since. */
  onListen: (language: DubbingLanguage) => void;
}

/** For a dubbing that was started with the wrong language, or before the Chinese names were known. */
export function DubLanguageSwitch({ project, languageTools, onListen }: Props) {
  const { language, lines, videoFound } = project;
  /** Kept while the question goes away, so that it does not change on the way. */
  const [asking, setAsking] = useState<{ language: DubbingLanguage; open: boolean }>({ language, open: false });
  /** The language that was wanted, when it has to be downloaded first. */
  const [missing, setMissing] = useState<DubbingLanguage | null>(null);
  /** It is still being found out what is installed. */
  const isUnknown = (id: DubbingLanguage) => {
    const own = toolsFor(languageTools, id);
    return own !== null && !own.status && !own.error;
  };
  const start = (wanted: DubbingLanguage) => {
    const lacks = lacksToolsFor(languageTools, wanted);
    setMissing(lacks ? wanted : null);
    if (lacks) return;
    if (lines.length > 0) setAsking({ language: wanted, open: true });
    else onListen(wanted);
  };
  return (
    <div className="grid gap-2">
      <div className="flex flex-wrap items-center gap-2">
        <p className="mr-auto text-sm">
          <span className="font-medium">Tiếng gốc:</span> {LANGUAGE_NAMES[language]}
        </p>
        {language === "chinese" && lines.length > 0 && (
          <Button variant="outline" disabled={!videoFound} onClick={() => start("chinese")}>
            <EarIcon /> Nghe lại theo bảng tên
          </Button>
        )}
        {LANGUAGES.filter(({ id }) => id !== language).map(({ id }) => (
          <Button key={id} variant="outline" disabled={!videoFound || isUnknown(id)} onClick={() => start(id)}>
            <TranslateIcon /> Đổi sang {languageName(id)}
          </Button>
        ))}
      </div>
      {/* A download that runs stays in view, whatever is chosen meanwhile. */}
      {LANGUAGES.filter(({ id }) => id === missing || toolsFor(languageTools, id)?.progress).map(({ id }) => (
        <DubLanguageTools key={id} language={id} tools={languageTools} />
      ))}
      <AlertDialog open={asking.open} onOpenChange={(open) => !open && setAsking({ ...asking, open })}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{asking.language === language ? "Nghe lại từ đầu?" : `Đổi tiếng gốc sang ${languageName(asking.language)}?`}</AlertDialogTitle>
            <AlertDialogDescription>
              Ứng dụng chép lời và dịch lại từ đầu. Lời đã chép và mọi câu bạn đã sửa trong bản này sẽ mất. Video đã xuất vẫn còn.
              {asking.language === "chinese" && " Để máy nghe đúng tên riêng, hãy ghi chữ Hán vào cột phải của bảng tên trước."}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Giữ nguyên</AlertDialogCancel>
            <AlertDialogAction variant="destructive" onClick={() => onListen(asking.language)}>
              {asking.language === language ? "Nghe lại" : "Đổi và làm lại"}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}
