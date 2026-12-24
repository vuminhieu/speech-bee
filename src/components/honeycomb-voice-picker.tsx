import { cn } from "cn";
import { useState } from "react";
import type { Voice } from "@/lib/api";
import type { Voices } from "@/hooks/use-voices";
import { Button } from "@/components/ui/button";
import { VoicePreviewButton } from "@/components/voice-preview-button";
import { useVoicePreview } from "@/hooks/use-voice-preview";

type Filter = "all" | "own" | "Bắc" | "Trung" | "Nam";

const FILTERS: { id: Filter; label: string; dot?: string }[] = [
  { id: "all", label: "Tất cả" },
  { id: "Bắc", label: "Bắc", dot: "bg-(--region-north)" },
  { id: "Trung", label: "Trung", dot: "bg-(--region-central)" },
  { id: "Nam", label: "Nam", dot: "bg-(--region-south)" },
  { id: "own", label: "Của tôi", dot: "bg-(--region-own)" },
];

const CELLS_PER_ROW = 4;

function tint(voice: Voice): string {
  if (voice.custom) return "bg-(--region-own)";
  if (voice.region === "Trung") return "bg-(--region-central)";
  if (voice.region === "Nam") return "bg-(--region-south)";
  return "bg-(--region-north)";
}

export function describeVoice(voice: Voice): string {
  if (voice.custom) return "Giọng của tôi";
  const gender = voice.gender === "female" ? "Giọng nữ" : "Giọng nam";
  return voice.region ? `${gender}, miền ${voice.region}` : gender;
}

export function HoneycombVoicePicker({ voices, selected, select, reload, loading, error }: Voices) {
  const [filter, setFilter] = useState<Filter>("all");
  const { preview, toggle } = useVoicePreview();
  const shown = voices.filter((v) => filter === "all" || (filter === "own" ? v.custom : !v.custom && v.region === filter));
  const rows = Array.from({ length: Math.ceil(shown.length / CELLS_PER_ROW) }, (_, i) =>
    shown.slice(i * CELLS_PER_ROW, (i + 1) * CELLS_PER_ROW),
  );

  return (
    <section aria-label="Chọn giọng đọc" className="flex min-h-0 flex-1 flex-col">
      <header className="px-5 pt-5 pb-4">
        <div className="flex items-center gap-3">
          <div className="mr-auto min-w-0">
            <h2 className="truncate text-xl">{selected?.name ?? "Chọn giọng"}</h2>
            <p className="text-muted-foreground text-sm">
              {selected ? describeVoice(selected) : loading ? "Đang mở bộ đọc…" : "Chưa có giọng nào"}
            </p>
          </div>
          {selected && <VoicePreviewButton voice={selected} preview={preview} onToggle={(id, playing) => void toggle(id, playing)} />}
        </div>
        <div className="mt-4 flex flex-wrap gap-1.5">
          {FILTERS.map(({ id, label, dot }) => (
            <button
              key={id}
              type="button"
              aria-pressed={filter === id}
              onClick={() => setFilter(id)}
              className={cn(
                "hover:bg-muted focus-visible:ring-ring/50 flex h-7 items-center gap-1.5 rounded-full border px-2 text-[0.8125rem] outline-none focus-visible:ring-3",
                filter === id && "bg-foreground text-background hover:bg-foreground border-transparent",
              )}
            >
              {dot && <span className={cn("hexagon size-2.5", dot)} />}
              {label}
            </button>
          ))}
        </div>
      </header>

      <div className="min-h-0 flex-1 overflow-x-hidden overflow-y-auto px-5 pt-1 pb-6">
        {error && (
          <div className="selectable text-sm">
            <p className="text-destructive">{error}</p>
            <Button variant="outline" className="mt-3" onClick={() => void reload()}>
              Thử lại
            </Button>
          </div>
        )}
        {!error && !loading && shown.length === 0 && (
          <p className="text-muted-foreground text-sm">Chưa có giọng riêng. Mở mục “Giọng của tôi” để tạo từ một đoạn ghi âm.</p>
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

/** Two stacked hexagons: the outer one shows through as a border or focus ring. */
function Cell({ voice, checked, onSelect }: { voice: Voice; checked: boolean; onSelect: () => void }) {
  return (
    <label
      title={`${voice.name}. ${describeVoice(voice)}`}
      className="hexagon has-focus-visible:bg-foreground grid h-21 w-18 shrink-0 cursor-pointer place-items-center"
    >
      <input type="radio" name="voice" checked={checked} onChange={onSelect} className="sr-only" />
      <span
        className={cn(
          "hexagon grid h-19.5 w-16.5 place-items-center px-1 text-center text-[0.8125rem] leading-tight transition-[background-color,scale] duration-150",
          checked ? "bg-primary text-primary-foreground font-semibold" : cn(tint(voice), "hover:scale-95"),
        )}
      >
        <span className="line-clamp-3 break-words">{voice.name}</span>
      </span>
    </label>
  );
}
