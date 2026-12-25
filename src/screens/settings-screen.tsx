import { CheckCircleIcon, DesktopIcon, MoonIcon, SunIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { SegmentedChoice } from "@/components/segmented-choice";
import { UpdatesPanel } from "@/components/updates-panel";
import { WordsPanel } from "@/components/words-panel";
import type { SettingsState } from "@/hooks/use-settings";
import type { Updates } from "@/hooks/use-updates";
import type { WordsState } from "@/hooks/use-words";
import type { Voice } from "@/lib/api";
import type { ThemeChoice } from "@/lib/settings";

export type SettingsTab = "appearance" | "words" | "updates";

const THEMES: { id: ThemeChoice; name: string; desc: string; icon: typeof SunIcon }[] = [
  { id: "light", name: "Sáng", desc: "Nền sương sáng, dễ đọc ban ngày", icon: SunIcon },
  { id: "dark", name: "Tối", desc: "Nền than dịu mắt khi làm việc lâu", icon: MoonIcon },
  { id: "system", name: "Theo máy", desc: "Tự đổi theo giao diện Windows", icon: DesktopIcon },
];

interface Props {
  tab: SettingsTab;
  onTab: (tab: SettingsTab) => void;
  settings: SettingsState;
  words: WordsState;
  updates: Updates;
  /** Reads the samples. */
  voice: Voice | undefined;
}

export function SettingsScreen({ tab, onTab, settings, words, updates, voice }: Props) {
  const tabs: { id: SettingsTab; name: string }[] = [
    { id: "appearance", name: "Giao diện" },
    { id: "words", name: "Cách đọc" },
    { id: "updates", name: updates.waiting ? "Cập nhật (có bản mới)" : "Cập nhật" },
  ];
  return (
    <div className="flex h-full flex-col p-7 pb-0">
      <h1 className="mb-4 text-2xl">Cài đặt</h1>
      <SegmentedChoice label="Phần cài đặt" labelHidden options={tabs} value={tab} onChange={onTab} className="mb-6 w-fit" />
      <div className="min-h-0 flex-1">
        {tab === "appearance" && (
          <fieldset className="max-w-2xl">
            <legend className="mb-3 text-sm font-medium">Chọn nền giao diện</legend>
            <div className="grid grid-cols-3 gap-4">
              {THEMES.map(({ id, name, desc, icon: ThemeIcon }) => {
                const selected = settings.theme === id;
                return (
                  <label
                    key={id}
                    className={cn(
                      "has-focus-visible:ring-ring/50 group cursor-pointer rounded-2xl border p-3 transition-[border-color,background-color,box-shadow,transform] duration-150 has-focus-visible:ring-3 active:scale-[0.98]",
                      selected
                        ? "border-ring bg-accent/45 shadow-(--shadow-surface)"
                        : "bg-background/50 hover:bg-background/90 border-border",
                    )}
                  >
                    <input
                      type="radio"
                      name="theme"
                      className="sr-only"
                      checked={selected}
                      onChange={() => settings.chooseTheme(id)}
                    />
                    <ThemePreview mode={id} />
                    <span className="mt-3 flex items-center gap-1.5 font-medium">
                      <ThemeIcon weight={selected ? "fill" : "regular"} className={cn("size-4", selected && "text-ring")} />
                      <span>{name}</span>
                      {selected && <CheckCircleIcon weight="fill" className="text-ring ml-auto size-4" />}
                    </span>
                    <span className="text-muted-foreground mt-0.5 block text-xs leading-relaxed">{desc}</span>
                  </label>
                );
              })}
            </div>
          </fieldset>
        )}
        {tab === "words" && <WordsPanel words={words} voice={voice} />}
        {tab === "updates" && <UpdatesPanel updates={updates} autoCheck={settings.autoUpdateCheck} onAutoCheck={settings.chooseAutoUpdateCheck} />}
      </div>
    </div>
  );
}

/** Mini desktop preview swatch for Light, Dark, and System themes. */
function ThemePreview({ mode }: { mode: ThemeChoice }) {
  if (mode === "system") {
    return (
      <div aria-hidden className="border-border/80 relative flex h-20 overflow-hidden rounded-xl border">
        <div className="flex w-1/2 bg-[#e9efec] p-2">
          <div className="w-4 space-y-1 pr-1">
            <span className="block h-1.5 w-2 rounded-full bg-[#f2b01e]" />
            <span className="block h-1 rounded-full bg-[#192220]/25" />
            <span className="block h-1 rounded-full bg-[#192220]/15" />
          </div>
          <div className="flex-1 rounded-l-md bg-[#fafcfb] p-1.5">
            <span className="block h-1.5 w-8 rounded-full bg-[#192220]/20" />
            <span className="mt-1.5 block h-2.5 w-6 rounded bg-[#f2b01e]" />
          </div>
        </div>
        <div className="flex w-1/2 bg-[#111615] p-2">
          <div className="flex-1 rounded-r-md bg-[#18201e] p-1.5">
            <span className="block h-1.5 w-8 rounded-full bg-[#e8eeec]/25" />
            <span className="mt-1.5 block h-2.5 w-6 rounded bg-[#f5ba34]" />
          </div>
        </div>
      </div>
    );
  }
  const dark = mode === "dark";
  return (
    <div
      aria-hidden
      className={cn(
        "border-border/80 flex h-20 gap-1.5 overflow-hidden rounded-xl border p-2",
        dark ? "bg-[#111615]" : "bg-[#e9efec]",
      )}
    >
      <div className="w-7 space-y-1.5 pt-0.5">
        <span className="hexagon block h-2.5 w-2 bg-[#f2b01e]" />
        <span className={cn("block h-1.5 rounded-full", dark ? "bg-[#2a3632]" : "bg-[#cfd9d4]")} />
        <span className={cn("block h-1.5 w-5 rounded-full", dark ? "bg-[#2a3632]/70" : "bg-[#cfd9d4]/70")} />
      </div>
      <div className={cn("flex flex-1 flex-col justify-between rounded-lg p-2", dark ? "bg-[#18201e]" : "bg-[#fafcfb]")}>
        <div className="space-y-1">
          <span className={cn("block h-1.5 w-14 rounded-full", dark ? "bg-[#e8eeec]/30" : "bg-[#192220]/20")} />
          <span className={cn("block h-1 w-20 rounded-full", dark ? "bg-[#e8eeec]/15" : "bg-[#192220]/10")} />
        </div>
        <span className="block h-3 w-10 self-end rounded-md bg-[#f2b01e]" />
      </div>
    </div>
  );
}
