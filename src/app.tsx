import { MicrophoneStageIcon, SpeakerHighIcon, SubtitlesIcon } from "@phosphor-icons/react";
import { useEffect, useState } from "react";
import { type NavItem, Sidebar } from "@/components/sidebar";
import { Toaster } from "@/components/ui/sonner";
import { useTheme } from "@/hooks/use-theme";
import { useVoices } from "@/hooks/use-voices";
import { type AppStatus, appStatus } from "@/lib/api";
import { stopPlayback } from "@/lib/playback";
import { SpeakScreen } from "@/screens/speak-screen";
import { TranscribeScreen } from "@/screens/transcribe-screen";
import { VoicesScreen } from "@/screens/voices-screen";

type ScreenId = "speak" | "transcribe" | "voices";

const SCREENS: NavItem<ScreenId>[] = [
  { id: "speak", label: "Đọc văn bản", icon: SpeakerHighIcon },
  { id: "transcribe", label: "Chép lời từ tệp", icon: SubtitlesIcon },
  { id: "voices", label: "Giọng của tôi", icon: MicrophoneStageIcon },
];

export function App() {
  const [screen, setScreen] = useState<ScreenId>("speak");
  const [status, setStatus] = useState<AppStatus | null>(null);
  const { theme, toggle } = useTheme();
  const voices = useVoices();

  useEffect(() => void appStatus().then(setStatus), []);

  // A hidden screen offers no way to pause, so its sound stops with it.
  const navigate = (next: ScreenId) => {
    if (next !== screen) stopPlayback();
    setScreen(next);
  };

  return (
    <div className="flex h-full">
      <Sidebar items={SCREENS} current={screen} onNavigate={navigate} theme={theme} onToggleTheme={toggle} />
      {/* Screens stay mounted so typed text and results survive navigation. */}
      <main className="bg-card my-2 mr-2 min-w-0 flex-1 overflow-hidden rounded-xl border">
        <div className="h-full" hidden={screen !== "speak"}>
          <SpeakScreen active={screen === "speak"} voices={voices} />
        </div>
        <div className="h-full" hidden={screen !== "transcribe"}>
          <TranscribeScreen active={screen === "transcribe"} status={status} />
        </div>
        <div className="h-full" hidden={screen !== "voices"}>
          <VoicesScreen active={screen === "voices"} voices={voices} />
        </div>
      </main>
      <Toaster theme={theme} position="top-center" />
    </div>
  );
}
