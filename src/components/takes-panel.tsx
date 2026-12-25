import { ListIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { RenameDialog } from "@/components/rename-dialog";
import { TakeList } from "@/components/take-list";
import { Button } from "@/components/ui/button";
import { Waveform } from "@/components/waveform";
import { type Readings, type Take, takeSettings } from "@/hooks/use-readings";
import { type Clip, exportAudio } from "@/lib/api";
import { errorMessage, safeFileName, speechFileName } from "@/lib/format";

interface Props {
  readings: Readings;
  openId: string | null;
  setOpenId: (id: string | null) => void;
  currentText: string;
  onReuseText: (text: string) => void;
  /** Leaves the room to the text; the player stays. */
  listHidden: boolean;
  onShowList: () => void;
  active: boolean;
}

/** The list of readings, with one player that stays in place below it. */
export function TakesPanel({ readings, openId, setOpenId, currentText, onReuseText, listHidden, onShowList, active }: Props) {
  const [playing, setPlaying] = useState(false);
  const playToggle = useRef<() => void>(() => {});
  const [clip, setClip] = useState<(Clip & { id: string }) | null>(null);
  const [renaming, setRenaming] = useState<Take | null>(null);
  const { takes, total, notice, details } = readings;
  const open = takes.find((take) => take.id === openId && take.hasSound);
  const { id, path, seconds } = open ?? {};

  useEffect(() => {
    if (id === undefined || path === undefined || seconds === undefined) return;
    let left = false;
    details(id).then(
      ({ peaks }) => !left && setClip({ id, path, seconds, peaks }),
      (e) => !left && toast.error(errorMessage(e)),
    );
    return () => {
      left = true;
    };
  }, [id, path, seconds, details]);

  const toggle = (take: Take) => {
    if (take.id === openId) playToggle.current();
    else setOpenId(take.id);
  };

  const save = async (take: Take) => {
    try {
      const fileName = take.name ? `${safeFileName(take.name)}.wav` : speechFileName(take.voiceName, take.excerpt, new Date(take.createdAt));
      if (await exportAudio(take, fileName)) toast.success("Đã lưu tệp âm thanh");
    } catch (e) {
      toast.error(errorMessage(e));
    }
  };

  const remove = (take: Take) => {
    if (take.id === openId) setOpenId(null);
    readings.remove(take);
  };

  const reuse = async (take: Take) => {
    try {
      onReuseText((await details(take.id)).text);
    } catch (e) {
      toast.error(errorMessage(e));
    }
  };

  return (
    <section
      aria-label="Các bản đã đọc"
      className={cn("mt-4 flex min-h-0 flex-col short:mt-2", takes.length > 0 && !listHidden ? "flex-[4_1_0] short:flex-[5_1_0]" : "shrink-0")}
    >
      <div className="mb-2 flex items-baseline justify-between gap-3">
        <h2 className="text-base">
          Các bản đã đọc {takes.length > 0 && <span className="text-muted-foreground font-normal">({total.toLocaleString("vi-VN")})</span>}
        </h2>
        {takes.length > 0 && listHidden && (
          <Button variant="ghost" size="sm" onClick={onShowList}>
            <ListIcon /> Hiện danh sách
          </Button>
        )}
      </div>
      {notice && <p className="text-destructive mb-2 text-sm">{notice}</p>}
      {takes.length === 0 ? (
        <p className="text-muted-foreground text-sm">Bản đọc sẽ hiện ở đây. Đọc cùng một câu bằng nhiều giọng để so sánh.</p>
      ) : listHidden ? null : (
        <TakeList
          takes={takes}
          onShowMore={total > takes.length ? readings.showMore : undefined}
          openId={openId}
          playing={playing}
          currentText={currentText}
          onToggle={toggle}
          onSave={(take) => void save(take)}
          onRemove={remove}
          onRename={setRenaming}
          onReuseText={(take) => void reuse(take)}
        />
      )}
      {renaming && (
        <RenameDialog
          title="Đổi tên bản đọc"
          name={renaming.name ?? ""}
          usual={renaming.voiceName}
          onClose={() => setRenaming(null)}
          onRename={(name) => void readings.rename(renaming, name)}
        />
      )}
      {open && (
        <div className="bg-surface-elevated studio-elevated mt-2.5 shrink-0 rounded-2xl border px-4 py-3 short:mt-1.5 short:py-2">
          <p className="mb-1.5 truncate text-sm short:hidden" title={open.excerpt}>
            <span className="font-medium">{open.name ?? takeSettings(open)}</span>{" "}
            <span className="text-muted-foreground">· {open.excerpt}</span>
          </p>
          <div className="min-h-11">
            {clip?.id === open.id && (
              <Waveform key={clip.id} clip={clip} height={40} autoPlay={active} playToggle={playToggle} onPlayingChange={setPlaying} />
            )}
          </div>
        </div>
      )}
    </section>
  );
}
