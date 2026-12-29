import { type Icon, MicrophoneIcon, SubtitlesIcon, TranslateIcon } from "@phosphor-icons/react";
import { useId } from "react";
import { DubAddressNote } from "@/components/dub-address-note";
import { DubNameSets } from "@/components/dub-name-sets";
import { DubNames } from "@/components/dub-names";
import { SegmentedChoice } from "@/components/segmented-choice";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import { VoicePreviewButton } from "@/components/voice-preview-button";
import { useVoicePreview } from "@/hooks/use-voice-preview";
import type { Voice } from "@/lib/api";
import { KINDS, ORIGINAL_VOICES } from "@/lib/dub-summary";
import type { DubbingLanguage, DubbingSettings } from "@/lib/dubbing-api";
import { describeVoice, groupedVoices } from "@/lib/voice-list";

const SELECT =
  "border-input focus-visible:border-ring focus-visible:ring-ring/50 bg-popover h-9 w-full min-w-0 rounded-lg border px-2 outline-none focus-visible:ring-3";

/** The parts of the options, with the same names and signs wherever they are shown. */
export const OPTION_GROUPS = {
  subtitles: { name: "Video và phụ đề", icon: SubtitlesIcon },
  voice: { name: "Giọng đọc", icon: MicrophoneIcon },
  translation: { name: "Bản dịch", icon: TranslateIcon },
} satisfies Record<string, { name: string; icon: Icon }>;

interface PartProps {
  settings: DubbingSettings;
  /** Gets only what changed. */
  onChange: (part: Partial<DubbingSettings>) => void;
}

/** Who reads, and what is left of the original voice. */
export function DubVoiceOptions({ settings, voices, onChange }: PartProps & { voices: Voice[] }) {
  const id = useId();
  const { preview, toggle } = useVoicePreview();
  const voice = voices.find((voice) => voice.id === settings.voice);
  return (
    <>
      <div>
        <Label htmlFor={`${id}-voice`} className="mb-1.5">
          Người đọc
        </Label>
        <div className="flex items-center gap-2">
          <select id={`${id}-voice`} className={SELECT} value={settings.voice} onChange={(e) => onChange({ voice: e.target.value })}>
            {!voice && (
              // Otherwise the first voice would look chosen.
              <option value={settings.voice} disabled>
                Chọn giọng
              </option>
            )}
            {groupedVoices(voices, settings.voice).map((group) => (
              <optgroup key={group.label} label={group.label}>
                {group.voices.map((voice) => (
                  <option key={voice.id} value={voice.id}>
                    {voice.name} ({describeVoice(voice).replace(/^Giọng /, "")})
                  </option>
                ))}
              </optgroup>
            ))}
          </select>
          {voice && <VoicePreviewButton voice={voice} preview={preview} onToggle={(id, playing) => void toggle(id, playing)} />}
        </div>
      </div>
      <div>
        <SegmentedChoice
          label="Lời gốc ở dưới giọng Việt"
          options={ORIGINAL_VOICES}
          value={settings.originalVoice}
          onChange={(originalVoice) => onChange({ originalVoice })}
        />
        <p className="text-muted-foreground mt-1.5 text-sm">Lời gốc luôn nhỏ hơn giọng Việt. Nhạc và tiếng động không đổi.</p>
      </div>
    </>
  );
}

const EXAMPLES: Record<DubbingLanguage, string> = {
  english: "Peter gọi Reggie là em, xưng anh.",
  chinese: "Hiểu Vũ gọi Trần Mặc là anh, xưng em.",
  japanese: "Ran gọi Conan là em, xưng chị.",
};

/** What the translator is told. `language` is what is spoken in the video, null while that is not chosen yet. */
export function DubTranslationOptions({ language, settings, onChange }: PartProps & { language: DubbingLanguage | null }) {
  const id = useId();
  return (
    <>
      <SegmentedChoice label="Loại video" options={KINDS} value={settings.kind} onChange={(kind) => onChange({ kind })} />
      <div>
        <DubNames language={language ?? "english"} names={settings.names} onChange={(names) => onChange({ names })} />
        {/* The names in a set are written for one language. */}
        {language && <DubNameSets language={language} names={settings.names} notes={settings.notes} onUse={onChange} />}
      </div>
      <div>
        <Label htmlFor={`${id}-notes`} className="mb-1.5">
          Ghi chú cho máy dịch
        </Label>
        <Textarea
          id={`${id}-notes`}
          className="max-h-40 min-h-16"
          value={settings.notes}
          placeholder={`Ví dụ: ${EXAMPLES[language ?? "english"]}`}
          onChange={(e) => onChange({ notes: e.target.value })}
        />
        <p className="text-muted-foreground mt-1.5 text-sm">Ghi ai là ai để xưng hô đúng, và cách dịch thuật ngữ.</p>
        {/* Measured: for English, where everybody is "you", such a sentence helps nobody and spoils other lines. For Japanese it did next to nothing. */}
        {language === "chinese" && <DubAddressNote notes={settings.notes} names={settings.names} onChange={(notes) => onChange({ notes })} />}
      </div>
    </>
  );
}
