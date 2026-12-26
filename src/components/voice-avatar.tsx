import { cn } from "cn";
import { AudioBars } from "@/components/audio-bars";
import type { Voice } from "@/lib/api";
import { initials, voiceTint } from "@/lib/voice-list";

/** Stands for a voice: its initials on the colour of its region, or moving bars while it is heard. */
export function VoiceAvatar({ voice, playing = false, className = "size-9 text-[0.8125rem]" }: { voice: Voice; playing?: boolean; className?: string }) {
  return (
    <span className={cn("grid shrink-0 place-items-center rounded-full font-semibold text-white", voiceTint(voice), className)} aria-hidden>
      {playing ? <AudioBars active /> : initials(voice.name)}
    </span>
  );
}
