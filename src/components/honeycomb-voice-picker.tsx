import { CheckIcon, StarIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { m } from "motion/react";
import { useLayoutEffect, useRef, useState } from "react";
import { AudioBars } from "@/components/audio-bars";
import { SPRING_POP } from "@/components/motion-primitives";
import { Button } from "@/components/ui/button";
import { VoicePreviewButton } from "@/components/voice-preview-button";
import { useVoicePreview } from "@/hooks/use-voice-preview";
import type { Voices } from "@/hooks/use-voices";
import type { Voice } from "@/lib/api";
import { cellsPerRow } from "@/lib/honeycomb";
import { describeVoice, offeredVoices, voiceTint } from "@/lib/voice-list";

type RegionFilter = "all" | "favorite" | "own" | "Bắc" | "Trung" | "Nam";
type GenderFilter = "all" | "female" | "male";

const FILTERS: { id: RegionFilter; label: string; dot?: string }[] = [
  { id: "all", label: "Tất cả" },
  { id: "favorite", label: "Yêu thích" },
  { id: "Bắc", label: "Bắc", dot: "bg-(--region-north)" },
  { id: "Trung", label: "Trung", dot: "bg-(--region-central)" },
  { id: "Nam", label: "Nam", dot: "bg-(--region-south)" },
  { id: "own", label: "Của tôi", dot: "bg-(--region-own)" },
];

const GENDERS: { id: GenderFilter; label: string }[] = [
  { id: "all", label: "Mọi giọng" },
  { id: "female", label: "Nữ" },
  { id: "male", label: "Nam" },
];

export function HoneycombVoicePicker({ voices, selected, select, reload, loading, error }: Voices) {
  const [filter, setFilter] = useState<RegionFilter>("all");
  const [gender, setGender] = useState<GenderFilter>("all");
  const { preview, toggle } = useVoicePreview();
  const pane = useRef<HTMLElement>(null);
  const [perRow, setPerRow] = useState(4);
  useLayoutEffect(() => {
    if (!pane.current) return;
    const observer = new ResizeObserver(([entry]) => {
      // A hidden screen has no width.
      if (entry.contentRect.width > 0) setPerRow(cellsPerRow(entry.contentRect.width / Number.parseFloat(getComputedStyle(document.documentElement).fontSize)));
    });
    observer.observe(pane.current);
    return () => observer.disconnect();
  }, []);
  const isPlayingSelected = selected !== undefined && preview?.voiceId === selected.id && preview.phase === "playing";

  const shown = offeredVoices(voices, selected?.id).filter((v) => {
    const matchRegion = filter === "all" || (filter === "favorite" ? v.favorite : filter === "own" ? v.custom : !v.custom && v.region === filter);
    const matchGender = gender === "all" || v.custom || v.gender === gender;
    return matchRegion && matchGender;
  });
  const rows = Array.from({ length: Math.ceil(shown.length / perRow) }, (_, i) =>
    shown.slice(i * perRow, (i + 1) * perRow),
  );

  return (
    <section ref={pane} aria-label="Chọn giọng đọc" className="bg-background/35 flex min-h-0 flex-1 flex-col">
      <header className="px-5 pt-5 pb-3.5">
        <div className="bg-surface-elevated studio-surface flex items-center gap-3 rounded-2xl border p-3.5">
          <span
            className={cn(
              "hexagon grid h-11 w-10 shrink-0 place-items-center transition-colors duration-200",
              selected ? (isPlayingSelected ? "bg-primary text-primary-foreground" : voiceTint(selected)) : "bg-muted",
            )}
            aria-hidden
          >
            <AudioBars active={isPlayingSelected} className={isPlayingSelected ? "text-primary-foreground" : "text-foreground/75"} />
          </span>
          <div className="mr-auto min-w-0">
            <h2 className="truncate text-lg leading-snug">{selected?.name ?? "Chọn giọng"}</h2>
            <p className="text-muted-foreground truncate text-xs">
              {selected ? describeVoice(selected) : loading ? "Đang mở bộ đọc…" : "Chưa có giọng nào"}
            </p>
          </div>
          {selected && <VoicePreviewButton voice={selected} preview={preview} onToggle={(id, playing) => void toggle(id, playing)} />}
        </div>

        <div className="mt-3.5 flex flex-wrap gap-1.5">
          {FILTERS.map(({ id, label, dot }) => (
            <button
              key={id}
              type="button"
              aria-pressed={filter === id}
              onClick={() => setFilter(id)}
              className={cn(
                "hover:bg-muted focus-visible:ring-ring/50 flex h-7 cursor-pointer items-center gap-1.5 rounded-full border px-2.5 text-[0.8125rem] transition-[background-color,color,border-color,transform] duration-150 outline-none focus-visible:ring-3 active:scale-[0.97]",
                filter === id ? "bg-foreground text-background hover:bg-foreground border-transparent font-medium shadow-2xs" : "bg-card/80",
              )}
            >
              {id === "favorite" && <StarIcon weight="fill" className="size-3" />}
              {dot && <span className={cn("hexagon size-2.5", dot)} />}
              {label}
            </button>
          ))}
        </div>

        {filter !== "own" && (
          <div className="mt-2 flex items-center gap-1">
            {GENDERS.map(({ id, label }) => (
              <button
                key={id}
                type="button"
                aria-pressed={gender === id}
                onClick={() => setGender(id)}
                className={cn(
                  "focus-visible:ring-ring/50 cursor-pointer rounded-md px-2 py-0.5 text-xs transition-colors duration-150 outline-none focus-visible:ring-3",
                  gender === id ? "bg-accent text-accent-foreground font-medium" : "text-muted-foreground hover:text-foreground hover:bg-muted/70",
                )}
              >
                {label}
              </button>
            ))}
          </div>
        )}
      </header>

      <div className="min-h-0 flex-1 overflow-x-hidden overflow-y-auto px-5 pt-2 pb-6">
        {error && (
          <div className="selectable text-sm">
            <p className="text-destructive">{error}</p>
            <Button variant="outline" className="mt-3" onClick={() => void reload()}>
              Thử lại
            </Button>
          </div>
        )}
        {loading && voices.length === 0 && <HoneycombSkeleton />}
        {!error && !loading && shown.length === 0 && (
          <p className="text-muted-foreground rounded-xl border border-dashed p-4 text-sm">
            {filter === "own"
              ? "Chưa có giọng riêng. Mở mục “Quản lý giọng” để tạo từ một đoạn ghi âm."
              : filter === "favorite" && !voices.some((voice) => voice.favorite)
                ? "Chưa có giọng yêu thích. Mở mục “Quản lý giọng” và bấm ngôi sao ở giọng bạn hay dùng."
              : "Không có giọng nào khớp bộ lọc đang chọn."}
          </p>
        )}
        <fieldset>
          <legend className="sr-only">Giọng đọc</legend>
          {rows.map((row, i) => (
            <div key={row[0].id} className={cn("flex gap-1", i > 0 && "-mt-4.5", i % 2 === 1 && "pl-9.5")}>
              {row.map((voice) => (
                <Cell key={voice.id} voice={voice} checked={voice.id === selected?.id} onSelect={() => select(voice.id)} />
              ))}
            </div>
          ))}
        </fieldset>
      </div>
    </section>
  );
}

/** Two stacked hexagons: the outer one shows through as a crisp border or focus ring. */
function Cell({ voice, checked, onSelect }: { voice: Voice; checked: boolean; onSelect: () => void }) {
  return (
    <m.label
      whileHover={{ scale: 1.07, y: -2 }}
      whileTap={{ scale: 0.95 }}
      transition={SPRING_POP}
      title={`${voice.name}. ${describeVoice(voice)}`}
      className={cn(
        "hexagon has-focus-visible:bg-foreground relative grid h-21 w-18 shrink-0 cursor-pointer place-items-center transition-colors duration-150",
        checked ? "bg-ring z-10" : "hover:z-10",
      )}
    >
      <input type="radio" name="voice" checked={checked} onChange={onSelect} className="sr-only" />
      <span
        className={cn(
          "hexagon relative grid h-19.5 w-16.5 place-items-center px-1.5 text-center text-[0.8125rem] leading-tight transition-colors duration-150",
          checked ? "bg-primary text-primary-foreground font-semibold" : voiceTint(voice),
        )}
      >
        {voice.favorite && <StarIcon weight="fill" aria-label="Yêu thích" className="absolute top-2 size-2.5 opacity-70" />}
        <span className="line-clamp-3 break-words">{voice.name}</span>
        {checked && (
          <span
            aria-hidden
            className="bg-primary-foreground text-primary absolute bottom-1.5 grid size-3.5 place-items-center rounded-full"
          >
            <CheckIcon weight="bold" className="size-2.5" />
          </span>
        )}
      </span>
    </m.label>
  );
}

function HoneycombSkeleton() {
  return (
    <div aria-hidden className="animate-pulse">
      {[0, 1, 2].map((row) => (
        <div key={row} className={cn("flex gap-1", row > 0 && "-mt-4.5", row % 2 === 1 && "pl-9.5")}>
          {[0, 1, 2, 3].map((col) => (
            <span key={col} className="hexagon bg-muted/80 h-19.5 w-16.5 shrink-0" />
          ))}
        </div>
      ))}
    </div>
  );
}
