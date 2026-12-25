import { PencilSimpleIcon, TrashIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { toast } from "sonner";
import { CloneVoiceForm } from "@/components/clone-voice-form";
import { RenameDialog } from "@/components/rename-dialog";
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
import { VoicePreviewButton } from "@/components/voice-preview-button";
import { useVoicePreview } from "@/hooks/use-voice-preview";
import type { Voices } from "@/hooks/use-voices";
import { deleteVoice, renameVoice, type Voice } from "@/lib/api";
import { errorMessage } from "@/lib/format";

interface Props {
  active: boolean;
  voices: Voices;
}

export function VoicesScreen({ active, voices }: Props) {
  const { preview, toggle } = useVoicePreview();
  const [deleting, setDeleting] = useState<Voice | null>(null);
  const [renaming, setRenaming] = useState<Voice | null>(null);
  const own = voices.voices.filter((v) => v.custom);

  const remove = async (voice: Voice) => {
    try {
      await deleteVoice(voice.id);
      toast.success(`Đã xóa “${voice.name}”`);
      await voices.reload();
    } catch (e) {
      toast.error(errorMessage(e));
    }
  };

  const rename = async (voice: Voice, name: string) => {
    try {
      await renameVoice(voice.id, name);
      await voices.reload();
    } catch (e) {
      toast.error(errorMessage(e));
    }
  };

  return (
    <div className="grid h-full grid-cols-[minmax(0,1fr)_20rem]">
      <section className="min-h-0 overflow-y-auto p-7">
        <h1 className="mb-1 text-2xl">Tạo giọng từ mẫu</h1>
        <p className="text-muted-foreground mb-5 max-w-[60ch]">
          Dùng một đoạn ghi âm rõ lời, chỉ có một người nói và ít tiếng ồn.
        </p>
        <CloneVoiceForm
          active={active}
          onCreated={async (voice) => {
            await voices.reload();
            voices.select(voice.id);
          }}
        />
      </section>

      <section className="bg-background/35 min-h-0 overflow-y-auto border-l p-5 pt-7">
        <div className="mb-4 flex items-baseline justify-between">
          <h2 className="text-lg">Giọng của tôi</h2>
          {own.length > 0 && <span className="text-muted-foreground text-xs tabular-nums">{own.length} giọng</span>}
        </div>
        {own.length === 0 && (
          <p className="text-muted-foreground rounded-xl border border-dashed p-4 text-sm">
            Giọng bạn tạo sẽ nằm ở đây và trong bảng chọn giọng khi đọc văn bản.
          </p>
        )}
        <ul className="grid gap-2">
          {own.map((voice) => (
            <li
              key={voice.id}
              className="bg-surface-elevated studio-surface flex items-center gap-1 rounded-xl border px-3 py-2 transition-colors duration-150"
            >
              <span className="hexagon mr-2 h-7.5 w-6.5 shrink-0 bg-(--region-own)" aria-hidden />
              <span className="mr-auto min-w-0 truncate font-medium" title={voice.name}>
                {voice.name}
              </span>
              <VoicePreviewButton compact voice={voice} preview={preview} onToggle={(id, playing) => void toggle(id, playing)} />
              <Button variant="ghost" size="icon" aria-label={`Đổi tên ${voice.name}`} title="Đổi tên" onClick={() => setRenaming(voice)}>
                <PencilSimpleIcon />
              </Button>
              <Button variant="ghost" size="icon" aria-label={`Xóa ${voice.name}`} onClick={() => setDeleting(voice)}>
                <TrashIcon />
              </Button>
            </li>
          ))}
        </ul>
      </section>

      {renaming && (
        <RenameDialog title="Đổi tên giọng" name={renaming.name} onClose={() => setRenaming(null)} onRename={(name) => void rename(renaming, name)} />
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
