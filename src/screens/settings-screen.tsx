import { DesktopIcon, MoonIcon, SunIcon } from "@phosphor-icons/react";
import { ChoiceCard } from "@/components/choice-card";
import { MotionChoice } from "@/components/motion-choice";
import { SegmentedChoice } from "@/components/segmented-choice";
import { TextSizeChoice } from "@/components/text-size-choice";
import { ThemePreview } from "@/components/theme-preview";
import { UpdatesPanel } from "@/components/updates-panel";
import { WordsPanel } from "@/components/words-panel";
import type { SettingsState } from "@/hooks/use-settings";
import type { Updates } from "@/hooks/use-updates";
import type { WordsState } from "@/hooks/use-words";
import type { Voice } from "@/lib/api";
import type { ThemeChoice } from "@/lib/settings";

export type SettingsTab = "appearance" | "words" | "updates";

const THEMES: { id: ThemeChoice; name: string; hint: string; icon: typeof SunIcon }[] = [
  { id: "light", name: "Sáng", hint: "Nền trắng, dễ đọc ban ngày", icon: SunIcon },
  { id: "dark", name: "Tối", hint: "Nền xanh đêm dịu mắt khi làm việc lâu", icon: MoonIcon },
  { id: "system", name: "Theo máy", hint: "Tự đổi theo giao diện Windows", icon: DesktopIcon },
];

const PANEL = "bg-background/40 min-w-0 rounded-2xl border p-5";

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
    <div className="flex h-full flex-col">
      <header className="px-7 pt-7 pb-5 short:pt-4 short:pb-3">
        <h1 className="mb-4 text-2xl short:mb-2">Cài đặt</h1>
        <SegmentedChoice label="Phần cài đặt" labelHidden options={tabs} value={tab} onChange={onTab} className="w-fit [&_label]:px-3" />
      </header>
      <div className="min-h-0 flex-1">
        {tab === "appearance" && (
          <div className="animate-scene-enter grid h-full content-start gap-5 overflow-y-auto px-7 pt-1 pb-7 @min-[62rem]/screen:grid-cols-2">
            <fieldset className={PANEL}>
              <legend className="sr-only">Nền giao diện</legend>
              <h2 aria-hidden className="mb-4 text-lg">
                Nền giao diện
              </h2>
              <div className="grid grid-cols-3 gap-4">
                {THEMES.map(({ id, name, hint, icon }) => (
                  <ChoiceCard
                    key={id}
                    group="theme"
                    name={name}
                    hint={hint}
                    icon={icon}
                    picture={<ThemePreview mode={id} />}
                    selected={settings.theme === id}
                    onSelect={() => settings.chooseTheme(id)}
                  />
                ))}
              </div>
            </fieldset>
            <fieldset className={PANEL}>
              <legend className="sr-only">Cỡ chữ</legend>
              <h2 aria-hidden className="mb-4 text-lg">
                Cỡ chữ
              </h2>
              <TextSizeChoice value={settings.textSize} onChange={settings.chooseTextSize} />
            </fieldset>
            <fieldset className={PANEL}>
              <legend className="sr-only">Chuyển động</legend>
              <h2 aria-hidden className="mb-4 text-lg">
                Chuyển động
              </h2>
              <MotionChoice value={settings.motion} calm={settings.calm} onChange={settings.chooseMotion} />
            </fieldset>
          </div>
        )}
        {/* Stays there, so that a word being changed is not lost by a look at the other parts. */}
        <div className="animate-scene-enter h-full" hidden={tab !== "words"}>
          <WordsPanel words={words} voice={voice} />
        </div>
        {tab === "updates" && (
          <div className="animate-scene-enter h-full">
            <UpdatesPanel updates={updates} autoCheck={settings.autoUpdateCheck} onAutoCheck={settings.chooseAutoUpdateCheck} />
          </div>
        )}
      </div>
    </div>
  );
}
