import { ArrowUUpLeftIcon, DownloadSimpleIcon, PauseIcon, PlayIcon, TrashIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { type KeyboardEvent, useEffect, useMemo, useRef } from "react";
import { Button } from "@/components/ui/button";
import type { Speech } from "@/lib/api";
import { clock, excerpt } from "@/lib/format";

/** One generated reading, with the settings that produced it. */
export interface Take extends Speech {
  voiceId: string;
  voiceName: string;
  speed: number;
  text: string;
  createdAt: Date;
}

/** "Minh Đức, 1,2×" */
export const takeSettings = (take: Take) => `${take.voiceName}, ${take.speed.toLocaleString("vi-VN")}×`;

interface Props {
  /** Newest first. */
  takes: Take[];
  openPath: string | null;
  playing: boolean;
  currentText: string;
  onToggle: (take: Take) => void;
  onSave: (take: Take) => void;
  onRemove: (take: Take) => void;
  onReuseText: (text: string) => void;
}

/** Readings grouped by their text, so voices tried on the same sentence sit together. */
export function TakeList({ takes, currentText, onReuseText, ...row }: Props) {
  // A Map keeps insertion order, so the group with the newest take comes first.
  const groups = useMemo(() => {
    const byText = new Map<string, Take[]>();
    for (const take of takes) {
      const key = take.text.trim();
      byText.set(key, [...(byText.get(key) ?? []), take]);
    }
    return [...byText];
  }, [takes]);

  return (
    <div className="@container min-h-0 flex-1 overflow-y-auto pr-2" onKeyDown={moveBetweenTakes}>
      {groups.map(([text, group]) => (
        <section key={text} aria-label={excerpt(text)} className="mb-3 last:mb-0">
          <div className="flex items-center gap-2">
            <h3 className="text-muted-foreground mr-auto line-clamp-2 min-w-0 text-sm short:line-clamp-1" title={excerpt(text)}>
              “{excerpt(text)}”
            </h3>
            <Button variant="ghost" size="sm" disabled={currentText.trim() === text} onClick={() => onReuseText(text)}>
              <ArrowUUpLeftIcon /> Dùng lại câu
            </Button>
          </div>
          <ul>
            {group.map((take) => (
              <TakeRow key={take.clip.path} take={take} {...row} />
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}

type RowProps = { take: Take } & Pick<Props, "openPath" | "playing" | "onToggle" | "onSave" | "onRemove">;

function TakeRow({ take, openPath, playing, onToggle, onSave, onRemove }: RowProps) {
  const item = useRef<HTMLLIElement>(null);
  const open = take.clip.path === openPath;
  const sounding = open && playing;
  const time = take.createdAt.toLocaleTimeString("vi-VN", { hour: "2-digit", minute: "2-digit", second: "2-digit" });
  const name = `${takeSettings(take)}, tạo lúc ${time}`;

  useEffect(() => {
    // Braces matter: newer browsers return a promise here, which React would take for a cleanup.
    if (open) item.current?.scrollIntoView({ block: "nearest" });
  }, [open]);

  return (
    <li ref={item} className={cn("flex items-center rounded-lg", open ? "bg-accent text-accent-foreground" : "hover:bg-muted")}>
      <button
        type="button"
        data-take
        aria-label={`${sounding ? "Tạm dừng" : "Phát"} ${name}`}
        aria-current={open || undefined}
        onClick={() => onToggle(take)}
        className="focus-visible:ring-ring/50 flex h-9 min-w-0 flex-1 items-center gap-2.5 rounded-lg pl-3 text-left text-sm tabular-nums outline-none focus-visible:ring-3 focus-visible:ring-inset"
      >
        {sounding ? <PauseIcon weight="fill" className="size-4 shrink-0" /> : <PlayIcon weight="fill" className="size-4 shrink-0" />}
        <span className="min-w-0 flex-1 truncate font-medium" title={take.voiceName}>
          {take.voiceName}
        </span>
        <span className="w-10 shrink-0 text-right">{take.speed.toLocaleString("vi-VN")}×</span>
        <span className="w-15 shrink-0 text-right opacity-80 @max-md:hidden">{time}</span>
        <span className="w-9 shrink-0 text-right">{clock(take.clip.seconds)}</span>
      </button>
      <Button variant="ghost" className="ml-1" aria-label={`Lưu ${name}`} title="Lưu tệp WAV" onClick={() => onSave(take)}>
        <DownloadSimpleIcon /> Lưu
      </Button>
      <Button variant="ghost" size="icon" aria-label={`Xóa ${name}`} title="Xóa khỏi danh sách" onClick={() => onRemove(take)}>
        <TrashIcon />
      </Button>
    </li>
  );
}

/** Up and down arrows move the focus from one take to the next, across groups. */
function moveBetweenTakes(e: KeyboardEvent<HTMLDivElement>) {
  if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
  const rows = [...e.currentTarget.querySelectorAll<HTMLElement>("[data-take]")];
  const current = rows.indexOf(document.activeElement as HTMLElement);
  if (current === -1) return;
  e.preventDefault();
  rows[current + (e.key === "ArrowDown" ? 1 : -1)]?.focus();
}
