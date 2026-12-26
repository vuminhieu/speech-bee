import { PlayIcon, SpinnerIcon, StopIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { Button } from "@/components/ui/button";
import type { Preview } from "@/hooks/use-voice-preview";
import type { Voice } from "@/lib/api";

interface Props {
  voice: Voice;
  preview: Preview | null;
  onToggle: (voiceId: string, isPlaying: boolean) => void;
  /** Leaves out the visible label, for tight rows. */
  compact?: boolean;
  /** Stands out on a card that is chosen. Only for tight rows. */
  strong?: boolean;
  tabIndex?: number;
}

export function VoicePreviewButton({ voice, preview, onToggle, compact = false, strong = false, tabIndex }: Props) {
  const phase = preview?.voiceId === voice.id ? preview.phase : null;
  const label = phase === "playing" ? "Dừng" : phase === "loading" ? "Đang tạo" : "Nghe thử";
  return (
    <Button
      variant={compact ? "ghost" : "outline"}
      size={compact ? "icon" : "default"}
      className={cn(
        compact && "rounded-full",
        compact && (strong || phase ? "bg-primary text-primary-foreground hover:bg-primary hover:text-primary-foreground dark:hover:bg-primary" : "bg-accent text-accent-foreground hover:bg-primary hover:text-primary-foreground dark:hover:bg-primary"),
      )}
      tabIndex={tabIndex}
      aria-label={`${label} ${voice.name}`}
      title={compact ? label : undefined}
      // Not `disabled`: the keyboard would lose its place while the sample is made.
      aria-disabled={phase === "loading"}
      onClick={() => phase !== "loading" && onToggle(voice.id, phase === "playing")}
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
