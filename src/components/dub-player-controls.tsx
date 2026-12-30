import { EyeIcon, EyeSlashIcon, PauseIcon, PlayIcon, SpeakerHighIcon, SpeakerLowIcon, SpeakerSlashIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useRef, useState } from "react";
import { SegmentedChoice } from "@/components/segmented-choice";
import { Button } from "@/components/ui/button";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { Slider } from "@/components/ui/slider";
import { clock } from "@/lib/format";
import { type PlayerSound, type Speed, SPEEDS } from "@/lib/player-sync";

const HEARD: { id: "dubbed" | "original"; name: string }[] = [
  { id: "dubbed", name: "Giọng Việt" },
  { id: "original", name: "Tiếng gốc" },
];

const SPEED_OPTIONS = SPEEDS.map((value) => ({
  id: String(value),
  name: `${value.toLocaleString("vi-VN")}×`,
}));

interface Props {
  seconds: number;
  length: number;
  playing: boolean;
  speed: Speed;
  sound: PlayerSound;
  hasDubbed: boolean;
  heard: "dubbed" | "original";
  /** True when burned-in subtitles include a cover box, so the temporary hide toggle is shown. */
  hasCover: boolean;
  coverHidden: boolean;
  /** Disabled while listening to original sound so the control bar does not shift layout. */
  coverDisabled: boolean;
  coverDisabledReason?: string;
  /** Optional preview note shown below the controls (e.g. soft subtitles, voice-only review, timed cover). */
  previewNote: string | null;
  onToggle: () => void;
  onSeek: (seconds: number) => void;
  onSpeed: (speed: Speed) => void;
  onSound: (sound: PlayerSound) => void;
  onHeard: (heard: "dubbed" | "original") => void;
  onToggleCover: () => void;
}

