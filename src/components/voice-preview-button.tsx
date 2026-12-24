import { PlayIcon, SpinnerIcon, StopIcon } from "@phosphor-icons/react";
import { Button } from "@/components/ui/button";
import type { Preview } from "@/hooks/use-voice-preview";
import type { Voice } from "@/lib/api";

interface Props {
  voice: Voice;
  preview: Preview | null;
  onToggle: (voiceId: string, isPlaying: boolean) => void;
  /** Leaves out the visible label, for tight rows. */
  compact?: boolean;
}

export function VoicePreviewButton({ voice, preview, onToggle, compact = false }: Props) {
  const phase = preview?.voiceId === voice.id ? preview.phase : null;
  const label = phase === "playing" ? "Dừng" : phase === "loading" ? "Đang tạo" : "Nghe thử";
  return (
    <Button
      variant={compact ? "ghost" : "outline"}
      size={compact ? "icon" : "default"}
      aria-label={`${label} ${voice.name}`}
      title={compact ? label : undefined}
      disabled={phase === "loading"}
      onClick={() => onToggle(voice.id, phase === "playing")}
    >
      {phase === "loading" ? (
        <SpinnerIcon className="animate-spin" />
      ) : phase === "playing" ? (
        <StopIcon weight="fill" />
      ) : (
        <PlayIcon weight="fill" />
      )}
      {!compact && label}
    </Button>
  );
}
