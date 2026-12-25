import { SegmentedChoice } from "@/components/segmented-choice";
import { UpdatesPanel } from "@/components/updates-panel";
import { WordsPanel } from "@/components/words-panel";
import type { SettingsState } from "@/hooks/use-settings";
import type { Updates } from "@/hooks/use-updates";
import type { WordsState } from "@/hooks/use-words";
import type { Voice } from "@/lib/api";
import type { ThemeChoice } from "@/lib/settings";

export type SettingsTab = "appearance" | "words" | "updates";

const THEMES: { id: ThemeChoice; name: string }[] = [
  { id: "light", name: "Sáng" },
  { id: "dark", name: "Tối" },
  { id: "system", name: "Theo máy" },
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
          <div>
            <SegmentedChoice label="Nền" options={THEMES} value={settings.theme} onChange={settings.chooseTheme} className="w-fit" />
            <p className="text-muted-foreground mt-2 text-sm">“Theo máy” dùng nền sáng hay tối giống Windows, và đổi theo khi Windows đổi.</p>
          </div>
        )}
        {tab === "words" && <WordsPanel words={words} voice={voice} />}
        {tab === "updates" && <UpdatesPanel updates={updates} autoCheck={settings.autoUpdateCheck} onAutoCheck={settings.chooseAutoUpdateCheck} />}
      </div>
    </div>
  );
}
