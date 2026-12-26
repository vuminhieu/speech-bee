import { StarIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { Input } from "@/components/ui/input";
import type { Region, Voice, VoiceStyle } from "@/lib/api";
import { findVoices, NO_FILTER, STYLES, type VoiceFilter, type VoiceScope } from "@/lib/voice-list";

const SCOPES: { id: VoiceScope; label: string }[] = [
  { id: "all", label: "Tất cả" },
  { id: "own", label: "Của tôi" },
  { id: "favorite", label: "Yêu thích" },
  { id: "hidden", label: "Đã ẩn" },
];

const REGIONS: Region[] = ["Bắc", "Trung", "Nam"];

const SELECT =
  "border-input focus-visible:border-ring focus-visible:ring-ring/50 bg-popover h-9 cursor-pointer rounded-lg border px-2 text-sm outline-none focus-visible:ring-3";

interface Props {
  voices: Voice[];
  filter: VoiceFilter;
  onChange: (filter: VoiceFilter) => void;
}

export function VoiceFilters({ voices, filter, onChange }: Props) {
  const change = (part: Partial<VoiceFilter>) => onChange({ ...filter, ...part });
  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-2.5">
      <fieldset className="flex gap-1.5">
        <legend className="sr-only">Nhóm giọng</legend>
        {SCOPES.map(({ id, label }) => (
          <button
            key={id}
            type="button"
            aria-pressed={filter.scope === id}
            onClick={() => change({ scope: id })}
            className={cn(
              "focus-visible:ring-ring/50 flex h-9 cursor-pointer items-center gap-1.5 rounded-full border px-3 text-sm transition-[background-color,color,border-color] duration-150 outline-none focus-visible:ring-3",
              filter.scope === id ? "bg-accent text-accent-foreground border-transparent font-medium" : "bg-card/80 hover:bg-muted",
            )}
          >
            {id === "favorite" && <StarIcon weight="fill" className="size-3.5" />}
            {label}
            <span className="text-xs tabular-nums opacity-70">{findVoices(voices, { ...NO_FILTER, scope: id }).length}</span>
          </button>
        ))}
      </fieldset>
      <div className="flex min-w-0 flex-1 basis-136 items-center gap-2">
        <Input
          type="search"
          aria-label="Tìm giọng"
          placeholder="Tìm giọng"
          className="h-9 min-w-32 flex-1"
          value={filter.search}
          onChange={(e) => change({ search: e.target.value })}
        />
        <select aria-label="Vùng miền" className={SELECT} value={filter.region ?? ""} onChange={(e) => change({ region: (e.target.value || null) as Region | null })}>
          <option value="">Mọi miền</option>
          {REGIONS.map((region) => (
            <option key={region} value={region}>
              Miền {region}
            </option>
          ))}
        </select>
        <select
          aria-label="Giọng nam hay nữ"
          className={SELECT}
          value={filter.gender ?? ""}
          onChange={(e) => change({ gender: (e.target.value || null) as VoiceFilter["gender"] })}
        >
          <option value="">Nam và nữ</option>
          <option value="female">Giọng nữ</option>
          <option value="male">Giọng nam</option>
        </select>
        <select aria-label="Phong cách" className={SELECT} value={filter.style ?? ""} onChange={(e) => change({ style: (e.target.value || null) as VoiceStyle | null })}>
          <option value="">Mọi phong cách</option>
          {Object.entries(STYLES).map(([style, label]) => (
            <option key={style} value={style}>
              {label[0].toUpperCase() + label.slice(1)}
            </option>
          ))}
        </select>
      </div>
    </div>
  );
}
