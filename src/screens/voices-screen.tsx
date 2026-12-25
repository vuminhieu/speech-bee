import { ArrowLeftIcon, PlusIcon } from "@phosphor-icons/react";
import { useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { CloneVoiceForm } from "@/components/clone-voice-form";
import { RenameDialog } from "@/components/rename-dialog";
import { TaskError } from "@/components/task-error";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import { VoiceFilters } from "@/components/voice-filters";
import { VoiceRow } from "@/components/voice-row";
import { useVoicePreview } from "@/hooks/use-voice-preview";
import type { Voices } from "@/hooks/use-voices";
import { deleteVoice, type Voice } from "@/lib/api";
import { errorMessage } from "@/lib/format";
import { stopPlayback } from "@/lib/playback";
import { dubbingVoice, findVoices, NO_FILTER, type VoiceFilter } from "@/lib/voice-list";

interface Props {
  active: boolean;
  voices: Voices;
  /** Id of the voice the user chose for new dubbings. */
  forDubbing: string | null;
  onUseForDubbing: (id: string) => void;
}

export function VoicesScreen({ active, voices, forDubbing, onUseForDubbing }: Props) {
  const { preview, toggle } = useVoicePreview();
  const [creating, setCreating] = useState(false);
  /** The button that opened the other page gets the focus back. */
  const [cameBack, setCameBack] = useState(false);
  const [filter, setFilter] = useState(NO_FILTER);
  const [deleting, setDeleting] = useState<Voice | null>(null);
  const [renaming, setRenaming] = useState<Voice | null>(null);

  const list = useRef<HTMLDivElement>(null);
  /** Read when a voice is finished, long after the button was pressed. */
  const stillCreating = useRef(creating);
  useEffect(() => void (stillCreating.current = creating), [creating]);

  const speaking = voices.selected;
  const dubbing = dubbingVoice(voices.voices, forDubbing, speaking);
  const found = findVoices(voices.voices, filter);
  const groups = [
    { label: "Của tôi", voices: found.filter((voice) => voice.custom) },
    { label: "Có sẵn", voices: found.filter((voice) => !voice.custom) },
  ].filter((group) => group.voices.length > 0);
  const hiddenFound = filter.scope === "all" ? findVoices(voices.voices, { ...filter, scope: "hidden" }).length : 0;
  const isFiltered = filter.search.trim() !== "" || filter.region !== null || filter.gender !== null || filter.style !== null;

  const show = (create: boolean) => {
    // The page that goes away offers no way to stop its sound.
    stopPlayback();
    setCreating(create);
    setCameBack(!create);
  };

  const remove = async (voice: Voice) => {
    try {
      await deleteVoice(voice.id);
      toast.success(`Đã xóa “${voice.name}”`);
      await voices.reload();
      leaveRow(voice);
    } catch (e) {
      toast.error(errorMessage(e));
    }
  };

  /** For the keyboard: when the row of this voice goes away, the next one gets the focus. */
  const leaveRow = (voice: Voice) => {
    const index = found.indexOf(voice);
    const next = found[index + 1] ?? found[index - 1];
    requestAnimationFrame(() => {
      if (document.activeElement !== document.body) return;
      const button = next && list.current?.querySelector<HTMLElement>(`[data-voice="${next.id}"] [aria-haspopup]`);
      (button || list.current)?.focus({ preventScroll: true });
    });
  };

  const favor = async (voice: Voice, favorite: boolean) => {
    if (await voices.mark(voice.id, { favorite })) leaveRow(voice);
  };

  const changeFilter = (next: VoiceFilter) => {
    setFilter(next);
    // The button for it goes away.
    list.current?.focus({ preventScroll: true });
  };

  const hide = async (voice: Voice, hidden: boolean) => {
    if (!(await voices.mark(voice.id, { hidden }))) return;
    leaveRow(voice);
    if (!hidden) return void toast.success(`“${voice.name}” đã có lại trong danh sách chọn`);
    const inUse = voice.id === speaking?.id || voice.id === dubbing?.id;
    toast(`Đã ẩn “${voice.name}”`, {
      description: inUse ? "Giọng này đang được dùng nên vẫn còn ở nơi đang chọn nó." : undefined,
      duration: 8000,
      action: { label: "Hoàn tác", onClick: () => void voices.mark(voice.id, { hidden: false }) },
    });
  };

  const empty =
    isFiltered || filter.scope === "all"
      ? "Không có giọng nào khớp."
      : {
          own: "Chưa có giọng nào của bạn. Bấm “Tạo giọng” để tạo từ một đoạn ghi âm.",
          favorite: "Bấm ngôi sao ở một giọng để giọng đó luôn đứng đầu khi chọn giọng.",
          hidden: "Chưa ẩn giọng nào. Giọng bị ẩn sẽ không còn trong danh sách chọn giọng.",
        }[filter.scope];

  return (
    <div className="h-full">
      <section aria-label="Tạo giọng từ mẫu" className="h-full overflow-y-auto p-7" hidden={!creating}>
        {creating && (
          <Button autoFocus variant="ghost" className="mb-3 -ml-3" onClick={() => show(false)}>
            <ArrowLeftIcon /> Quản lý giọng
          </Button>
        )}
        <h1 className="mb-1 text-2xl">Tạo giọng từ mẫu</h1>
        <p className="text-muted-foreground mb-5 max-w-[60ch]">Dùng một đoạn ghi âm rõ lời, chỉ có một người nói và ít tiếng ồn.</p>
        {/* Stays mounted, so that looking at the list loses nothing that was chosen here. */}
        <CloneVoiceForm
          active={active && creating}
          onCreated={async (voice) => {
            await voices.reload();
            voices.select(voice.id);
            // The user may have gone back to the list, or listen to something on another screen.
            if (!stillCreating.current) return;
            setFilter(NO_FILTER);
            setCreating(false);
            setCameBack(true);
          }}
        />
      </section>

      <div className="flex h-full flex-col" hidden={creating}>
        <header className="max-w-5xl px-7 pt-7 pb-4">
          <div className="mb-4 flex items-start gap-4">
            <div className="mr-auto min-w-0">
              <h1 className="mb-1 text-2xl">Quản lý giọng</h1>
              <p className="text-muted-foreground">
                Đọc văn bản bằng <span className="text-foreground font-medium">{speaking?.name ?? "…"}</span>, lồng tiếng bằng{" "}
                <span className="text-foreground font-medium">{dubbing?.name ?? "…"}</span>
              </p>
            </div>
            {!creating && (
              <Button autoFocus={cameBack} size="lg" onClick={() => show(true)}>
                <PlusIcon /> Tạo giọng
              </Button>
            )}
          </div>
          <VoiceFilters voices={voices.voices} filter={filter} onChange={setFilter} />
        </header>

        <div ref={list} tabIndex={-1} className="min-h-0 flex-1 overflow-y-auto px-7 pb-7 outline-none">
          {voices.error && <TaskError message={voices.error} onRetry={() => void voices.reload()} />}
          {voices.loading && voices.voices.length === 0 && <p className="text-muted-foreground">Đang mở bộ đọc…</p>}
          {groups.map((group) => (
            <section key={group.label} aria-label={group.label} className="mb-6 max-w-[calc(64rem-3.5rem)]">
              <h2 className="mb-1 flex items-baseline gap-2 text-lg">
                {group.label} <span className="text-muted-foreground font-sans text-xs font-normal tabular-nums">{group.voices.length} giọng</span>
              </h2>
              <ul>
                {group.voices.map((voice) => (
                  <VoiceRow
                    key={voice.id}
                    voice={voice}
                    forSpeech={voice.id === speaking?.id}
                    forDubbing={voice.id === dubbing?.id}
                    preview={preview}
                    onPreview={(id, playing) => void toggle(id, playing)}
                    onUseForSpeech={() => voices.select(voice.id)}
                    onUseForDubbing={() => onUseForDubbing(voice.id)}
                    onFavorite={(favorite) => void favor(voice, favorite)}
                    onHide={(hidden) => void hide(voice, hidden)}
                    onRename={() => setRenaming(voice)}
                    onDelete={() => setDeleting(voice)}
                  />
                ))}
              </ul>
            </section>
          ))}
          {voices.voices.length > 0 && found.length === 0 && (
            <div className="flex flex-col items-start gap-3 rounded-xl border border-dashed p-4">
              <p className="text-muted-foreground text-sm">{empty}</p>
              {isFiltered && (
                <Button variant="outline" onClick={() => changeFilter({ ...NO_FILTER, scope: filter.scope })}>
                  Bỏ bộ lọc
                </Button>
              )}
            </div>
          )}
          {hiddenFound > 0 && (
            <p className="text-muted-foreground mt-3 text-sm">
              {hiddenFound} giọng đã ẩn{isFiltered && " cũng khớp"}.{" "}
              <button
                type="button"
                className="text-foreground focus-visible:ring-ring/50 cursor-pointer rounded-sm underline underline-offset-4 outline-none focus-visible:ring-3"
                onClick={() => changeFilter({ ...filter, scope: "hidden" })}
              >
                Xem giọng đã ẩn
              </button>
            </p>
          )}
        </div>
      </div>

      {renaming && (
        <RenameDialog
          title="Đổi tên giọng"
          name={renaming.name}
          usual={renaming.custom ? undefined : (renaming.originalName ?? renaming.name)}
          onClose={() => setRenaming(null)}
          onRename={(name) => void voices.rename(renaming, name)}
        />
      )}
      <AlertDialog open={deleting !== null} onOpenChange={(open) => !open && setDeleting(null)}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Xóa “{deleting?.name}”?</AlertDialogTitle>
            <AlertDialogDescription>
              Muốn dùng lại, bạn sẽ phải tạo từ tệp ghi âm. Các tệp âm thanh đã lưu không bị ảnh hưởng.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Giữ lại</AlertDialogCancel>
            <AlertDialogAction variant="destructive" onClick={() => deleting && void remove(deleting)}>
              Xóa giọng
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}
