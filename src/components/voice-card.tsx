import { DotsThreeIcon, EyeIcon, EyeSlashIcon, FilmSlateIcon, PencilSimpleIcon, SpeakerHighIcon, StarIcon, TrashIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { VoiceAvatar } from "@/components/voice-avatar";
import { VoicePreviewButton } from "@/components/voice-preview-button";
import type { Preview } from "@/hooks/use-voice-preview";
import type { Voice } from "@/lib/api";
import { describeBriefly } from "@/lib/voice-list";

/** What can be done with a voice, the same on its card and in its details. */
export interface VoiceActions {
  useForSpeech: (voice: Voice) => void;
  useForDubbing: (voice: Voice) => void;
  favor: (voice: Voice, favorite: boolean) => void;
  hide: (voice: Voice, hidden: boolean) => void;
  rename: (voice: Voice) => void;
  remove: (voice: Voice) => void;
}

interface Props {
  voice: Voice;
  /** Its details are shown. */
  viewed: boolean;
  /** Chosen for reading texts. */
  forSpeech: boolean;
  /** New dubbings start with it. */
  forDubbing: boolean;
  preview: Preview | null;
  onPreview: (voiceId: string, isPlaying: boolean) => void;
  onView: () => void;
  actions: VoiceActions;
}

export function VoiceCard({ voice, viewed, forSpeech, forDubbing, preview, onPreview, onView, actions }: Props) {
  const [menuOpen, setMenuOpen] = useState(false);
  const menu = useRef<HTMLSpanElement>(null);
  /** Where there is no room for the details, the menu offers the same. */
  const view = () => {
    onView();
    if (menu.current?.checkVisibility()) setMenuOpen(true);
  };
  return (
    <li
      data-voice={voice.id}
      className={cn(
        "has-[[data-view]:focus-visible]:ring-ring/50 relative flex items-center bg-surface-elevated gap-2.5 rounded-full border py-2 pr-2.5 pl-2 transition-colors duration-150 has-[[data-view]:focus-visible]:ring-3",
        // Without the details beside them, no card stands out.
        viewed ? "@min-[62rem]/screen:border-ring @min-[62rem]/screen:bg-accent/45" : "hover:border-input",
      )}
    >
      <VoiceAvatar voice={voice} playing={preview?.voiceId === voice.id && preview.phase === "playing"} />
      <button type="button" data-view aria-pressed={viewed} onClick={view} className="min-w-0 flex-1 cursor-pointer text-left outline-none after:absolute after:inset-0">
        <span className="block truncate font-medium" title={voice.name}>
          {voice.name}
        </span>
        <span className="text-muted-foreground block truncate text-[0.8125rem]">{voice.custom ? "Tạo từ bản ghi âm" : describeBriefly(voice)}
          {/* Otherwise a search for it finds a voice for no visible reason. */}
          {voice.originalName && <span className="@min-[62rem]/screen:hidden">. Tên gốc: {voice.originalName}</span>}
        </span>
      </button>
      {forSpeech && <SpeakerHighIcon weight="fill" role="img" aria-label="Đang dùng để đọc văn bản" className="text-ring size-4 shrink-0" />}
      {forDubbing && <FilmSlateIcon weight="fill" role="img" aria-label="Đang dùng để lồng tiếng" className="text-ring size-4 shrink-0" />}
      <div className="relative z-10 flex shrink-0">
        <VoicePreviewButton compact voice={voice} preview={preview} onToggle={onPreview} />
        <Button
          variant="ghost"
          size="icon"
          className="rounded-full"
          aria-pressed={voice.favorite}
          aria-label={`Yêu thích ${voice.name}`}
          title={voice.favorite ? "Bỏ yêu thích" : "Yêu thích"}
          onClick={() => actions.favor(voice, !voice.favorite)}
        >
          <StarIcon weight={voice.favorite ? "fill" : "regular"} className={cn(voice.favorite && "text-ring")} />
        </Button>
        <span ref={menu} className="@min-[62rem]/screen:hidden">
          <VoiceMenu voice={voice} forSpeech={forSpeech} forDubbing={forDubbing} actions={actions} open={menuOpen} onOpenChange={setMenuOpen} />
        </span>
      </div>
    </li>
  );
}

interface MenuProps extends Pick<Props, "voice" | "forSpeech" | "forDubbing" | "actions"> {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

function VoiceMenu({ voice, forSpeech, forDubbing, actions, open, onOpenChange }: MenuProps) {
  /** Opens a dialog once the menu is gone, so that closing the dialog gives the focus back to the menu button. */
  const dialog = useRef<(() => void) | null>(null);
  return (
    <DropdownMenu open={open} onOpenChange={onOpenChange}>
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon" className="rounded-full" aria-label={`Thêm lựa chọn cho ${voice.name}`} title="Thêm lựa chọn">
          <DotsThreeIcon weight="bold" />
        </Button>
      </DropdownMenuTrigger>
      {/* Ctrl with a number goes to another screen, where the menu must not stay. */}
      <DropdownMenuContent
        onKeyDown={(e) => (e.ctrlKey || e.metaKey) && onOpenChange(false)}
        onCloseAutoFocus={() => {
          if (dialog.current) setTimeout(dialog.current);
          dialog.current = null;
        }}
      >
        <DropdownMenuItem disabled={forSpeech} onSelect={() => actions.useForSpeech(voice)}>
          <SpeakerHighIcon /> {forSpeech ? "Đang dùng để đọc văn bản" : "Dùng để đọc văn bản"}
        </DropdownMenuItem>
        <DropdownMenuItem disabled={forDubbing} onSelect={() => actions.useForDubbing(voice)}>
          <FilmSlateIcon /> {forDubbing ? "Đang dùng để lồng tiếng" : "Dùng để lồng tiếng"}
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem onSelect={() => void (dialog.current = () => actions.rename(voice))}>
          <PencilSimpleIcon /> Đổi tên
        </DropdownMenuItem>
        {voice.custom ? (
          <DropdownMenuItem destructive onSelect={() => void (dialog.current = () => actions.remove(voice))}>
            <TrashIcon /> Xóa giọng
          </DropdownMenuItem>
        ) : (
          <DropdownMenuItem onSelect={() => actions.hide(voice, !voice.hidden)}>
            {voice.hidden ? <EyeIcon /> : <EyeSlashIcon />} {voice.hidden ? "Hiện lại" : "Ẩn giọng này"}
          </DropdownMenuItem>
        )}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
