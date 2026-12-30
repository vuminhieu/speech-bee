import { cn } from "cn";
import { type ReactNode, useId } from "react";
import type { AskedWords } from "@/lib/dub-start";

export interface WordsSourceOption<Id extends string> {
  id: Id;
  name: string;
  /** Full explanation shown below the grid when selected. */
  about: string;
  /** Optional short line shown inside the card. */
  hint?: string;
}

/** Standard options for the new-video setup screen. */
export const SETUP_WORDS_OPTIONS: WordsSourceOption<AskedWords>[] = [
  {
    id: "listen",
    name: "Nghe từ video",
    hint: "Máy nghe rồi dịch",
    about: "Máy tự nghe tiếng gốc trong video rồi dịch sang tiếng Việt.",
  },
  {
    id: "video",
    name: "Phụ đề trong video",
    hint: "Tự tìm sẵn trong video",
    about: "Lấy phụ đề in trong hình hoặc đi kèm video; không tìm thấy thì máy tự nghe.",
  },
  {
    id: "sourceFile",
    name: "Tệp tiếng gốc",
    hint: "Dùng .srt / .vtt",
    about: "Lấy lời từ tệp phụ đề tiếng gốc. Máy không phải nghe, chỉ dịch.",
  },
  {
    id: "vietnameseFile",
    name: "Tệp tiếng Việt",
    hint: "Không cần dịch",
    about: "Lấy lời từ tệp phụ đề tiếng Việt. Máy không nghe và không dịch.",
  },
];

interface Props<Id extends string> {
  options: WordsSourceOption<Id>[];
  value: Id | null;
  /** E.g. "Như lần trước" or "Như tập gần nhất". */
  note?: string;
  disabled?: boolean;
  onChange: (id: Id) => void;
  /** File picker, batch file count, or model installer rendered below the description. */
  children?: ReactNode;
}

/**
 * Shared "Lấy lời từ đâu" radio grid used in both DubSetup and DubOptions.
 * Stays in a compact 2-column grid down to 15rem (hiding card hints below 19rem) so 1080x620 at 18px font keeps 2x2.
 */
export function DubWordsSource<Id extends string>({ options, value, note, disabled = false, onChange, children }: Props<Id>) {
  const group = useId();
  const selected = options.find(({ id }) => id === value) ?? null;

  return (
    <fieldset className="@container min-w-0" disabled={disabled}>
      <legend className="sr-only">Lấy lời từ đâu</legend>
      <div className="mb-1.5 flex flex-wrap items-center justify-between gap-2">
        <span aria-hidden className="text-sm font-medium">Lấy lời từ đâu</span>
        {note && (
          <span className="bg-accent text-accent-foreground rounded-full px-2 py-0.5 text-xs font-medium">
            {note}
          </span>
        )}
      </div>
      <div className="grid grid-cols-1 gap-1.5 @[15rem]:grid-cols-2">
        {options.map(({ id, name, hint }) => {
          const chosen = id === value;
          return (
            <label
              key={id}
              className={cn(
                "has-focus-visible:ring-ring/50 flex min-w-0 items-start gap-2 rounded-xl border px-2.5 py-2 text-left text-sm transition-colors duration-150 has-focus-visible:ring-3",
                disabled ? "cursor-not-allowed opacity-60" : "cursor-pointer",
                chosen
                  ? "border-ring bg-accent text-accent-foreground"
                  : "bg-surface-elevated/70 text-muted-foreground hover:border-ring/40 hover:text-foreground",
              )}
            >
              <input
                type="radio"
                name={group}
                className="sr-only"
                checked={chosen}
                disabled={disabled}
                onChange={() => onChange(id)}
              />
              <span
                aria-hidden
                className={cn(
                  "mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-full border",
                  chosen ? "border-current" : "border-muted-foreground/60",
                )}
              >
                {chosen && <span className="size-2 rounded-full bg-current" />}
              </span>
              <span className="min-w-0 flex-1">
                <span className={cn("block leading-snug", chosen ? "font-medium" : "text-foreground")}>{name}</span>
                {hint && <span className="text-muted-foreground hidden text-xs leading-snug @[19rem]:block">{hint}</span>}
              </span>
            </label>
          );
        })}
      </div>
      {selected && <p className="text-muted-foreground mt-1.5 text-sm">{selected.about}</p>}
      {children && <div className="mt-2.5 grid min-w-0 grid-cols-[minmax(0,1fr)] gap-2">{children}</div>}
    </fieldset>
  );
}
