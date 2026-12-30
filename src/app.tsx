import { ArrowsClockwiseIcon, FilmSlateIcon, GearSixIcon, HardDrivesIcon, MicrophoneStageIcon, SpeakerHighIcon, SubtitlesIcon } from "@phosphor-icons/react";
import { domMax, LazyMotion, MotionConfig } from "motion/react";
import { useCallback, useEffect, useState } from "react";
import { CloseDialog } from "@/components/close-dialog";
import { type NavItem, Sidebar } from "@/components/sidebar";
import { UpdateNotice } from "@/components/update-notice";
import { Toaster } from "@/components/ui/sonner";
import { useReadings } from "@/hooks/use-readings";
import { useSettings } from "@/hooks/use-settings";
import { useStoredState } from "@/hooks/use-stored-state";
import { useTranscripts } from "@/hooks/use-transcripts";
import { useUpdates } from "@/hooks/use-updates";
import { useVoices } from "@/hooks/use-voices";
import { useWords } from "@/hooks/use-words";
import { type AppStatus, appStatus } from "@/lib/api";
import { stopPlayback } from "@/lib/playback";
import { DubScreen } from "@/screens/dub-screen";
import { SettingsScreen, type SettingsTab } from "@/screens/settings-screen";
import { SpeakScreen } from "@/screens/speak-screen";
import { StorageScreen } from "@/screens/storage-screen";
import { TranscribeScreen } from "@/screens/transcribe-screen";
import { VoicesScreen } from "@/screens/voices-screen";

type ScreenId = "speak" | "transcribe" | "dub" | "voices" | "storage" | "settings";

const SCREENS: NavItem<ScreenId>[] = [
  { id: "dub", label: "VietSub và Thuyết Minh", icon: FilmSlateIcon, group: "create", shortcut: "1" },
  { id: "speak", label: "Text to Speech", icon: SpeakerHighIcon, group: "create", shortcut: "2" },
  { id: "transcribe", label: "Speech to Text", icon: SubtitlesIcon, group: "create", shortcut: "3" },
  { id: "voices", label: "Quản lý giọng", icon: MicrophoneStageIcon, group: "create", shortcut: "4" },
  { id: "storage", label: "Dung lượng", icon: HardDrivesIcon, group: "tools", shortcut: "5" },
];

const SHORTCUT_ORDER: ScreenId[] = ["dub", "speak", "transcribe", "voices", "storage", "settings"];

const isBoolean = (value: unknown): value is boolean => typeof value === "boolean";

