import { StarIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import { VoiceAvatar } from "@/components/voice-avatar";
import { VoicePreviewButton } from "@/components/voice-preview-button";
import { type Preview, useVoicePreview } from "@/hooks/use-voice-preview";
import type { Voices } from "@/hooks/use-voices";
import type { Voice } from "@/lib/api";
import { describeBriefly, describeVoice, offeredVoices } from "@/lib/voice-list";

type RegionFilter = "all" | "favorite" | "own" | "Bắc" | "Trung" | "Nam";
type GenderFilter = "all" | "female" | "male";

const FILTERS: { id: RegionFilter; label: string; dot?: string }[] = [
  { id: "all", label: "Tất cả" },
  { id: "favorite", label: "Yêu thích" },
  { id: "Bắc", label: "Bắc", dot: "bg-(image:--region-north)" },
  { id: "Trung", label: "Trung", dot: "bg-(image:--region-central)" },
  { id: "Nam", label: "Nam", dot: "bg-(image:--region-south)" },
  { id: "own", label: "Của tôi", dot: "bg-(image:--region-own)" },
];

const GENDERS: { id: GenderFilter; label: string }[] = [
  { id: "all", label: "Mọi giọng" },
  { id: "female", label: "Nữ" },
  { id: "male", label: "Nam" },
];

const GRID = "grid grid-cols-[repeat(auto-fill,minmax(min(15rem,100%),1fr))] gap-1.5";

export function VoicePicker({ voices, selected, select, mark, reload, loading, error }: Voices) {
  const [filter, setFilter] = useState<RegionFilter>("all");
  const [gender, setGender] = useState<GenderFilter>("all");
  const { preview, toggle } = useVoicePreview();
  const list = useRef<HTMLDivElement>(null);
  const isPlaying = (voice: Voice) => preview?.voiceId === voice.id && preview.phase === "playing";

  const shown = offeredVoices(voices, selected?.id).filter((v) => {
    const matchRegion = filter === "all" || (filter === "favorite" ? v.favorite : filter === "own" ? v.custom : !v.custom && v.region === filter);
    const matchGender = gender === "all" || v.custom || v.gender === gender;
    return matchRegion && matchGender;
  });

  const favor = async (voice: Voice) => {
    if (!(await mark(voice.id, { favorite: !voice.favorite }))) return;
    // Favorites come first, so the card moves or goes away, and the keyboard would lose its place.
    requestAnimationFrame(() => {
      if (document.activeElement !== document.body) return;
      const star = list.current?.querySelector<HTMLElement>(`[data-voice="${voice.id}"] [data-favor]`);
      (star ?? list.current)?.focus({ preventScroll: true });
    });
  };

  return (
    <section aria-label="Chọn giọng đọc" className="bg-background/35 flex min-h-0 flex-1 flex-col">
      <header className="px-5 pt-5 pb-3.5">
        <div className="bg-surface-elevated studio-surface flex items-center gap-3 rounded-2xl border p-3.5">
          {selected ? <VoiceAvatar voice={selected} playing={isPlaying(selected)} className="size-11 text-base" /> : <span className="bg-muted size-11 shrink-0 rounded-full" aria-hidden />}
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
                filter === id ? "bg-accent text-accent-foreground hover:bg-accent border-transparent font-medium" : "bg-card/80",
              )}
            >
              {id === "favorite" && <StarIcon weight="fill" className="size-3" />}
              {dot && <span className={cn("size-2.5 rounded-full", dot)} />}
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

      <div ref={list} tabIndex={-1} className="min-h-0 flex-1 overflow-x-hidden overflow-y-auto px-5 pt-1 pb-6 outline-none">
        {error && (
          <div className="selectable text-sm">
            <p className="text-destructive">{error}</p>
            <Button variant="outline" className="mt-3" onClick={() => void reload()}>
              Thử lại
            </Button>
          </div>
        )}
        {loading && voices.length === 0 && (
          <div aria-hidden className={cn(GRID, "animate-pulse")}>
            {[0, 1, 2, 3, 4, 5].map((card) => (
              <span key={card} className="bg-muted/80 h-13 rounded-full" />
            ))}
          </div>
        )}
        {!error && !loading && shown.length === 0 && (
          <p className="text-muted-foreground rounded-xl border border-dashed p-4 text-sm">
            {filter === "own"
              ? "Chưa có giọng riêng. Mở mục “Quản lý giọng” để tạo từ một đoạn ghi âm."
              : filter === "favorite" && !voices.some((voice) => voice.favorite)
                ? "Chưa có giọng yêu thích. Bấm ngôi sao ở giọng bạn hay dùng."
                : "Không có giọng nào khớp bộ lọc đang chọn."}
          </p>
        )}
        <fieldset>
          <legend className="sr-only">Giọng đọc</legend>
          <div className={GRID}>
            {shown.map((voice) => (
              <Card
                key={voice.id}
                voice={voice}
                checked={voice.id === selected?.id}
                playing={isPlaying(voice)}
                preview={preview}
                onSelect={() => select(voice.id)}
                onPreview={(id, playing) => void toggle(id, playing)}
                onFavor={() => void favor(voice)}
              />
            ))}
          </div>
        </fieldset>
      </div>
    </section>
  );
}

interface CardProps {
  voice: Voice;
  checked: boolean;
  playing: boolean;
  preview: Preview | null;
  onSelect: () => void;
  onPreview: (voiceId: string, isPlaying: boolean) => void;
  onFavor: () => void;
}

function Card({ voice, checked, playing, preview, onSelect, onPreview, onFavor }: CardProps) {
  // The arrow keys go from voice to voice, and Tab to the buttons of the chosen one instead of through all of them.
  const tabIndex = checked ? 0 : -1;
  return (
    <div
      data-voice={voice.id}
      className={cn(
        "has-[input:focus-visible]:ring-ring/50 relative flex h-13 items-center gap-2.5 rounded-full border pr-2 pl-1.5 transition-colors duration-150 has-[input:focus-visible]:ring-3",
        checked ? "bg-accent border-ring" : "bg-surface-elevated hover:border-input",
      )}
    >
      {/* Lies over the whole card, below its buttons. */}
      <input type="radio" name="voice" checked={checked} onChange={onSelect} aria-label={`${voice.name}. ${describeVoice(voice)}`} className="absolute inset-0 size-full cursor-pointer opacity-0" />
      <VoiceAvatar voice={voice} playing={playing} />
      <span className="min-w-0 flex-1" title={voice.name}>
        <span className="block truncate leading-snug font-medium">{voice.name}</span>
        <span className={cn("block truncate text-xs", checked ? "text-accent-foreground" : "text-muted-foreground")}>{describeBriefly(voice)}</span>
      </span>
      <span className="relative z-10 flex shrink-0 items-center gap-0.5">
        <Button
          variant="ghost"
          size="icon"
          className="rounded-full"
          data-favor
          tabIndex={tabIndex}
          aria-pressed={voice.favorite}
          aria-label={`Yêu thích ${voice.name}`}
          title={voice.favorite ? "Bỏ yêu thích" : "Yêu thích"}
          onClick={onFavor}
        >
          <StarIcon weight={voice.favorite ? "fill" : "regular"} className={cn(voice.favorite ? "text-ring" : "text-muted-foreground")} />
        </Button>
        <VoicePreviewButton compact strong={checked} tabIndex={tabIndex} voice={voice} preview={preview} onToggle={onPreview} />
      </span>
    </div>
  );
}