/** Seek bar, play/pause, volume, speed, cover toggle and audio track controls below the video frame. */
export function DubPlayerControls({
  seconds,
  length,
  playing,
  speed,
  sound,
  hasDubbed,
  heard,
  hasCover,
  coverHidden,
  coverDisabled,
  coverDisabledReason,
  previewNote,
  onToggle,
  onSeek,
  onSpeed,
  onSound,
  onHeard,
  onToggleCover,
}: Props) {
  const [volumeOpen, setVolumeOpen] = useState(false);
  const [speedOpen, setSpeedOpen] = useState(false);
  const playButton = useRef<HTMLButtonElement>(null);
  const speedContent = useRef<HTMLDivElement>(null);
  const focusPlayAfterClose = useRef(false);
  /** Only mouse/touch picks close the speed popover immediately; arrow keys keep it open so the user can step through speeds. */
  const pickedSpeedByPointer = useRef(false);

  const isMuted = sound.muted || sound.volume === 0;
  const volumePercent = Math.round(sound.volume * 100);
  const shownVolume = isMuted ? 0 : volumePercent;
  const speedLabel = `${speed.toLocaleString("vi-VN")}×`;
  const SpeakerIcon = isMuted ? SpeakerSlashIcon : sound.volume < 0.5 ? SpeakerLowIcon : SpeakerHighIcon;

  const toggleMute = () => {
    if (isMuted) {
      onSound({ volume: sound.volume > 0 ? sound.volume : 1, muted: false });
    } else {
      onSound({ volume: sound.volume, muted: true });
    }
  };

  return (
    <div className="my-2.5 grid gap-2">
      <div className="flex items-center gap-3">
        <Slider
          data-player-seek=""
          aria-label="Vị trí trong video"
          title="Vị trí trong video (←/→ tua 1 giây, Shift+←/→ tua 0,1 giây)"
          className="min-w-10 flex-1"
          min={0}
          max={Math.max(1, length)}
          step={0.1}
          value={[seconds]}
          onValueChange={([to]) => onSeek(to)}
        />
        <span className="text-sm whitespace-nowrap tabular-nums">
          {clock(seconds)} / {clock(length)}
        </span>
      </div>
      <div className="flex flex-wrap items-center gap-1.5">
        <Button
          ref={playButton}
          variant="ghost"
          size="icon-lg"
          data-player-plays=""
          aria-label={playing ? "Dừng" : "Phát"}
          title={playing ? "Dừng (Space, hoặc Ctrl+Space / F8 khi đang gõ)" : "Phát (Space, hoặc Ctrl+Space / F8 khi đang gõ)"}
          onClick={onToggle}
        >
          {playing ? <PauseIcon weight="fill" className="size-5" /> : <PlayIcon weight="fill" className="size-5" />}
        </Button>

        <Popover open={volumeOpen} onOpenChange={setVolumeOpen}>
          <PopoverTrigger asChild>
            <Button
              variant="ghost"
              size="icon-lg"
              aria-label={isMuted ? "Đang tắt tiếng" : `Âm lượng ${volumePercent}%`}
              title={isMuted ? "Đang tắt tiếng" : `Âm lượng ${volumePercent}%`}
              className={cn(isMuted && "text-muted-foreground")}
            >
              <SpeakerIcon className="size-5" />
            </Button>
          </PopoverTrigger>
          {/* Ctrl with a number switches screens, so close the popover. */}
          <PopoverContent data-player-popover="" side="top" align="start" className="w-64 p-3.5" aria-label="Âm lượng" onKeyDown={(e) => (e.ctrlKey || e.metaKey) && setVolumeOpen(false)}>
            <div className="flex items-center gap-2.5">
              <Button variant="ghost" size="icon-sm" aria-label={isMuted ? "Bật tiếng" : "Tắt tiếng"} title={isMuted ? "Bật tiếng" : "Tắt tiếng"} onClick={toggleMute}>
                <SpeakerIcon className="size-4" />
              </Button>
              <Slider
                aria-label="Mức âm lượng"
                className="flex-1"
                min={0}
                max={100}
                step={1}
                value={[shownVolume]}
                onValueChange={([value]) => onSound({ volume: value / 100, muted: value === 0 })}
              />
              <span className="w-10 shrink-0 text-right text-sm font-medium tabular-nums">{shownVolume}%</span>
            </div>
            <p className="text-muted-foreground mt-2 text-xs">Bấm biểu tượng loa để tắt tiếng.</p>
          </PopoverContent>
        </Popover>

        <Popover
          open={speedOpen}
          onOpenChange={(open) => {
            pickedSpeedByPointer.current = false;
            setSpeedOpen(open);
          }}
        >
          <PopoverTrigger asChild>
            <Button
              variant="ghost"
              size="sm"
              aria-label={`Tốc độ xem ${speedLabel}`}
              title={`Tốc độ xem ${speedLabel}`}
              className={cn("h-9 min-w-11 px-2.5 font-medium tabular-nums", speed !== 1 && "bg-accent text-accent-foreground hover:bg-accent/90")}
            >
              {speedLabel}
            </Button>
          </PopoverTrigger>
          <PopoverContent
            ref={speedContent}
            data-player-popover=""
            side="top"
            align="start"
            className="w-64 p-3.5"
            aria-label="Tốc độ xem"
            onOpenAutoFocus={(event) => {
              const checked = speedContent.current?.querySelector<HTMLInputElement>('input[type="radio"]:checked');
              if (checked) {
                event.preventDefault();
                checked.focus();
              }
            }}
            onPointerDown={() => {
              pickedSpeedByPointer.current = true;
            }}
            onKeyDown={(e) => {
              pickedSpeedByPointer.current = false;
              if (e.ctrlKey || e.metaKey) setSpeedOpen(false);
            }}
            onCloseAutoFocus={(event) => {
              if (focusPlayAfterClose.current) {
                focusPlayAfterClose.current = false;
                event.preventDefault();
                playButton.current?.focus();
              }
            }}
          >
            <SegmentedChoice
              label="Tốc độ xem"
              options={SPEED_OPTIONS}
              value={String(speed)}
              onChange={(value) => {
                onSpeed(Number(value) as Speed);
                if (pickedSpeedByPointer.current) {
                  pickedSpeedByPointer.current = false;
                  focusPlayAfterClose.current = true;
                  setSpeedOpen(false);
                }
              }}
            />
            <p className="text-muted-foreground mt-2 text-xs">Chỉ dùng để xem, không đổi tốc độ video xuất.</p>
          </PopoverContent>
        </Popover>

        {hasCover && (
          <Button
            variant="ghost"
            size="sm"
            disabled={coverDisabled}
            aria-pressed={!coverDisabled && coverHidden}
            aria-label={
              coverDisabled && coverDisabledReason
                ? `Ẩn vùng che (${coverDisabledReason})`
                : coverHidden
                  ? "Hiện vùng che phụ đề gốc"
                  : "Tạm ẩn vùng che phụ đề gốc"
            }
            title={
              coverDisabled && coverDisabledReason
                ? coverDisabledReason
                : coverHidden
                  ? "Hiện lại vùng che phụ đề gốc (video xuất vẫn có vùng che)"
                  : "Tạm ẩn vùng che để xem hình gốc (không đổi video xuất)"
            }
            className={cn("h-9 px-2.5 text-sm", !coverDisabled && coverHidden && "bg-accent text-accent-foreground hover:bg-accent/90")}
            onClick={onToggleCover}
          >
            {coverHidden ? <EyeSlashIcon className="size-4" /> : <EyeIcon className="size-4" />}
            <span>{coverHidden ? "Hiện vùng che" : "Ẩn vùng che"}</span>
          </Button>
        )}

        {hasDubbed && <SegmentedChoice className="ml-auto" label="Tiếng đang nghe" labelHidden options={HEARD} value={heard} onChange={onHeard} />}
      </div>
      {previewNote && <p className="text-muted-foreground text-xs">{previewNote}</p>}
    </div>
  );
}
