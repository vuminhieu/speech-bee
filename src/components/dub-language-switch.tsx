import { EarIcon, TranslateIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { DubChineseTools } from "@/components/dub-chinese-tools";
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
import type { DubbingToolsState } from "@/hooks/use-dubbing-tools";
import { type Dubbing, type DubbingLanguage, LANGUAGE_NAMES, languageName } from "@/lib/dubbing-api";

interface Props {
  project: Dubbing;
  chineseTools: DubbingToolsState;
  /** Gets the language to listen for. The same one again uses names that were added since. */
  onListen: (language: DubbingLanguage) => void;
}

/** For a dubbing that was started with the wrong language, or before the Chinese names were known. */
export function DubLanguageSwitch({ project, chineseTools, onListen }: Props) {
  const { language, lines, videoFound } = project;
  const [asking, setAsking] = useState<DubbingLanguage | null>(null);
  const other = language === "english" ? "chinese" : "english";
  const lacksModels = !chineseTools.status || chineseTools.needed;
  const start = (wanted: DubbingLanguage) => (lines.length > 0 ? setAsking(wanted) : onListen(wanted));
  return (
    <div className="grid gap-2">
      <div className="flex flex-wrap items-center gap-2">
        <p className="mr-auto text-sm">
          <span className="font-medium">Tiếng gốc:</span> {LANGUAGE_NAMES[language]}
        </p>
        {language === "chinese" && lines.length > 0 && (
          <Button variant="outline" disabled={!videoFound || lacksModels} onClick={() => start("chinese")}>
            <EarIcon /> Nghe lại theo bảng tên
          </Button>
        )}
        <Button variant="outline" disabled={!videoFound || (other === "chinese" && lacksModels)} onClick={() => start(other)}>
          <TranslateIcon /> Đổi sang {languageName(other)}
        </Button>
      </div>
      {other === "chinese" && <DubChineseTools tools={chineseTools} />}
      <AlertDialog open={asking !== null} onOpenChange={(open) => !open && setAsking(null)}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{asking === language ? "Nghe lại từ đầu?" : `Đổi tiếng gốc sang ${languageName(other)}?`}</AlertDialogTitle>
            <AlertDialogDescription>
              Ứng dụng chép lời và dịch lại từ đầu. Lời đã chép và mọi câu bạn đã sửa trong bản này sẽ mất. Video đã xuất vẫn còn.
              {asking === "chinese" && " Để máy nghe đúng tên riêng, hãy ghi chữ Hán vào cột phải của bảng tên trước."}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Giữ nguyên</AlertDialogCancel>
            <AlertDialogAction variant="destructive" onClick={() => asking && onListen(asking)}>
              {asking === language ? "Nghe lại" : "Đổi và làm lại"}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}
