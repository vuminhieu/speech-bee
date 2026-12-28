import { CrosshairSimpleIcon, SpinnerIcon } from "@phosphor-icons/react";
import { useEffect, useRef, useState } from "react";
import { DubScreenTools } from "@/components/dub-video-subtitles";
import { SegmentedChoice } from "@/components/segmented-choice";
import { Button } from "@/components/ui/button";
import type { DubbingToolsState } from "@/hooks/use-dubbing-tools";
import { type SubtitleLook, USUAL_COVER, withCover } from "@/lib/dub-look";
import { type DubbingLanguage, findOriginalSubtitles, languageName, stopFindingSubtitles } from "@/lib/dubbing-api";
import { errorMessage } from "@/lib/format";

const COVERS = [
  { id: "none", name: "Không che" },
  { id: "blur", name: "Làm mờ" },
  { id: "solid", name: "Nền đen" },
] as const;
const TIMES = [
  { id: "timed", name: "Khi có chữ" },
  { id: "always", name: "Suốt video" },
] as const;

interface Props {
  /** The one that is shown beside it. Null when there is none to look at. */
  video: string | null;
  /** Null until it is chosen. */
  language: DubbingLanguage | null;
  screenTools: DubbingToolsState;
  look: SubtitleLook;
  onChange: (look: SubtitleLook) => void;
}

/** Hides subtitles that are part of the picture already, all the time or only while they are there. */
export function DubCover({ video, language, screenTools, look, onChange }: Props) {
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<{ text: string; isError: boolean } | null>(null);
  /** Counts the searches, so that one that was stopped changes nothing. */
  const newest = useRef(0);
  const latest = useRef({ look, onChange });
  latest.current = { look, onChange };
  const cover = look.cover;
  // Chinese videos cannot be made without it, and it is asked for there.
  const lacksReader = language !== "chinese" && screenTools.needed;

  const stop = () => {
    newest.current++;
    setBusy(false);
    void stopFindingSubtitles();
  };
  const isCovered = cover !== null;
  useEffect(() => {
    setMessage(null);
    // What is found belongs to this video.
    return () => {
      if (newest.current > 0) stop();
    };
  }, [video, language, isCovered]);

  const find = async () => {
    if (!video || !language) return;
    const own = ++newest.current;
    setBusy(true);
    setMessage(null);
    try {
      const area = await findOriginalSubtitles(video, language);
      if (own !== newest.current) return;
      if (area) latest.current.onChange(withCover(latest.current.look, area));
      setMessage({ text: area ? "Đã đặt vùng che theo phụ đề tìm thấy." : `Không tìm thấy phụ đề ${languageName(language)} trong hình. Hãy tự khoanh vùng cần che.`, isError: false });
    } catch (e) {
      if (own === newest.current) setMessage({ text: errorMessage(e), isError: true });
    } finally {
      if (own === newest.current) setBusy(false);
    }
  };

  return (
    <div className="grid gap-3">
      <SegmentedChoice
        label="Che chữ có sẵn trong hình"
        options={[...COVERS]}
        value={!cover ? "none" : cover.solid ? "solid" : "blur"}
        onChange={(kind) => onChange(withCover(look, kind === "none" ? null : (cover ?? USUAL_COVER), { solid: kind === "solid" }))}
      />
      {cover && (
        <>
          <div>
            <div className="flex flex-wrap items-center gap-2">
              <Button variant="outline" size="sm" disabled={busy || !video || !language || screenTools.needed} onClick={() => void find()}>
                {busy ? <SpinnerIcon className="animate-spin" /> : <CrosshairSimpleIcon />} {busy ? "Đang tìm…" : "Tìm chỗ phụ đề"}
              </Button>
              {busy && (
                <Button variant="ghost" size="sm" onClick={stop}>
                  Dừng
                </Button>
              )}
            </div>
            <p role="status" className={message?.isError ? "text-destructive mt-1.5 text-sm" : "text-muted-foreground mt-1.5 text-sm"}>
              {message?.text ?? (!language ? "Chọn tiếng gốc của video thì máy mới tìm được." : "Máy tự đặt vùng che vào chỗ phụ đề gốc. Bạn vẫn kéo chuột trên hình để sửa được.")}
            </p>
          </div>
          <div>
            <SegmentedChoice label="Che lúc nào" options={[...TIMES]} value={cover.timed ? "timed" : "always"} onChange={(when) => onChange(withCover(look, cover, { timed: when === "timed" }))} />
            <p className="text-muted-foreground mt-1.5 text-sm">
              {cover.timed ? "Chỉ che khi phụ đề gốc hiện ra. Không tìm thấy phụ đề thì che suốt video." : "Vùng này được che suốt video."} Phụ đề Việt nằm vào đó.
            </p>
          </div>
          {lacksReader && (
            <div className="grid gap-2">
              <DubScreenTools tools={screenTools} />
              {cover.timed && <p className="text-muted-foreground text-sm">Chưa tải thì vùng này được che suốt video.</p>}
            </div>
          )}
        </>
      )}
    </div>
  );
}
