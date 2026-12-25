import { ArrowUUpLeftIcon, DownloadSimpleIcon, PauseIcon, PencilSimpleIcon, PlayIcon, TrashIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { type KeyboardEvent, useEffect, useMemo, useRef } from "react";
import { AudioBars } from "@/components/audio-bars";
import { Button } from "@/components/ui/button";
import { type Take, takeSettings } from "@/hooks/use-readings";
import { clock, excerpt, shortTime } from "@/lib/format";

interface Props {
  /** Newest first. */
  takes: Take[];
  openId: string | null;
  playing: boolean;
  currentText: string;
  onToggle: (take: Take) => void;
  onSave: (take: Take) => void;
  onRemove: (take: Take) => void;
  onRename: (take: Take) => void;
  onReuseText: (take: Take) => void;
  /** Missing when all are listed. */
  onShowMore?: () => void;
}

/** Readings grouped by their text, so voices tried on the same sentence sit together. */
export function TakeList({ takes, currentText, onReuseText, onShowMore, ...row }: Props) {
  // A Map keeps insertion order, so the group with the newest take comes first.
  const groups = useMemo(() => {
    const byText = new Map<string, Take[]>();
    for (const take of takes) {
      const group = byText.get(take.textHash);
      if (group) group.push(take);
      else byText.set(take.textHash, [take]);
    }
    return [...byText.values()].map((group) => ({ first: group[0]!, group }));
  }, [takes]);
  const currentExcerpt = excerpt(currentText.trim());

  return (
    <div className="@container min-h-0 flex-1 overflow-y-auto pr-2" onKeyDown={moveBetweenTakes}>
      {groups.map(({ first, group }) => (
        <section key={first.textHash} aria-label={first.excerpt} className="mb-3 last:mb-0">
          <div className="flex items-center gap-2">
            <h3 className="text-muted-foreground mr-auto line-clamp-2 min-w-0 text-sm short:line-clamp-1" title={first.excerpt}>
              “{first.excerpt}”
            </h3>
            {/* Of a long text only the beginning is known here, and that may be the same in another one. */}
            <Button
              variant="ghost"
              size="sm"
              disabled={!first.excerpt.endsWith("…") && currentExcerpt === first.excerpt}
              onClick={() => onReuseText(first)}
            >
              <ArrowUUpLeftIcon /> Dùng lại câu
            </Button>
          </div>
          <ul>
            {group.map((take) => (
              <TakeRow key={take.id} take={take} {...row} />
            ))}
          </ul>
        </section>
      ))}
      {onShowMore && (
        <Button variant="ghost" size="sm" onClick={onShowMore}>
          Hiện thêm
        </Button>
      )}
    </div>
  );
}

type RowProps = { take: Take } & Pick<Props, "openId" | "playing" | "onToggle" | "onSave" | "onRemove" | "onRename">;

function TakeRow({ take, openId, playing, onToggle, onSave, onRemove, onRename }: RowProps) {
  const item = useRef<HTMLLIElement>(null);
  const open = take.id === openId;
  const sounding = open && playing;
  const time = shortTime(take.createdAt);
  const name = `${take.name ? `${take.name}, ` : ""}${takeSettings(take)}, tạo lúc ${time}`;

  useEffect(() => {
    // Braces matter: newer browsers return a promise here, which React would take for a cleanup.
    if (open) item.current?.scrollIntoView({ block: "nearest" });
  }, [open]);

  return (
    <li
      ref={item}
      className={cn(
        "flex items-center rounded-xl transition-colors duration-150",
        open ? "bg-accent text-accent-foreground shadow-2xs" : "hover:bg-muted/80",
      )}
    >
      <button
        type="button"
        data-take
        disabled={!take.hasSound}
        aria-label={`${sounding ? "Tạm dừng" : "Phát"} ${name}`}
        aria-current={open || undefined}
        onClick={() => onToggle(take)}
        className="focus-visible:ring-ring/50 flex h-9.5 min-w-0 flex-1 cursor-pointer items-center gap-2.5 rounded-xl pl-3 text-left text-sm tabular-nums outline-none focus-visible:ring-3 focus-visible:ring-inset disabled:opacity-60"
      >
        {sounding ? <PauseIcon weight="fill" className="text-ring size-4 shrink-0" /> : <PlayIcon weight="fill" className="size-4 shrink-0" />}
        <span className="min-w-0 flex-1 truncate font-medium" title={take.name ?? take.voiceName}>
          {take.name ?? take.voiceName}
          {take.name && <span className="ml-2 font-normal opacity-80">{take.voiceName}</span>}
        </span>
        {sounding && <AudioBars active className="text-ring mr-1 shrink-0" />}
        <span className="w-10 shrink-0 text-right">{take.speed.toLocaleString("vi-VN")}×</span>
        {!take.hasSound && <span className="shrink-0">Mất tệp âm thanh</span>}
        {take.unsaved && <span className="shrink-0">Chưa lưu</span>}
        <span className="w-22 shrink-0 text-right opacity-80 @max-md:hidden">{time}</span>
        <span className="w-9 shrink-0 text-right">{clock(take.seconds)}</span>
      </button>
      <Button variant="ghost" className="ml-1" aria-label={`Lưu ${name}`} title="Lưu tệp WAV" disabled={!take.hasSound} onClick={() => onSave(take)}>
        <DownloadSimpleIcon /> <span className="@max-xs:hidden">Lưu</span>
      </Button>
      <Button variant="ghost" size="icon" aria-label={`Đổi tên ${name}`} title="Đổi tên" onClick={() => onRename(take)}>
        <PencilSimpleIcon />
      </Button>
      <Button variant="ghost" size="icon" aria-label={`Xóa ${name}`} title="Xóa bản đọc" onClick={() => onRemove(take)}>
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
