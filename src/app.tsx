import { ArrowsClockwiseIcon, DownloadSimpleIcon, FilmSlateIcon, HardDrivesIcon, MicrophoneStageIcon, SpeakerHighIcon, SubtitlesIcon } from "@phosphor-icons/react";
import { useCallback, useEffect, useState } from "react";
import { type NavItem, Sidebar } from "@/components/sidebar";
import { Toaster } from "@/components/ui/sonner";
import { useReadings } from "@/hooks/use-readings";
import { useTheme } from "@/hooks/use-theme";
import { useTranscripts } from "@/hooks/use-transcripts";
import { useUpdates } from "@/hooks/use-updates";
import { useVoices } from "@/hooks/use-voices";
import { type AppStatus, appStatus } from "@/lib/api";
import { stopPlayback } from "@/lib/playback";
import { DownloadScreen } from "@/screens/download-screen";
import { DubScreen } from "@/screens/dub-screen";
import { SpeakScreen } from "@/screens/speak-screen";
import { StorageScreen } from "@/screens/storage-screen";
import { TranscribeScreen } from "@/screens/transcribe-screen";
import { UpdatesScreen } from "@/screens/updates-screen";
import { VoicesScreen } from "@/screens/voices-screen";

type ScreenId = "speak" | "transcribe" | "download" | "dub" | "voices" | "storage" | "updates";

const SCREENS: NavItem<ScreenId>[] = [
  { id: "speak", label: "Đọc văn bản", icon: SpeakerHighIcon },
  { id: "transcribe", label: "Chép lời từ tệp", icon: SubtitlesIcon },
  { id: "download", label: "Tải video", icon: DownloadSimpleIcon },
  { id: "dub", label: "Lồng tiếng video", icon: FilmSlateIcon },
  { id: "voices", label: "Giọng của tôi", icon: MicrophoneStageIcon },
  { id: "storage", label: "Dung lượng", icon: HardDrivesIcon },
  { id: "updates", label: "Cập nhật", icon: ArrowsClockwiseIcon },
];

export function App() {
  const [screen, setScreen] = useState<ScreenId>("speak");
  const [status, setStatus] = useState<AppStatus | null>(null);
  const { theme, toggle } = useTheme();
  const voices = useVoices();
  const readings = useReadings();
  const transcripts = useTranscripts();
  const [dubPercent, setDubPercent] = useState<number | null>(null);
  const [dubWaiting, setDubWaiting] = useState(false);
  const [downloadPercent, setDownloadPercent] = useState<number | null>(null);
  /** A downloaded video on its way to the dubbing screen. */
  const [toDub, setToDub] = useState<string | null>(null);
  const forgetToDub = useCallback(() => setToDub(null), []);

  /** Counts deletions on the storage screen, for the screens with their own lists. */
  const [storageChanges, setStorageChanges] = useState(0);

  const loadStatus = () => void appStatus().then(setStatus);
  const updates = useUpdates(() => {
    loadStatus();
    void voices.reload();
  });

  useEffect(loadStatus, []);

  // Without the engine nothing else works yet, so start where it can be downloaded.
  const engineMissing = status !== null && !status.ttsInstalled;
  useEffect(() => {
    if (engineMissing) setScreen("updates");
  }, [engineMissing]);

  // A hidden screen offers no way to pause, so its sound stops with it.
  const navigate = (next: ScreenId) => {
    if (next !== screen) stopPlayback();
    setScreen(next);
  };

  const items = SCREENS.map((item) => {
    if (item.id === "updates" && updates.waiting) return { ...item, notice: "Có bản mới" };
    if (item.id === "download") return { ...item, percent: downloadPercent };
    return item.id === "dub" ? { ...item, percent: dubPercent, notice: dubWaiting ? "Bản dịch chờ duyệt" : undefined } : item;
  });

  return (
    <div className="flex h-full">
      <Sidebar items={items} current={screen} onNavigate={navigate} theme={theme} onToggleTheme={toggle} />
      {/* Screens stay mounted so typed text and results survive navigation. */}
      <main className="bg-card my-2 mr-2 min-w-0 flex-1 overflow-hidden rounded-xl border">
        <div className="h-full" hidden={screen !== "speak"}>
          <SpeakScreen active={screen === "speak"} voices={voices} readings={readings} />
        </div>
        <div className="h-full" hidden={screen !== "transcribe"}>
          <TranscribeScreen active={screen === "transcribe"} status={status} transcripts={transcripts} />
        </div>
        <div className="h-full" hidden={screen !== "download"}>
          <DownloadScreen
            onPercent={setDownloadPercent}
            changes={storageChanges}
            onDub={
              dubPercent === null
                ? (path) => {
                    setToDub(path);
                    navigate("dub");
                  }
                : null
            }
          />
        </div>
        <div className="h-full" hidden={screen !== "dub"}>
          <DubScreen active={screen === "dub"} voices={voices} onPercent={setDubPercent} onWaiting={setDubWaiting} given={toDub} onTaken={forgetToDub} changes={storageChanges} />
        </div>
        <div className="h-full" hidden={screen !== "voices"}>
          <VoicesScreen active={screen === "voices"} voices={voices} />
        </div>
        <div className="h-full" hidden={screen !== "storage"}>
          <StorageScreen
            active={screen === "storage"}
            dubbing={dubPercent !== null}
            onChanged={() => {
              setStorageChanges((count) => count + 1);
              void readings.reload();
              void transcripts.reload();
            }}
          />
        </div>
        <div className="h-full" hidden={screen !== "updates"}>
          <UpdatesScreen updates={updates} />
        </div>
      </main>
      <Toaster theme={theme} position="top-center" />
    </div>
  );
}
