import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { toast } from "sonner";
import { LookChoices, LookPreview } from "@/components/dub-look";
import { ResultCards, SubtitleForm } from "@/components/dub-result";
import { DubTranslationOptions, DubVoiceOptions, OPTION_GROUPS } from "@/components/dub-settings";
import { OptionSection } from "@/components/option-section";
import { Button } from "@/components/ui/button";
import type { DubbingToolsState } from "@/hooks/use-dubbing-tools";
import type { Voice } from "@/lib/api";
import { hasSubtitles, hasVoice, RESULTS } from "@/lib/dub-result";
import { describeSubtitles, describeTranslation, describeVoiceChoice } from "@/lib/dub-summary";
import { type DubbingSettings, LANGUAGE_NAMES } from "@/lib/dubbing-api";
import { countWithoutFilmNames, type Film, shareFilmNames } from "@/lib/film-api";
import { errorMessage } from "@/lib/format";

interface Props {
  film: Film;
  /** Those of the film, or the usual ones when they could not be read. */
  settings: DubbingSettings;
  voices: Voice[];
  screenTools: DubbingToolsState;
  /** A video to see the subtitles on. */
  sample: { video: string; seconds: number } | null;
  /** Changes whenever episodes may have been approved or added. */
  episodes: string;
  onChange: (settings: DubbingSettings) => void;
  /** Resolves when everything that was changed is saved. */
  settled: () => Promise<void>;
  onMove: (folder: string) => void;
}

type Section = keyof typeof OPTION_GROUPS;

/** What every new episode of a film starts with. */
export function DubFilmOptions({ film, settings, voices, screenTools, sample, episodes, onChange, settled, onMove }: Props) {
  const [section, setSection] = useState<Section | null>(null);
  /** How many episodes that wait for the approval do not have these names yet. */
  const [without, setWithout] = useState(0);
  const [sharing, setSharing] = useState(false);
  const change = (part: Partial<DubbingSettings>) => onChange({ ...settings, ...part });
  const part = (id: Section) => ({ icon: OPTION_GROUPS[id].icon, name: OPTION_GROUPS[id].name, open: section === id, onToggle: () => setSection(section === id ? null : id) });
  const told = JSON.stringify([settings.names, settings.notes]);

  useEffect(() => {
    let left = false;
    const timer = setTimeout(() => {
      void settled().then(() => countWithoutFilmNames(film.id)).then((count) => !left && setWithout(count), () => !left && setWithout(0));
    }, 700);
    return () => {
      left = true;
      clearTimeout(timer);
    };
    // `settled` is another function each time.
  }, [film.id, told, episodes]);

  const share = async () => {
    setSharing(true);
    try {
      await settled();
      await shareFilmNames(film.id);
      toast.success(`Đã dùng tên và ghi chú cho ${without} tập chưa duyệt`);
      setWithout(0);
    } catch (e) {
      toast.error(errorMessage(e));
    } finally {
      setSharing(false);
    }
  };
  const chooseFolder = async () => {
    const folder = await open({ directory: true });
    if (folder) onMove(folder);
  };

  return (
    <div className="min-h-0 flex-1 overflow-y-auto px-5 pt-1 pb-6">
      <h2 className="text-lg">Dùng chung cho cả phim</h2>
      <p className="text-muted-foreground mt-0.5 mb-4 text-sm">Tập thêm sau này tự dùng các lựa chọn này. Tập đã có giữ nguyên.</p>
      <p className="mb-4 text-sm">
        <span className="text-muted-foreground">Tiếng gốc:</span> <span className="font-medium">{LANGUAGE_NAMES[film.language]}</span>
      </p>
      <div className="rounded-xl border">
        <OptionSection {...part("subtitles")} summary={hasSubtitles(settings.adds) ? describeSubtitles(settings) : (RESULTS.find(({ id }) => id === settings.adds)?.name ?? "")}>
          <ResultCards value={settings.adds} onChange={(adds) => change({ adds })} />
          {hasSubtitles(settings.adds) && (
            <>
              <SubtitleForm burn={settings.burnSubtitles} onChange={(burnSubtitles) => change({ burnSubtitles })} />
              {settings.burnSubtitles && section === "subtitles" && sample && <LookPreview video={sample.video} seconds={sample.seconds} look={settings.look} onChange={(look) => change({ look })} height="26vh" />}
              {settings.burnSubtitles && <LookChoices video={sample?.video ?? null} language={film.language} screenTools={screenTools} look={settings.look} onChange={(look) => change({ look })} />}
            </>
          )}
        </OptionSection>
        {hasVoice(settings.adds) && (
          <OptionSection {...part("voice")} summary={describeVoiceChoice(settings, voices)}>
            <DubVoiceOptions settings={settings} voices={voices} onChange={change} />
          </OptionSection>
        )}
        <OptionSection {...part("translation")} summary={describeTranslation(settings)}>
          <DubTranslationOptions language={film.language} settings={settings} onChange={change} />
        </OptionSection>
      </div>
      {without > 0 && (
        <div className="bg-warning-soft mt-3 rounded-xl p-3.5 text-sm">
          <p className="font-medium">{without} tập chưa duyệt chưa có tên và ghi chú này</p>
          <p className="text-muted-foreground mt-0.5">Tập đã dịch sẽ được dịch lại. Câu bạn đã sửa được giữ. Tên bạn vừa bỏ ở đây vẫn còn trong tập cũ.</p>
          <Button size="sm" variant="outline" className="mt-2.5" disabled={sharing} onClick={() => void share()}>
            Dùng cho {without} tập đó
          </Button>
        </div>
      )}
      <div className="mt-5">
        <h3 className="mb-1 text-sm font-medium">Nơi lưu video mới</h3>
        <p className="text-muted-foreground selectable text-sm [overflow-wrap:anywhere]">{film.folder}</p>
        <Button variant="outline" size="sm" className="mt-2" onClick={() => void chooseFolder()}>
          Đổi thư mục
        </Button>
      </div>
    </div>
  );
}
