import { memo, useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { type FindIn, type Hit, type HitChoices, hitContext, isHitEnabled, previewReplacement, type UnreadableReason } from "@/lib/dub-find";

const PAGE_SIZE = 200;
const SHORT_MEDIA = "(max-height: 700px)";
const count = (n: number) => n.toLocaleString("vi-VN");

function useIsShortWindow(): boolean {
  const [short, setShort] = useState(() =>
    typeof window !== "undefined" && typeof window.matchMedia === "function" ? window.matchMedia(SHORT_MEDIA).matches : false,
  );
  useEffect(() => {
    if (typeof window === "undefined" || typeof window.matchMedia !== "function") return;
    const mq = window.matchMedia(SHORT_MEDIA);
    const update = () => setShort(mq.matches);
    update();
    mq.addEventListener("change", update);
    return () => mq.removeEventListener("change", update);
  }, []);
  return short;
}

interface RowProps {
  hit: Hit;
  findIn: FindIn;
  replacement: string;
  enabled: boolean;
  hiddenByFilter: boolean;
  unreadable: UnreadableReason | null;
  readAloud: boolean;
  busy: boolean;
  stale: boolean;
  isSame: boolean;
  contextRadius: number;
  onToggle: (hit: Hit) => void;
  onJump: (index: number) => void;
  onReplaceOne: (hit: Hit) => void;
}

const HitRow = memo(function HitRow({
  hit,
  findIn,
  replacement,
  enabled,
  hiddenByFilter,
  unreadable,
  readAloud,
  busy,
  stale,
  isSame,
  contextRadius,
  onToggle,
  onJump,
  onReplaceOne,
}: RowProps) {
  const number = hit.index + 1;
  const ctx = hitContext(hit.text, hit.start, hit.found.length, contextRadius);
  const rep = replacement.normalize("NFC");
  const shownRep = previewReplacement(rep);
  const partLabel = hit.part === "short" ? "Bản đang đọc" : hit.part === "full" ? "Bản đầy đủ" : null;
  const canReplaceThis = !busy && !stale && !isSame && hit.found !== rep;

  return (
    <li className="flex items-start gap-2 px-2.5 py-2 short:px-2 short:py-1 text-sm short:text-xs [contain-intrinsic-size:auto_2.5rem] [content-visibility:auto]">
      {findIn === "vi" && (
        <Checkbox
          className="mt-1 shrink-0"
          checked={enabled}
          disabled={busy}
          aria-label={`Chọn chỗ ở câu ${number}`}
          onCheckedChange={() => onToggle(hit)}
        />
      )}
      <button
        type="button"
        onClick={() => onJump(hit.index)}
        aria-label={`Đi tới câu số ${number}`}
        className="hover:bg-muted/60 focus-visible:ring-ring/50 min-w-0 flex-1 cursor-pointer rounded-md px-1.5 py-0.5 text-left transition-colors outline-none focus-visible:ring-3"
      >
        <div className="flex flex-wrap items-center gap-1.5 leading-snug">
          <span className="text-muted-foreground shrink-0 text-xs font-medium tabular-nums">#{number}</span>
          {partLabel && (
            <span className="bg-accent text-accent-foreground shrink-0 rounded-full px-1.5 py-0.2 text-[0.7rem] font-medium">
              {partLabel}
            </span>
          )}
          {hiddenByFilter && (
            <span className="bg-muted text-muted-foreground shrink-0 rounded-full px-1.5 py-0.2 text-[0.7rem]">
              Đang bị lọc ẩn
            </span>
          )}
        </div>
        <p className="mt-0.5 leading-snug [overflow-wrap:anywhere]">
          {ctx.cutBefore && <span className="text-muted-foreground">…</span>}
          {ctx.before}
          {findIn === "original" ? (
            <mark className="bg-accent text-accent-foreground rounded px-0.5 font-medium">{hit.found}</mark>
          ) : enabled && !isSame ? (
            <span className="bg-accent/60 rounded px-1">
              <s className="opacity-60">{hit.found}</s>
              <span className="text-muted-foreground mx-0.5" aria-hidden>→</span>
              {rep ? <span className="text-accent-foreground font-medium">{shownRep}</span> : <span className="text-warning text-xs font-medium">(xóa)</span>}
            </span>
          ) : (
            <span className="bg-muted rounded px-0.5 font-medium">{hit.found}</span>
          )}
          {ctx.after}
          {ctx.cutAfter && <span className="text-muted-foreground">…</span>}
        </p>
        {unreadable && (
          <p className="text-warning mt-0.5 text-xs">
            {unreadable === "empty"
              ? `Câu thành trống: ${readAloud ? "sẽ giữ tiếng gốc." : "sẽ không có phụ đề."}`
              : "Câu chỉ còn dấu câu, không đọc được: sẽ giữ tiếng gốc."}
          </p>
        )}
      </button>
      {findIn === "vi" && (
        <Button
          type="button"
          variant="outline"
          size="xs"
          className="mt-0.5 shrink-0"
          disabled={!canReplaceThis}
          aria-label={`Thay chỗ này ở câu số ${number}`}
          onClick={() => onReplaceOne(hit)}
        >
          Thay
        </Button>
      )}
    </li>
  );
});

interface Props {
  hits: readonly Hit[];
  findIn: FindIn;
  replacement: string;
  choices: HitChoices;
  visibleIndices: ReadonlySet<number>;
  unreadableLines: ReadonlyMap<number, UnreadableReason>;
  readAloud: boolean;
  busy: boolean;
  stale: boolean;
  isSame: boolean;
  onToggle: (hit: Hit) => void;
  onJump: (index: number) => void;
  onReplaceOne: (hit: Hit) => void;
}

/** Scrollable list of find-and-replace hits, paged in chunks of 200 to stay smooth at 1,000+ matches. */
export function DubFindResults({
  hits,
  findIn,
  replacement,
  choices,
  visibleIndices,
  unreadableLines,
  readAloud,
  busy,
  stale,
  isSame,
  onToggle,
  onJump,
  onReplaceOne,
}: Props) {
  const [limit, setLimit] = useState(PAGE_SIZE);
  const short = useIsShortWindow();
  const contextRadius = short ? 16 : 32;
  const shown = hits.length > limit ? hits.slice(0, limit) : hits;
  const remaining = hits.length - shown.length;

  return (
    <div className="bg-background/60 max-h-56 short:min-h-24 short:max-h-34 overflow-y-auto rounded-lg border">
      <ul className="divide-y">
        {shown.map((hit) => {
          const enabled = isHitEnabled(hit, choices);
          return (
            <HitRow
              key={hit.key}
              hit={hit}
              findIn={findIn}
              replacement={replacement}
              enabled={enabled}
              hiddenByFilter={!visibleIndices.has(hit.index)}
              unreadable={findIn === "vi" && enabled ? (unreadableLines.get(hit.index) ?? null) : null}
              readAloud={readAloud}
              busy={busy}
              stale={stale}
              isSame={isSame}
              contextRadius={contextRadius}
              onToggle={onToggle}
              onJump={onJump}
              onReplaceOne={onReplaceOne}
            />
          );
        })}
      </ul>
      {remaining > 0 && (
        <div className="border-t p-2 text-center">
          <Button type="button" variant="ghost" size="sm" onClick={() => setLimit((n) => n + PAGE_SIZE)}>
            Hiện thêm (còn {count(remaining)} chỗ)
          </Button>
        </div>
      )}
    </div>
  );
}
