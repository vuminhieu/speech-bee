import { ArrowCounterClockwiseIcon, PencilSimpleIcon, PlayIcon, PlusIcon, SpinnerIcon, StopIcon, TrashIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useState } from "react";
import { TaskError } from "@/components/task-error";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { WordDialog } from "@/components/word-dialog";
import { useClipPreview } from "@/hooks/use-clip-preview";
import type { WordsState } from "@/hooks/use-words";
import type { Voice } from "@/lib/api";
import { previewWord } from "@/lib/settings-api";
import { findWords, type Word } from "@/lib/word-list";

const COLUMNS = "grid grid-cols-[3rem_minmax(0,1fr)_minmax(0,1fr)_7rem] items-center gap-3 px-3";

export function WordsPanel({ words: { list, error, load, save, use, remove }, voice }: { words: WordsState; voice: Voice | undefined }) {
  const [search, setSearch] = useState("");
  const [open, setOpen] = useState<Word | { written: string } | null>(null);
  const { preview, toggle } = useClipPreview();
  const all = list?.words ?? [];
  const found = findWords(all, search);

  return (
    <div className="flex h-full max-w-4xl flex-col">
      <p className="text-muted-foreground mb-4 max-w-[70ch]">
        Dạy máy đọc tên riêng và từ viết tắt theo ý bạn. Dùng cho cả Đọc văn bản và Lồng tiếng video, từ lần đọc sau.
      </p>
      {list?.notice && <p className="text-destructive mb-4 text-sm">{list.notice}</p>}
      {error && (
        <div className="mb-4">
          <TaskError message={error} onRetry={() => void load()} />
        </div>
      )}
      <div className="mb-3 flex items-center gap-3">
        <Input type="search" aria-label="Tìm từ" placeholder="Tìm từ" className="h-9 max-w-xs" value={search} onChange={(e) => setSearch(e.target.value)} />
        <Button className="ml-auto" onClick={() => setOpen({ written: "" })}>
          <PlusIcon /> Thêm từ
        </Button>
      </div>
      {found.length > 0 && (
        <div aria-hidden className={cn(COLUMNS, "text-muted-foreground overflow-hidden border-b pb-1.5 text-[0.8125rem] [scrollbar-gutter:stable]")}>
          <span>Dùng</span>
          <span>Viết trong bài</span>
          <span>Đọc là</span>
        </div>
      )}
      <ul hidden={found.length === 0} className="min-h-0 flex-1 overflow-y-auto pb-4 [scrollbar-gutter:stable]" aria-label="Cách đọc từng từ">
        {found.map((word) => {
          const phase = preview?.key === word.id ? preview.phase : null;
          return (
            <li key={word.id} className={cn(COLUMNS, "border-b py-1.5 last:border-0")}>
              <Checkbox aria-label={`Dùng cách đọc của ${word.written}`} checked={word.enabled} onCheckedChange={(on) => use(word, on === true)} />
              <span className={cn("min-w-0 [overflow-wrap:anywhere]", !word.enabled && "text-muted-foreground")}>
                <span className="font-medium">{word.written}</span>
                {word.builtIn && <span className="text-muted-foreground ml-2 text-[0.8125rem] whitespace-nowrap">{word.changed ? "Có sẵn, đã đổi" : "Có sẵn"}</span>}
              </span>
              <span className={cn("min-w-0 [overflow-wrap:anywhere]", !word.enabled && "text-muted-foreground")}>
                {word.spoken}
                {word.english && <span className="text-muted-foreground ml-2 text-[0.8125rem] whitespace-nowrap">kiểu Anh</span>}
              </span>
              <span className="flex">
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={`${phase ? "Dừng nghe" : "Nghe"} ${word.written}`}
                  title={phase ? "Dừng" : "Nghe thử"}
                  disabled={!voice}
                  onClick={() => voice && void toggle(word.id, () => previewWord(voice.id, word.spoken, word.english))}
                >
                  {phase === "loading" ? <SpinnerIcon className="animate-spin" /> : phase === "playing" ? <StopIcon weight="fill" /> : <PlayIcon weight="fill" />}
                </Button>
                <Button variant="ghost" size="icon" aria-label={`Sửa ${word.written}`} title="Sửa" onClick={() => setOpen(word)}>
                  <PencilSimpleIcon />
                </Button>
                {!word.builtIn && (
                  <Button variant="ghost" size="icon" aria-label={`Xóa ${word.written}`} title="Xóa" onClick={() => void remove(word)}>
                    <TrashIcon />
                  </Button>
                )}
                {word.changed && (
                  <Button variant="ghost" size="icon" aria-label={`Trả ${word.written} về mặc định`} title="Trả về mặc định" onClick={() => void remove(word)}>
                    <ArrowCounterClockwiseIcon />
                  </Button>
                )}
              </span>
            </li>
          );
        })}
      </ul>
      {list && found.length === 0 && (
        <div className="mt-2 flex flex-col items-start gap-3">
          <p>Chưa có “{search.trim()}” trong bảng.</p>
          <Button variant="outline" onClick={() => setOpen({ written: search.trim() })}>
            <PlusIcon /> Thêm “{search.trim()}”
          </Button>
        </div>
      )}
      {open && (
        // Another line starts anew.
        <WordDialog key={"id" in open ? open.id : "new"} word={open} words={all} voice={voice} onSave={save} onOpen={setOpen} onClose={() => setOpen(null)} />
      )}
    </div>
  );
}
