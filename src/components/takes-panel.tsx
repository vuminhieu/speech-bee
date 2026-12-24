import { ListIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useRef, useState } from "react";
import { toast } from "sonner";
import { type Take, TakeList, takeSettings } from "@/components/take-list";
import { Button } from "@/components/ui/button";
import { Waveform } from "@/components/waveform";
import { exportAudio } from "@/lib/api";
import { errorMessage, excerpt, speechFileName } from "@/lib/format";

interface Props {
  /** Newest first. */
  takes: Take[];
  setTakes: (update: (previous: Take[]) => Take[]) => void;
  openPath: string | null;
  setOpenPath: (path: string | null) => void;
  currentText: string;
  onReuseText: (text: string) => void;
  /** Leaves the room to the text; the player stays. */
  listHidden: boolean;
  onShowList: () => void;
  active: boolean;
}

/** The list of readings, with one player that stays in place below it. */
export function TakesPanel({ takes, setTakes, openPath, setOpenPath, currentText, onReuseText, listHidden, onShowList, active }: Props) {
  const [playing, setPlaying] = useState(false);
  const playToggle = useRef<() => void>(() => {});
  const open = takes.find((take) => take.clip.path === openPath);

  const toggle = (take: Take) => {
    if (take.clip.path === openPath) playToggle.current();
    else setOpenPath(take.clip.path);
  };

  const save = async (take: Take) => {
    try {
      const fileName = speechFileName(take.voiceName, take.text, take.createdAt);
      if (await exportAudio(take.clip, fileName)) toast.success("Đã lưu tệp âm thanh");
    } catch (e) {
      toast.error(errorMessage(e));
    }
  };

  const remove = (take: Take) => {
    if (take.clip.path === openPath) setOpenPath(null);
    setTakes((previous) => previous.filter((other) => other !== take));
    // The audio stays in the cache until the next start, so undo only has to list it again.
    const undo = () =>
      setTakes((previous) => [...previous, take].sort((a, b) => b.createdAt.getTime() - a.createdAt.getTime()));
    toast(`Đã xóa bản đọc “${takeSettings(take)}”`, { action: { label: "Hoàn tác", onClick: undo } });
  };

  return (
    <section
      aria-label="Các bản đã đọc"
      className={cn("mt-4 flex min-h-0 flex-col short:mt-2", takes.length > 0 && !listHidden ? "flex-[4_1_0] short:flex-[5_1_0]" : "shrink-0")}
    >
      <div className="mb-2 flex items-baseline justify-between gap-3">
        <h2 className="text-base">
          Các bản đã đọc {takes.length > 0 && <span className="text-muted-foreground font-normal">({takes.length})</span>}
        </h2>
        {takes.length > 0 && listHidden && (
          <Button variant="ghost" size="sm" onClick={onShowList}>
            <ListIcon /> Hiện danh sách
          </Button>
        )}
        {takes.length > 0 && !listHidden && <span className="text-muted-foreground text-[0.8125rem]">Mất khi đóng ứng dụng</span>}
      </div>
      {takes.length === 0 ? (
        <p className="text-muted-foreground text-sm">Bản đọc sẽ hiện ở đây. Đọc cùng một câu bằng nhiều giọng để so sánh.</p>
      ) : listHidden ? null : (
        <TakeList
          takes={takes}
          openPath={openPath}
          playing={playing}
          currentText={currentText}
          onToggle={toggle}
          onSave={(take) => void save(take)}
          onRemove={remove}
          onReuseText={onReuseText}
        />
      )}
      {open && (
        <div className="bg-background mt-2 shrink-0 rounded-xl px-4 py-2.5 short:mt-1 short:py-1.5">
          <p className="mb-1 truncate text-sm short:hidden" title={excerpt(open.text)}>
            <span className="font-medium">{takeSettings(open)}</span> <span className="text-muted-foreground">{excerpt(open.text)}</span>
          </p>
          <Waveform
            key={open.clip.path}
            clip={open.clip}
            height={40}
            autoPlay={active}
            playToggle={playToggle}
            onPlayingChange={setPlaying}
          />
        </div>
      )}
    </section>
  );
}
