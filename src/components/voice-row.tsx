import {
  DotsThreeIcon,
  EyeIcon,
  EyeSlashIcon,
  FilmSlateIcon,
  PencilSimpleIcon,
  SpeakerHighIcon,
  StarIcon,
  TrashIcon,
} from "@phosphor-icons/react";
import { cn } from "cn";
import { useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { VoicePreviewButton } from "@/components/voice-preview-button";
import type { Preview } from "@/hooks/use-voice-preview";
import type { Voice } from "@/lib/api";
import { describeVoice, voiceTint } from "@/lib/voice-list";

interface Props {
  voice: Voice;
  /** Chosen for reading texts. */
  forSpeech: boolean;
  /** New dubbings start with it. */
  forDubbing: boolean;
  preview: Preview | null;
  onPreview: (voiceId: string, isPlaying: boolean) => void;
  onUseForSpeech: () => void;
  onUseForDubbing: () => void;
  onFavorite: (favorite: boolean) => void;
  onHide: (hidden: boolean) => void;
  onRename: () => void;
  onDelete: () => void;
}

const BADGE = "bg-accent text-accent-foreground flex items-center gap-1 rounded-full px-2 py-0.5 text-xs font-medium whitespace-nowrap";

export function VoiceRow({ voice, forSpeech, forDubbing, preview, onPreview, onUseForSpeech, onUseForDubbing, onFavorite, onHide, onRename, onDelete }: Props) {
  const [menuOpen, setMenuOpen] = useState(false);
  /** Opens a dialog once the menu is gone, so that closing the dialog gives the focus back to the menu button. */
  const dialog = useRef<(() => void) | null>(null);
  return (
    <li data-voice={voice.id} className="flex items-center gap-3 border-b py-2 last:border-0">
      <span className={cn("hexagon h-8 w-7 shrink-0", voiceTint(voice))} aria-hidden />
      <div className="mr-auto min-w-0">
        <p className="truncate font-medium" title={voice.name}>
          {voice.name}
        </p>
        <p className="text-muted-foreground truncate text-[0.8125rem]">
          {voice.custom ? "Tạo từ bản ghi âm" : describeVoice(voice)}
          {voice.originalName && `. Tên gốc: ${voice.originalName}`}
        </p>
      </div>
      {forSpeech && (
        <span className={BADGE}>
          <SpeakerHighIcon weight="fill" /> Đọc văn bản
        </span>
      )}
      {forDubbing && (
        <span className={BADGE}>
          <FilmSlateIcon weight="fill" /> Lồng tiếng
        </span>
      )}
      <div className="flex shrink-0">
        <VoicePreviewButton compact voice={voice} preview={preview} onToggle={onPreview} />
        <Button
          variant="ghost"
          size="icon"
          aria-pressed={voice.favorite}
          aria-label={`Yêu thích ${voice.name}`}
          title={voice.favorite ? "Bỏ yêu thích" : "Yêu thích"}
          onClick={() => onFavorite(!voice.favorite)}
        >
          <StarIcon weight={voice.favorite ? "fill" : "regular"} className={cn(voice.favorite && "text-ring")} />
        </Button>
        <DropdownMenu open={menuOpen} onOpenChange={setMenuOpen}>
          <DropdownMenuTrigger asChild>
            <Button variant="ghost" size="icon" aria-label={`Thêm lựa chọn cho ${voice.name}`} title="Thêm lựa chọn">
              <DotsThreeIcon weight="bold" />
            </Button>
          </DropdownMenuTrigger>
          {/* Ctrl with a number goes to another screen, where the menu must not stay. */}
          <DropdownMenuContent
            onKeyDown={(e) => (e.ctrlKey || e.metaKey) && setMenuOpen(false)}
            onCloseAutoFocus={() => {
              if (dialog.current) setTimeout(dialog.current);
              dialog.current = null;
            }}
          >
            <DropdownMenuItem disabled={forSpeech} onSelect={onUseForSpeech}>
              <SpeakerHighIcon /> {forSpeech ? "Đang dùng để đọc văn bản" : "Dùng để đọc văn bản"}
            </DropdownMenuItem>
            <DropdownMenuItem disabled={forDubbing} onSelect={onUseForDubbing}>
              <FilmSlateIcon /> {forDubbing ? "Đang dùng để lồng tiếng" : "Dùng để lồng tiếng"}
            </DropdownMenuItem>
            <DropdownMenuSeparator />
            <DropdownMenuItem onSelect={() => void (dialog.current = onRename)}>
              <PencilSimpleIcon /> Đổi tên
            </DropdownMenuItem>
            {voice.custom ? (
              <DropdownMenuItem destructive onSelect={() => void (dialog.current = onDelete)}>
                <TrashIcon /> Xóa giọng
              </DropdownMenuItem>
            ) : (
              <DropdownMenuItem onSelect={() => onHide(!voice.hidden)}>
                {voice.hidden ? <EyeIcon /> : <EyeSlashIcon />} {voice.hidden ? "Hiện lại" : "Ẩn giọng này"}
              </DropdownMenuItem>
            )}
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
    </li>
  );
}
