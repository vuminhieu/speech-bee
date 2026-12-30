import { FilePlusIcon, FileTextIcon, FilmSlateIcon, type Icon, TranslateIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { Tabs } from "radix-ui";
import { type ReactNode, useState } from "react";
import { DubLanguageTools } from "@/components/dub-language-tools";
import { LookEditor } from "@/components/dub-look";
import { DubResult } from "@/components/dub-result";
import { DubTranslationOptions, DubVoiceOptions, OPTION_GROUPS } from "@/components/dub-settings";
import { SubtitleFileButton } from "@/components/dub-subtitle-file";
import { DubScreenTools } from "@/components/dub-video-subtitles";
import { DubWordsSource, type WordsSourceOption } from "@/components/dub-words-source";
import { SegmentedChoice } from "@/components/segmented-choice";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";
import { type DubbingToolsState, lacksToolsFor, type LanguageTools } from "@/hooks/use-dubbing-tools";
import type { Voice } from "@/lib/api";
import { optionsFooterState } from "@/lib/dub-export";
import { asksForTranslation, canTranslateAgain, describeWork, isSame, isUpToDate, type Redo, redoWork } from "@/lib/dub-redo";
import { hasSubtitles, hasVoice, RESULTS, translateFactor } from "@/lib/dub-result";
import { describeTranslation, describeVoiceChoice } from "@/lib/dub-summary";
import { hasVideo } from "@/lib/dub-state";
import { type Dubbing, type DubbingLanguage, type DubbingSettings, IN_VIDEO, LANGUAGES, languageName, type SubtitleSource } from "@/lib/dubbing-api";
import { roughDuration } from "@/lib/speech-estimate";


/** Where the words come from. */
type Words = "keep" | "listen" | "video" | "source" | "vietnamese";
const WORDS: WordsSourceOption<Words>[] = [
  { id: "keep", name: "Giữ nguyên", hint: "Lời đang có", about: "Dùng lời đang có trong bản này." },
  { id: "listen", name: "Nghe lại", hint: "Máy nghe rồi dịch", about: "Máy nghe và dịch lại từ đầu, dùng tên riêng ghi ở mục Bản dịch." },
  { id: "video", name: "Phụ đề trong video", hint: "Tự tìm sẵn trong video", about: "Lấy phụ đề in trong hình hoặc đi kèm video; không tìm thấy thì máy tự nghe." },
  { id: "source", name: "Tệp tiếng gốc", hint: "Dùng .srt / .vtt", about: "Lấy lời từ tệp phụ đề tiếng gốc. Máy không phải nghe, chỉ dịch." },
  { id: "vietnamese", name: "Tệp tiếng Việt", hint: "Không cần dịch", about: "Lấy lời từ tệp phụ đề tiếng Việt. Máy không nghe và không dịch." },
];

const GROUPS = { ...OPTION_GROUPS, words: { name: "Nguồn lời", icon: FileTextIcon } } satisfies Record<string, { name: string; icon: Icon }>;
type Group = keyof typeof GROUPS;

interface Props {
  open: boolean;
  project: Dubbing;
  voices: Voice[];
  languageTools: LanguageTools;
  screenTools: DubbingToolsState;
  translatesSlowly: boolean;
  /** What the user chose for new videos. */
  stopForReview: boolean;
  /** Closed without making anything. */
  onClose: (settings: DubbingSettings) => void;
  onRedo: (settings: DubbingSettings, redo: Redo, stopForReview: boolean) => void;
}

/** Everything that was decided when the video was new, and a button that makes it again with other choices. Give it a new key each time it opens. */
export function DubOptions({ open, project, voices, languageTools, screenTools, translatesSlowly, stopForReview, onClose, onRedo }: Props) {
  const { kind, notes, names, voice, originalVoice, adds, burnSubtitles, look, waitsForReview: reviewing } = project;
  const [settings, setSettings] = useState<DubbingSettings>({ kind, notes, names, voice, originalVoice, adds, burnSubtitles, look });
  const [language, setLanguage] = useState<DubbingLanguage>(project.language);
  const [chosenWords, setWords] = useState<Words>("keep");
  const [path, setPath] = useState<string | null>(null);
  /** Null as long as it follows from what was changed. */
  const [chosenTranslate, setTranslate] = useState<boolean | null>(null);
  const [stop, setStop] = useState(stopForReview || reviewing);
  const [asking, setAsking] = useState(false);

  const change = (part: Partial<DubbingSettings>) => setSettings((previous) => ({ ...previous, ...part }));
  // Words in one language are of no use in another.
  const words = chosenWords === "keep" && language !== project.language ? "listen" : chosenWords;
  const isFile = words === "source" || words === "vietnamese";
  const subtitles: SubtitleSource | null = isFile ? { path, vietnamese: words === "vietnamese" } : words === "video" ? IN_VIDEO : null;
  const translatable = canTranslateAgain(project);
  const isTold = project.translationIsOld || asksForTranslation(project, settings);
  const translate = translatable && (chosenTranslate ?? isTold);
  const redo: Redo = words !== "keep" ? { from: "words", language, subtitles } : translate ? { from: "translation" } : { from: "video" };

  const hadVideo = hasVideo(project);
  const stops = stop && redo.from !== "video";
  const work = redoWork(project, settings, redo, stop, translateFactor(translatesSlowly));
  const readAloud = hasVoice(settings.adds);
  const isKnown = (id: string) => voices.some((voice) => voice.id === id);
  const noVoice = readAloud && (!isKnown(settings.voice) || (redo.from !== "words" && project.lines.some((line) => line.voice !== null && !line.skip && !isKnown(line.voice))));
  const lacksModels = redo.from === "words" && lacksToolsFor(languageTools, language);
  const lacksReader = words === "video" && !lacksModels && (!screenTools.status || screenTools.needed);
  const changed = !isSame(project, settings);
  const upToDate = isUpToDate(project, settings, redo);
  /** Nothing is made while an old translation still has to be approved. */
  const onlySaves = reviewing && redo.from === "video";

  const obstacle = !project.videoFound
    ? "Không tìm thấy video gốc. Hãy chỉ lại nơi đang để nó."
    : lacksModels
      ? `Tải mô hình ${languageName(language)} ở mục Nguồn lời trước đã.`
    : lacksReader
      ? "Tải mô hình đọc phụ đề ở mục Nguồn lời trước đã."
      : isFile && !path
        ? "Chọn tệp phụ đề ở mục Nguồn lời trước đã."
        : noVoice && !stops
          ? isKnown(settings.voice)
            ? "Có câu dùng giọng không còn nữa. Hãy chọn lại giọng cho câu đó ở bảng lời."
            : "Giọng đang chọn không còn nữa. Hãy chọn giọng khác ở mục Giọng đọc."
          : isUpToDate(project, settings, redo)
            ? isTold && translatable
              ? "Thay đổi ở mục Bản dịch chỉ có tác dụng khi dịch lại."
              : "Chưa có gì khác với video đã lưu."
            : null;
  const time = work.seconds > 0 ? `Mất ${roughDuration(work.seconds)}.` : "";

  const marks: Record<Group, boolean> = {
    subtitles: settings.adds !== adds || settings.burnSubtitles !== burnSubtitles || JSON.stringify(settings.look) !== JSON.stringify(look),
    voice: settings.voice !== voice || settings.originalVoice !== originalVoice,
    translation: isTold || redo.from === "translation",
    words: redo.from === "words",
  };
  const summaries: Record<Group, string> = {
    subtitles: `${RESULTS.find(({ id }) => id === settings.adds)?.name}${!hasSubtitles(settings.adds) ? "" : settings.burnSubtitles ? ", in vào hình" : ", lớp rời"}`,
    voice: describeVoiceChoice(settings, voices),
    translation: describeTranslation(settings),
    words: WORDS.find(({ id }) => id === words)?.name ?? "",
  };
  const start = () => onRedo(settings, redo, stop);
  const shownGroups = (Object.keys(GROUPS) as Group[]).filter((group) => group !== "voice" || readAloud);
  const footer = optionsFooterState({ changed, onlySaves, redoFrom: redo.from, stops, hadVideo, upToDate });
  const MainIcon = stops ? TranslateIcon : hadVideo || redo.from !== "video" ? FilePlusIcon : FilmSlateIcon;

  return (
    <Dialog open={open} onOpenChange={(isOpen) => !isOpen && onClose(settings)}>
      <DialogContent title="Tùy chọn" className="h-[46rem] max-w-5xl" bodyClassName="flex flex-1 flex-col overflow-hidden p-0">
        <DialogDescription className="sr-only">Phụ đề, giọng đọc, bản dịch và nguồn lời của video</DialogDescription>
        <Tabs.Root orientation="vertical" defaultValue="subtitles" className="flex min-h-0 flex-1">
          <Tabs.List aria-label="Nhóm tùy chọn" className="grid w-60 shrink-0 content-start gap-1 border-r p-3">
            {shownGroups.map((group) => {
              const { name, icon: GroupIcon } = GROUPS[group];
              return (
                <Tabs.Trigger
                  key={group}
                  value={group}
                  className="text-muted-foreground hover:bg-muted hover:text-foreground focus-visible:ring-ring/50 data-[state=active]:bg-accent data-[state=active]:text-accent-foreground flex cursor-pointer items-center gap-3 rounded-lg px-3 py-2 text-left outline-none focus-visible:ring-3"
                >
                  <GroupIcon className="size-5 shrink-0" />
                  <span className="min-w-0 flex-1">
                    <span className="block font-medium">{name}</span>
                    <span className="block truncate text-[0.8125rem] opacity-85" title={summaries[group]}>
                      {summaries[group]}
                    </span>
                  </span>
                  {marks[group] && (
                    <>
                      <span className="bg-primary size-2 shrink-0 rounded-full" aria-hidden />
                      <span className="sr-only">, đã đổi</span>
                    </>
                  )}
                </Tabs.Trigger>
              );
            })}
          </Tabs.List>
          <Panel group="subtitles">
            <div className="grid items-start gap-5 md:grid-cols-2">
              <DubResult value={settings} onChange={change} />
            </div>
            {hasSubtitles(settings.adds) &&
              (settings.burnSubtitles && project.videoFound ? (
                <LookEditor video={project.video} seconds={project.source?.seconds ?? null} language={language} screenTools={screenTools} look={settings.look} onChange={(look) => change({ look })} />
              ) : (
                <p className="bg-muted rounded-lg px-3 py-2.5 text-sm">
                  {settings.burnSubtitles ? "Cần có video gốc để chỉnh kiểu chữ." : "Muốn chỉnh cỡ, màu, vị trí chữ hoặc che phụ đề có sẵn thì chọn “In vào hình”."}
                </p>
              ))}
          </Panel>
          <Panel group="voice" narrow>
            <DubVoiceOptions settings={settings} voices={voices} onChange={change} />
            {words === "keep" && <p className="text-muted-foreground text-sm">Câu đã chọn giọng riêng ở bảng lời vẫn giữ giọng đó.</p>}
          </Panel>
          <Panel group="translation" narrow>
            <DubTranslationOptions language={language} settings={settings} onChange={change} />
            {words !== "keep" ? (
              <p className="bg-muted rounded-lg px-3 py-2.5 text-sm">{words === "vietnamese" ? "Lời lấy từ tệp tiếng Việt nên máy không dịch." : "Lời được lấy lại từ đầu nên mọi câu đều được dịch mới."}</p>
            ) : (
              <Choice checked={translate} disabled={!translatable} onChange={setTranslate} name="Dịch lại theo mục này">
                {translatable ? "Tự bật khi bạn đổi loại video, tên hoặc ghi chú. Câu bạn đã tự sửa được giữ nguyên." : "Mọi câu đều do bạn viết hoặc lấy từ tệp tiếng Việt, nên không có gì để dịch lại."}
              </Choice>
            )}
          </Panel>
          <Panel group="words" narrow>
            <SegmentedChoice
              label="Tiếng gốc trong video"
              options={LANGUAGES}
              value={language}
              onChange={(language) => {
                setLanguage(language);
                setPath(null);
              }}
            />
            <DubLanguageTools language={language} tools={languageTools} />
            <DubWordsSource
              options={WORDS.filter(({ id }) => id !== "keep" || language === project.language)}
              value={words}
              onChange={(next) => {
                setWords(next);
                setPath(null);
              }}
            >
              {lacksReader && <DubScreenTools tools={screenTools} />}
              {isFile && subtitles && (
                <SubtitleFileButton key={`${words}-${language}`} video={project.video} language={language} value={subtitles} onChange={({ path }) => setPath(path)} />
              )}
            </DubWordsSource>
            {words !== "keep" && (
              <p className="bg-accent/50 rounded-lg px-3 py-2.5 text-sm">
                {language !== project.language && `Lời ${languageName(project.language)} không dùng được cho ${languageName(language)}. `}
                Lời đang có và mọi câu bạn đã sửa sẽ được thay bằng lời mới.
              </p>
            )}
          </Panel>
        </Tabs.Root>
        <div className="grid gap-2.5 border-t px-5 py-3.5">
          {redo.from !== "video" && (
            <Choice checked={stop} onChange={setStop} name="Dừng để duyệt bản dịch">
              {stop ? "Xem và sửa lời trước, rồi mới tạo video." : "Máy làm một mạch tới khi có tệp video mới."}
            </Choice>
          )}
          <div className="flex flex-col gap-2 sm:flex-row sm:flex-wrap sm:items-center sm:justify-between">
            <div className="min-w-0 flex-1 basis-72">
              <p id="dub-redo-work" className="text-sm" role="status">
                {obstacle ?? (onlySaves ? "Bản dịch đang chờ bạn duyệt. Tùy chọn mới được dùng khi tạo video." : `${describeWork(work.steps, stops, words === "video")}. ${time}`)}
              </p>
              {footer.outputNote && (
                <p id="dub-options-output-note" className="text-muted-foreground mt-0.5 text-xs">
                  {footer.outputNote}
                </p>
              )}
            </div>
            <div className="flex flex-wrap items-center justify-end gap-2">
              {footer.secondaryLabel && (
                <Button size="lg" variant="outline" onClick={() => onClose(settings)}>
                  {footer.secondaryLabel}
                </Button>
              )}
              {footer.primaryLabel && (
                <Button
                  size="lg"
                  className="px-4"
                  aria-describedby={footer.outputNote ? "dub-options-output-note dub-redo-work" : "dub-redo-work"}
                  disabled={!footer.primarySavesOnly && obstacle !== null}
                  onClick={() =>
                    footer.primarySavesOnly
                      ? onClose(settings)
                      : redo.from === "words" && project.lines.length > 0
                        ? setAsking(true)
                        : start()
                  }
                >
                  {!footer.primarySavesOnly && <MainIcon weight="bold" />} {footer.primaryLabel}
                </Button>
              )}
            </div>
          </div>
        </div>
        <AlertDialog open={asking} onOpenChange={setAsking}>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Thay hết lời đang có?</AlertDialogTitle>
              <AlertDialogDescription>
                Lời đã chép và mọi câu bạn đã sửa trong bản này sẽ mất, không lấy lại được. {hadVideo && "Bản video đã lưu trước đó vẫn được giữ nguyên."}
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Giữ nguyên</AlertDialogCancel>
              <AlertDialogAction variant="destructive" onClick={start}>
                Thay và làm lại
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </DialogContent>
    </Dialog>
  );
}

function Panel({ group, narrow = false, children }: { group: Group; narrow?: boolean; children: ReactNode }) {
  return (
    <Tabs.Content value={group} className="focus-visible:ring-ring/50 min-w-0 flex-1 overflow-y-auto p-5 outline-none focus-visible:ring-3 focus-visible:ring-inset">
      <div className={cn("grid gap-5", narrow && "max-w-xl")}>{children}</div>
    </Tabs.Content>
  );
}

function Choice({ checked, disabled, onChange, name, children }: { checked: boolean; disabled?: boolean; onChange: (checked: boolean) => void; name: string; children: ReactNode }) {
  return (
    <label className={cn("flex gap-3", !disabled && "cursor-pointer")}>
      <Checkbox className="mt-1" checked={checked} disabled={disabled} onCheckedChange={(checked) => onChange(checked === true)} />
      <span>
        <span className="font-medium">{name}</span>
        <span className="text-muted-foreground block text-sm">{children}</span>
      </span>
    </label>
  );
}
