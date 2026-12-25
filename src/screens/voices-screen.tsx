import { PlusIcon } from "@phosphor-icons/react";
import { useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { CloneVoiceForm } from "@/components/clone-voice-form";
import { RenameDialog } from "@/components/rename-dialog";
import { SplitView } from "@/components/split-view";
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
import { type VoiceActions, VoiceCard } from "@/components/voice-card";
import { VoiceDetails } from "@/components/voice-details";
import { VoiceFilters } from "@/components/voice-filters";
import { useGoHome } from "@/hooks/use-go-home";
import { useVoicePreview } from "@/hooks/use-voice-preview";
import type { Voices } from "@/hooks/use-voices";
import { deleteVoice, type Voice } from "@/lib/api";
import { errorMessage } from "@/lib/format";
import { stopPlayback } from "@/lib/playback";
import { dubbingVoice, findVoices, neighbour, NO_FILTER, shownVoice, type VoiceFilter } from "@/lib/voice-list";

interface Props {
  active: boolean;
  /** See `useGoHome`. */
  homePresses: number;
  voices: Voices;
  /** Id of the voice the user chose for new dubbings. */
  forDubbing: string | null;
  onUseForDubbing: (id: string) => void;
}

export function VoicesScreen({ active, homePresses, voices, forDubbing, onUseForDubbing }: Props) {
  const { preview, toggle } = useVoicePreview();
  const [creating, setCreating] = useState(false);
  /** The button that opened the other page gets the focus back. */
  const [cameBack, setCameBack] = useState(false);
  const [filter, setFilter] = useState(NO_FILTER);
  const [viewedId, setViewedId] = useState<string | null>(null);
  const [deleting, setDeleting] = useState<Voice | null>(null);
  const [renaming, setRenaming] = useState<Voice | null>(null);

  const list = useRef<HTMLDivElement>(null);
  /** Read when a voice is finished, long after the button was pressed. */
  const stillCreating = useRef(creating);
  useEffect(() => void (stillCreating.current = creating), [creating]);

  const speaking = voices.selected;
  const dubbing = dubbingVoice(voices.voices, forDubbing, speaking);
  const found = findVoices(voices.voices, filter);
  const viewed = shownVoice(found, viewedId, speaking?.id);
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

  useGoHome(homePresses, () => {
    if (!creating) return;
    stopPlayback();
    // The focus stays in the sidebar.
    setCreating(false);
  });

  const remove = async (voice: Voice) => {
    try {
      await deleteVoice(voice.id);
      toast.success(`Đã xóa “${voice.name}”`);
      await voices.reload();
      leaveCard(voice);
    } catch (e) {
      toast.error(errorMessage(e));
    }
  };

  /** When a voice goes away, the next one takes its place in the details and for the keyboard. */
  const leaveCard = (voice: Voice) => {
    const next = neighbour(found, voice.id);
    // The user may look at another one by now.
    setViewedId((now) => ((now ?? viewed?.id) === voice.id ? (next?.id ?? null) : now));
    requestAnimationFrame(() => {
      if (document.activeElement !== document.body) return;
      const card = next && list.current?.querySelector<HTMLElement>(`[data-voice="${next.id}"] [data-view]`);
      (card || list.current)?.focus({ preventScroll: true });
    });
  };

  const favor = async (voice: Voice, favorite: boolean) => {
    if ((await voices.mark(voice.id, { favorite })) && !favorite && filter.scope === "favorite") leaveCard(voice);
  };

  const changeFilter = (next: VoiceFilter) => {
    setFilter(next);
    // The button for it goes away.
    list.current?.focus({ preventScroll: true });
  };

  const hide = async (voice: Voice, hidden: boolean) => {
    if (!(await voices.mark(voice.id, { hidden }))) return;
    leaveCard(voice);
    if (!hidden) return void toast.success(`“${voice.name}” đã có lại trong danh sách chọn`);
    const inUse = voice.id === speaking?.id || voice.id === dubbing?.id;
    toast(`Đã ẩn “${voice.name}”`, {
      description: inUse ? "Giọng này đang được dùng nên vẫn còn ở nơi đang chọn nó." : undefined,
      duration: 8000,
      action: { label: "Hoàn tác", onClick: () => void voices.mark(voice.id, { hidden: false }) },
    });
  };

  const actions: VoiceActions = {
    useForSpeech: (voice) => voices.select(voice.id),
    useForDubbing: (voice) => onUseForDubbing(voice.id),
    favor: (voice, favorite) => void favor(voice, favorite),
    hide: (voice, hidden) => void hide(voice, hidden),
    rename: setRenaming,
    remove: setDeleting,
  };
  /** The same for the card and the details of a voice, so that both show one sound. */
  const shared = (voice: Voice) => ({
    voice,
    forSpeech: voice.id === speaking?.id,
    forDubbing: voice.id === dubbing?.id,
    preview,
    onPreview: (id: string, playing: boolean) => void toggle(id, playing),
    actions,
  });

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
      <section aria-label="Tạo giọng từ mẫu" className="animate-scene-enter h-full" hidden={!creating}>
        {/* Stays mounted, so that looking at the list loses nothing that was chosen here. */}
        <CloneVoiceForm
          active={active && creating}
          onBack={creating ? () => show(false) : undefined}
          onCreated={async (voice) => {
            await voices.reload();
            voices.select(voice.id);
            // The user may have gone back to the list, or listen to something on another screen.
            if (!stillCreating.current) return;
            setViewedId(voice.id);
            setFilter(NO_FILTER);
            setCreating(false);
            setCameBack(true);
          }}
        />
      </section>

      <div className="animate-scene-enter h-full" hidden={creating}>
        <SplitView
          id="voices"
          label="Giọng đang xem"
          narrow="hide"
          side={
            viewed ? (
              <VoiceDetails key={viewed.id} {...shared(viewed)} />
            ) : (
              <p className="text-muted-foreground p-7 text-sm">Chọn một giọng để nghe thử, đặt làm giọng đọc hoặc đổi tên.</p>
            )
          }
        >
          <div className="flex h-full flex-col">
            <header className="px-7 pt-7 pb-4">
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
                <section key={group.label} aria-label={group.label} className="mb-6">
                  <h2 className="mb-2 flex items-baseline gap-2 text-lg">
                    {group.label} <span className="text-muted-foreground font-sans text-xs font-normal tabular-nums">{group.voices.length} giọng</span>
                  </h2>
                  <ul className="grid grid-cols-[repeat(auto-fill,minmax(19rem,1fr))] gap-2">
                    {group.voices.map((voice) => (
                      <VoiceCard key={voice.id} {...shared(voice)} viewed={voice.id === viewed?.id} onView={() => setViewedId(voice.id)} />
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
        </SplitView>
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
