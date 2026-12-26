import { CheckIcon, EyeIcon, EyeSlashIcon, FilmSlateIcon, type Icon, PencilSimpleIcon, SpeakerHighIcon, StarIcon, TrashIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { Button } from "@/components/ui/button";
import { VoiceAvatar } from "@/components/voice-avatar";
import type { VoiceActions } from "@/components/voice-card";
import { VoicePreviewButton } from "@/components/voice-preview-button";
import type { Preview } from "@/hooks/use-voice-preview";
import type { Voice } from "@/lib/api";
import { describeVoice } from "@/lib/voice-list";

interface Props {
  voice: Voice;
  forSpeech: boolean;
  forDubbing: boolean;
  preview: Preview | null;
  onPreview: (voiceId: string, isPlaying: boolean) => void;
  actions: VoiceActions;
}

/** Mount it with the voice's id as key: pressing a button twice must not reach the next voice. */
export function VoiceDetails({ voice, forSpeech, forDubbing, preview, onPreview, actions }: Props) {
  return (
    <div className="flex flex-col gap-5 px-6 pt-7 pb-7">
      <div className="flex items-center gap-4">
        <VoiceAvatar voice={voice} playing={preview?.voiceId === voice.id && preview.phase === "playing"} className="size-16 text-xl" />
        <div className="min-w-0">
          <h2 className="text-xl leading-snug [overflow-wrap:anywhere]">{voice.name}</h2>
          <p className="text-muted-foreground text-sm">{voice.custom ? "Tạo từ bản ghi âm" : describeVoice(voice)}</p>
          {voice.originalName && <p className="text-muted-foreground text-sm">Tên gốc: {voice.originalName}</p>}
        </div>
      </div>

      <div className="grid gap-2 [&>button]:h-10">
        <VoicePreviewButton voice={voice} preview={preview} onToggle={onPreview} />
        <UseButton icon={SpeakerHighIcon} main inUse={forSpeech} onUse={() => actions.useForSpeech(voice)}>
          {forSpeech ? "Đang dùng để đọc văn bản" : "Dùng để đọc văn bản"}
        </UseButton>
        <UseButton icon={FilmSlateIcon} inUse={forDubbing} onUse={() => actions.useForDubbing(voice)}>
          {forDubbing ? "Đang dùng để lồng tiếng" : "Dùng để lồng tiếng"}
        </UseButton>
      </div>

      <div className="grid gap-0.5 border-t pt-4 [&>button]:h-9 [&>button]:justify-start">
        <Button variant="ghost" aria-pressed={voice.favorite} onClick={() => actions.favor(voice, !voice.favorite)}>
          <StarIcon weight={voice.favorite ? "fill" : "regular"} className={cn(voice.favorite && "text-ring")} /> Yêu thích
        </Button>
        <Button variant="ghost" onClick={() => actions.rename(voice)}>
          <PencilSimpleIcon /> Đổi tên
        </Button>
        {voice.custom ? (
          <Button variant="ghost" className="text-destructive hover:text-destructive" onClick={() => actions.remove(voice)}>
            <TrashIcon /> Xóa giọng
          </Button>
        ) : (
          <Button variant="ghost" onClick={() => actions.hide(voice, !voice.hidden)}>
            {voice.hidden ? <EyeIcon /> : <EyeSlashIcon />} {voice.hidden ? "Hiện lại" : "Ẩn giọng này"}
          </Button>
        )}
      </div>
    </div>
  );
}

/** Stays a button while the voice is in use, so that the keyboard does not lose its place. */
function UseButton({ icon: UseIcon, main = false, inUse, onUse, children }: { icon: Icon; main?: boolean; inUse: boolean; onUse: () => void; children: string }) {
  return (
    <Button variant={main && !inUse ? "default" : "outline"} aria-pressed={inUse} className={cn(inUse && "text-ring hover:text-ring")} onClick={() => !inUse && onUse()}>
      {inUse ? <CheckIcon weight="bold" /> : <UseIcon weight={main ? "fill" : "regular"} />} {children}
    </Button>
  );
}
