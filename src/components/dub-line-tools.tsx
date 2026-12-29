import { ArrowsMergeIcon, ScissorsIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { DubEmotionSelect } from "@/components/dub-emotion-select";
import { DubVoiceSelect } from "@/components/dub-voice-select";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import type { Voice } from "@/lib/api";
import type { DubLine, LineChange, LineEdit } from "@/lib/dubbing-api";
import { cuts, exactTime, parseTime } from "@/lib/dub-line-edit";

interface Props {
  index: number;
  line: DubLine;
  next: DubLine | undefined;
  readAloud: boolean;
  voices: Voice[];
  /** Id of the voice of the video. */
  usualVoice: string;
  onEdit: (edit: Extract<LineEdit, { index: number }>) => Promise<boolean>;
  onChange: (change: LineChange) => Promise<boolean>;
  onClose: () => void;
}

/** What is rarely needed for a line: other times, cutting it in two, joining it with the next, a voice or an emotion of its own. */
export function DubLineTools({ index, line, next, readAloud, voices, usualVoice, onEdit, onChange, onClose }: Props) {
  const [start, setStart] = useState(exactTime(line.start));
  const [end, setEnd] = useState(exactTime(line.end));
  const [from, to] = [parseTime(start), parseTime(end)];
  const words = cuts(line.vi);
  const moved = start !== exactTime(line.start) || end !== exactTime(line.end);
  // When it failed the user was told, and can try something else.
  const finish = (work: Promise<boolean>) => void work.then((done) => done && onClose());
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent title={`Câu ${index + 1}`} className="max-w-xl">
        <DialogDescription className="sr-only">Đổi mốc giờ, tách, gộp, đổi giọng hoặc cảm xúc của câu này</DialogDescription>
        <div className="grid gap-6">
          <form
            onSubmit={(event) => {
              event.preventDefault();
              if (from !== null && to !== null) finish(onEdit({ kind: "times", index, start: from, end: to }));
            }}
          >
            <div className="flex items-end gap-3">
              <div>
                <Label htmlFor="line-start" className="mb-1.5">
                  Bắt đầu
                </Label>
                <Input id="line-start" className="w-28 tabular-nums" value={start} aria-invalid={from === null} onChange={(e) => setStart(e.target.value)} />
              </div>
              <div>
                <Label htmlFor="line-end" className="mb-1.5">
                  Kết thúc
                </Label>
                <Input id="line-end" className="w-28 tabular-nums" value={end} aria-invalid={to === null} onChange={(e) => setEnd(e.target.value)} />
              </div>
              <Button type="submit" variant="outline" disabled={!moved || from === null || to === null}>
                Đổi mốc giờ
              </Button>
            </div>
            <p className="text-muted-foreground mt-1.5 text-sm">Viết theo phút:giây, ví dụ 1:02,5.</p>
          </form>

          {readAloud && (
            <div className="grid gap-3 sm:grid-cols-[1fr_10rem]">
              <div className="min-w-0">
                <Label htmlFor="line-voice" className="mb-1.5">
                  Giọng đọc câu này
                </Label>
                <DubVoiceSelect id="line-voice" voices={voices} usual={usualVoice} value={line.voice} onChange={(voice) => void onChange({ index, voice: voice ?? "" })} />
              </div>
              <div>
                <Label htmlFor="line-emotion" className="mb-1.5">
                  Cảm xúc
                </Label>
                <DubEmotionSelect id="line-emotion" value={line.emotion} onChange={(emotion) => void onChange({ index, emotion })} />
              </div>
              <p className="text-muted-foreground text-sm sm:col-span-2">Cảm xúc hợp giọng này có thể không hợp giọng khác, nên nghe thử trước khi dùng.</p>
            </div>
          )}

          <div>
            <p className="mb-1.5 text-sm font-medium">Tách làm hai câu</p>
            {words.length < 2 ? (
              <p className="text-muted-foreground text-sm">Câu này chỉ có một từ.</p>
            ) : (
              <>
                <p className="bg-background/50 rounded-xl border p-3 leading-8">
                  {words.map(({ word, at }, i) => (
                    <span key={at}>
                      {word}
                      {i < words.length - 1 && (
                        <button
                          type="button"
                          aria-label={`Tách sau chữ “${word}”`}
                          title="Tách ở đây"
                          onClick={() => finish(onEdit({ kind: "split", index, at }))}
                          className="text-muted-foreground/50 hover:bg-accent hover:text-ring focus-visible:bg-accent focus-visible:text-ring focus-visible:ring-ring/50 mx-0.5 inline-grid h-6 w-4 cursor-pointer place-items-center rounded align-middle outline-none focus-visible:ring-3"
                        >
                          <ScissorsIcon className="size-3" />
                        </button>
                      )}
                    </span>
                  ))}
                </p>
                <p className="text-muted-foreground mt-1.5 text-sm">Bấm cái kéo ở chỗ cần tách. Mốc giờ và lời gốc được chia theo, xem lại sau khi tách.</p>
              </>
            )}
          </div>

          <div>
            <p className="mb-1.5 text-sm font-medium">Gộp với câu sau</p>
            {next && <p className="text-muted-foreground mb-2 text-sm">“{next.vi || next.en}”</p>}
            <Button variant="outline" disabled={!next} onClick={() => finish(onEdit({ kind: "join", index }))}>
              <ArrowsMergeIcon /> Gộp hai câu
            </Button>
          </div>
        </div>
      </DialogContent>
    </Dialog>
  );
}