export function App() {
  const [screen, setScreen] = useState<ScreenId>("dub");
  /** How often each screen was pressed in the sidebar while it was already shown. That leads back to its first page. */
  const [homePresses, setHomePresses] = useState<Partial<Record<ScreenId, number>>>({});
  const [status, setStatus] = useState<AppStatus | null>(null);
  const settings = useSettings();
  const [narrowSidebar, setNarrowSidebar] = useStoredState("narrowSidebar", false, isBoolean);
  /** Null until the settings are opened. */
  const [settingsTab, setSettingsTab] = useState<SettingsTab | null>(null);
  const voices = useVoices();
  const readings = useReadings();
  const transcripts = useTranscripts();
  const [dubPercent, setDubPercent] = useState<number | null>(null);
  /** Id of the dubbing that is being worked on. */
  const [dubRunning, setDubRunning] = useState<string | null>(null);
  const [installPercent, setInstallPercent] = useState<number | null>(null);
  const [dubWaiting, setDubWaiting] = useState(false);

  /** Counts deletions on the storage screen, for the screens with their own lists. */
  const [storageChanges, setStorageChanges] = useState(0);
  /** Counts changes of how words are read, which an open dubbing may have to be read again for. */
  const [wordChanges, setWordChanges] = useState(0);
  const words = useWords(useCallback(() => setWordChanges((count) => count + 1), []));

  const loadStatus = () => void appStatus().then(setStatus);
  const updates = useUpdates(settings.autoUpdateCheck, () => {
    loadStatus();
    void voices.reload();
  });

  useEffect(loadStatus, []);

  // Without the engine nothing else works yet, so start where it can be downloaded.
  const engineMissing = status !== null && !status.ttsInstalled;
  useEffect(() => {
    if (!engineMissing) return;
    setSettingsTab("updates");
    setScreen("settings");
  }, [engineMissing]);

  // A hidden screen offers no way to pause, so its sound stops with it.
  const navigate = useCallback(
    (next: ScreenId) => {
      if (next !== screen) stopPlayback();
      // Settled now: it must not jump when a new version is found while the user looks at another one.
      if (next === "settings") setSettingsTab((prev) => prev ?? (updates.waiting ? "updates" : "appearance"));
      setScreen(next);
    },
    [screen, updates.waiting],
  );

  // Coming from another screen shows the page that was left. Only the sidebar does this, not the shortcuts: those also
  // work while the user types, and words that are not saved yet would be lost.
  const pressScreen = (id: ScreenId) => {
    if (id === screen) setHomePresses((presses) => ({ ...presses, [id]: (presses[id] ?? 0) + 1 }));
    else navigate(id);
  };

  // Desktop ergonomics: Ctrl+1..6 jumps cleanly between screens, Ctrl+B gives them more room.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey) return;
      if (event.key.toLowerCase() === "b") {
        event.preventDefault();
        if (!event.repeat) setNarrowSidebar(!narrowSidebar);
        return;
      }
      const index = Number(event.key) - 1;
      const target = SHORTCUT_ORDER[index];
      if (!target) return;
      event.preventDefault();
      navigate(target);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [navigate, narrowSidebar, setNarrowSidebar]);

  const items = SCREENS.map((item) =>
    item.id === "dub" ? { ...item, percent: dubPercent ?? installPercent, notice: dubWaiting ? "Bản dịch chờ duyệt" : undefined } : item,
  );

  const { found, task } = updates;
  const updatesShown = screen === "settings" && settingsTab === "updates";
  const updateLabel =
    task?.kind === "check" ? "Đang kiểm tra…" : found ? `Có bản ${found.version}` : task?.kind === "ai" ? "Đang cài bộ đọc…" : "Kiểm tra cập nhật";
  const pressUpdate = () => {
    if (updatesShown) void updates.check();
    else if (found) updates.openNotice();
    else void updates.checkApp();
  };

  return (
    <MotionConfig reducedMotion={settings.calm ? "always" : "never"}>
      <LazyMotion features={domMax}>
        <div className="flex h-full bg-(image:--shell)">
          <Sidebar
            items={items}
            last={{
              id: "settings",
              label: "Cài đặt",
              icon: GearSixIcon,
              shortcut: "6",
              // A new version of the app is marked on its own button.
              notice: updates.componentsWaiting ? "Cần cập nhật bộ đọc và mô hình" : undefined,
            }}
            update={{
              id: "update",
              label: updateLabel,
              icon: ArrowsClockwiseIcon,
              notice: found && task?.kind !== "app" ? "Có bản mới" : undefined,
              percent: task?.kind === "app" ? Math.round((task.share ?? 0) * 100) : null,
              disabled: task !== null && (updatesShown || !found),
            }}
            onUpdate={pressUpdate}
            current={screen}
            onNavigate={pressScreen}
            narrow={narrowSidebar}
            onNarrow={setNarrowSidebar}
          />
          <UpdateNotice updates={updates} allowed={!updatesShown} narrow={narrowSidebar} />
          {/* Screens stay mounted so typed text and results survive navigation. */}
          <main className="@container/screen bg-card studio-surface relative my-2.5 mr-2.5 min-w-0 flex-1 overflow-hidden rounded-3xl border">
            <div className="screen" hidden={screen !== "speak"} inert={screen !== "speak"}>
              <SpeakScreen active={screen === "speak"} voices={voices} readings={readings} />
            </div>
            <div className="screen" hidden={screen !== "transcribe"} inert={screen !== "transcribe"}>
              <TranscribeScreen active={screen === "transcribe"} homePresses={homePresses.transcribe ?? 0} status={status} transcripts={transcripts} />
            </div>
            <div className="screen" hidden={screen !== "dub"} inert={screen !== "dub"}>
              <DubScreen
                active={screen === "dub"}
                homePresses={homePresses.dub ?? 0}
                voices={voices}
                usualVoice={settings.dubbingVoice}
                usualChoices={settings.dubbingChoices}
                onChoices={settings.keepDubbingChoices}
                lastStart={settings.dubbingStart}
                onStart={settings.keepDubbingStart}
                onPercent={setDubPercent}
                onRunning={setDubRunning}
                onInstallPercent={setInstallPercent}
                onWaiting={setDubWaiting}
                changes={storageChanges + wordChanges}
              />
            </div>
            <div className="screen" hidden={screen !== "voices"} inert={screen !== "voices"}>
              <VoicesScreen active={screen === "voices"} homePresses={homePresses.voices ?? 0} voices={voices} forDubbing={settings.dubbingVoice} onUseForDubbing={settings.chooseDubbingVoice} />
            </div>
            <div className="screen" hidden={screen !== "storage"} inert={screen !== "storage"}>
              <StorageScreen
                active={screen === "storage"}
                dubbing={dubRunning}
                onChanged={() => {
                  setStorageChanges((count) => count + 1);
                  void readings.reload();
                  void transcripts.reload();
                }}
              />
            </div>
            <div className="screen" hidden={screen !== "settings"} inert={screen !== "settings"}>
              <SettingsScreen
                tab={settingsTab ?? "appearance"}
                onTab={(tab) => {
                  stopPlayback();
                  setSettingsTab(tab);
                }}
                settings={settings}
                words={words}
                updates={updates}
                voice={voices.selected}
              />
            </div>
          </main>
          <Toaster theme={settings.shownTheme} position="top-center" />
          <CloseDialog />
        </div>
      </LazyMotion>
    </MotionConfig>
  );
}
