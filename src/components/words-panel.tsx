import { ArrowCounterClockwiseIcon, PlayIcon, PlusIcon, SpinnerIcon, StopIcon, TrashIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useCallback, useRef, useState } from "react";
import { toast } from "sonner";
import { SplitView } from "@/components/split-view";
import { TaskError } from "@/components/task-error";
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
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { WordForm } from "@/components/word-form";
import { useClipPreview } from "@/hooks/use-clip-preview";
import type { WordsState } from "@/hooks/use-words";
import type { Voice } from "@/lib/api";
import { previewWord, type WordInput } from "@/lib/settings-api";
import { findWords, takenBy, type Word } from "@/lib/word-list";

const COLUMNS = "grid grid-cols-[3rem_minmax(0,1fr)_minmax(0,1fr)_5rem] items-center gap-3 px-3";

/** The word in the form: one from the table, or a new one that may have its spelling already. */
type Opened = { id: string } | { written: string };

export function WordsPanel({ words: { list, error, load, save, use, remove }, voice }: { words: WordsState; voice: Voice | undefined }) {
  const [search, setSearch] = useState("");
  const [open, setOpen] = useState<Opened | null>(null);
  const latest = useRef(open);
  latest.current = open;
  /** Counts the times the form starts anew, also for the same word. */
  const [round, setRound] = useState(0);
  /** What the user wants to do, asked about because the form has unsaved changes. */
  const [leaving, setLeaving] = useState<{ go: () => void } | null>(null);
  const dirty = useRef(false);
  const setDirty = useCallback((now: boolean) => void (dirty.current = now), []);
  const panel = useRef<HTMLDivElement>(null);
  const { preview, toggle } = useClipPreview();
  const all = list?.words ?? [];
  const found = findWords(all, search);
  const known = open && "id" in open ? all.find((word) => word.id === open.id) : undefined;
  const opened = open && "written" in open ? open : known;

  const go = (to: Opened | null) => {
    setOpen(to);
    setRound((count) => count + 1);
    if (to) return;
    // The form goes away, and the keyboard goes back to where it came from.
    const from = open && "id" in open ? `[data-word="${CSS.escape(open.id)}"]` : "[data-add-word]";
    setTimeout(() => panel.current?.querySelector<HTMLElement>(from)?.focus());
  };
  const unlessDirty = (next: () => void) => (dirty.current ? setLeaving({ go: next }) : next());
  const ask = (to: Opened | null) => {
    // It is already there.
    if (to && "id" in to && to.id === known?.id) return;
    unlessDirty(() => go(to));
  };
  /** For good or back to how it came: either way the form of this word starts over. */
  const removeWord = (word: Word) => {
    if (word.id === known?.id) unlessDirty(() => void remove(word));
    else void remove(word);
  };

  const saveWord = async (word: WordInput) => {
    const list = await save(word);
    const saved = takenBy(list.words, word.written, null);
    toast.success(`Đã lưu cách đọc “${saved?.written ?? word.written}”`);
    // The user may have opened another one meanwhile.
    if (latest.current !== open) return;
    setOpen(saved ? { id: saved.id } : null);
    setRound((count) => count + 1);
  };

  return (
    <div ref={panel} className="h-full">
      <SplitView
        id="words"
        label="Sửa cách đọc"
        narrow="before"
        side={
          opened ? (
            <WordForm
              // Starts anew for another word, and with what was saved.
              key={known ? JSON.stringify([round, known.id, known.written, known.spoken, known.english]) : `new ${round}`}
              word={opened}
              words={all}
              voice={voice}
              onSave={saveWord}
              onOpen={({ id }) => go({ id })}
              onDirty={setDirty}
              onClose={() => ask(null)}
            />
          ) : (
            <p className="text-muted-foreground hidden px-6 pt-2 text-sm @min-[62rem]/screen:block">Chọn một từ trong bảng để sửa cách đọc, hoặc bấm “Thêm từ”.</p>
          )
        }
      >
        <div className="flex flex-col px-7 @min-[62rem]/screen:h-full">
          <p className="text-muted-foreground mb-4 max-w-[70ch]">
            Dạy máy đọc tên riêng và từ viết tắt theo ý bạn. Dùng cho cả Text to Speech lẫn VietSub và Thuyết Minh, từ lần đọc sau.
          </p>
          {list?.notice && <p className="text-destructive mb-4 text-sm">{list.notice}</p>}
          {error && (
            <div className="mb-4">
              <TaskError message={error} onRetry={() => void load()} />
            </div>
          )}
          <div className="mb-3 flex items-center gap-3">
            <Input type="search" aria-label="Tìm từ" placeholder="Tìm từ" className="h-9 max-w-xs" value={search} onChange={(e) => setSearch(e.target.value)} />
            <Button data-add-word className="ml-auto" onClick={() => ask({ written: "" })}>
              <PlusIcon /> Thêm từ
            </Button>
          </div>
          {found.length > 0 && (
            <div aria-hidden className={cn(COLUMNS, "text-muted-foreground overflow-hidden border-b pb-1.5 text-[0.8125rem] @min-[62rem]/screen:[scrollbar-gutter:stable]")}>
              <span>Dùng</span>
              <span>Viết trong bài</span>
              <span>Đọc là</span>
            </div>
          )}
          <ul hidden={found.length === 0} className="pb-4 @min-[62rem]/screen:min-h-0 @min-[62rem]/screen:flex-1 @min-[62rem]/screen:overflow-y-auto @min-[62rem]/screen:[scrollbar-gutter:stable]" aria-label="Cách đọc từng từ">
            {found.map((word) => {
              const phase = preview?.key === word.id ? preview.phase : null;
              return (
                <li key={word.id} className={cn(
                    COLUMNS,
                    "has-[[data-word]:focus-visible]:ring-ring/50 relative border-b py-1.5 transition-colors duration-150 last:border-0 has-[[data-word]:focus-visible]:ring-3 has-[[data-word]:focus-visible]:ring-inset",
                    word.id === known?.id ? "bg-accent/45" : "hover:bg-muted/60",
                  )}>
                  <Checkbox className="z-10" aria-label={`Dùng cách đọc của ${word.written}`} checked={word.enabled} onCheckedChange={(on) => use(word, on === true)} />
                  <span className={cn("min-w-0 [overflow-wrap:anywhere]", !word.enabled && "text-muted-foreground")}>
                    <button
                      type="button"
                      data-word={word.id}
                      aria-label={`Sửa ${word.written}`}
                      title="Sửa cách đọc"
                      className="cursor-pointer text-left font-medium outline-none [overflow-wrap:anywhere] after:absolute after:inset-0"
                      onClick={() => ask({ id: word.id })}
                    >
                      {word.written}
                    </button>
                    {word.builtIn && <span className="text-muted-foreground ml-2 text-[0.8125rem] whitespace-nowrap">{word.changed ? "Có sẵn, đã đổi" : "Có sẵn"}</span>}
                  </span>
                  <span className={cn("min-w-0 [overflow-wrap:anywhere]", !word.enabled && "text-muted-foreground")}>
                    {word.spoken}
                    {word.english && <span className="text-muted-foreground ml-2 text-[0.8125rem] whitespace-nowrap">kiểu Anh</span>}
                  </span>
                  <span className="relative z-10 flex">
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
                    {!word.builtIn && (
                      <Button variant="ghost" size="icon" aria-label={`Xóa ${word.written}`} title="Xóa" onClick={() => removeWord(word)}>
                        <TrashIcon />
                      </Button>
                    )}
                    {word.changed && (
                      <Button variant="ghost" size="icon" aria-label={`Trả ${word.written} về mặc định`} title="Trả về mặc định" onClick={() => removeWord(word)}>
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
              <Button variant="outline" onClick={() => ask({ written: search.trim() })}>
                <PlusIcon /> Thêm “{search.trim()}”
              </Button>
            </div>
          )}
        </div>
      </SplitView>

      <AlertDialog open={leaving !== null} onOpenChange={(isOpen) => !isOpen && setLeaving(null)}>
        <AlertDialogContent
          onCloseAutoFocus={(e) => {
            // No button opened it, so there is none to go back to. Without a form, `go` has found a place already.
            e.preventDefault();
            panel.current?.querySelector<HTMLElement>("[data-first-field]")?.focus();
          }}
        >
          <AlertDialogHeader>
            <AlertDialogTitle>Bỏ thay đổi chưa lưu?</AlertDialogTitle>
            <AlertDialogDescription>Cách đọc bạn vừa sửa chưa được lưu.</AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Sửa tiếp</AlertDialogCancel>
            <AlertDialogAction variant="destructive" onClick={() => leaving?.go()}>
              Bỏ thay đổi
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}
