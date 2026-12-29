import { TrashIcon } from "@phosphor-icons/react";
import { DubAddress } from "@/components/dub-address-dialog";
import { DubVoiceSelect } from "@/components/dub-voice-select";
import { Button } from "@/components/ui/button";
import type { Voice } from "@/lib/api";
import type { DubLine, LineChange } from "@/lib/dubbing-api";

interface Props {
  lines: DubLine[];
  picked: ReadonlySet<number>;
  /** How many of them the list does not show at the moment. */
  hidden: number;
  readAloud: boolean;
  voices: Voice[];
  /** Id of the voice of the video. */
  usualVoice: string;
  onReplace: (changesFor: (lines: DubLine[]) => LineChange[]) => Promise<boolean>;
  /** Null for the voice of the video. */
  onVoice: (voice: string | null) => void;
  onRemove: () => void;
  onClose: () => void;
}

const count = (number: number) => number.toLocaleString("vi-VN");

/** The voice all of them have, or null. */
function sameVoice(picked: ReadonlySet<number>, lines: DubLine[]): string | null {
  const [first, ...others] = [...picked].map((index) => lines[index]?.voice ?? null);
  return others.every((voice) => voice === first) ? (first ?? null) : null;
}

/** What can be done with several lines at once. */
export function DubPickBar({ lines, picked, hidden, readAloud, voices, usualVoice, onReplace, onVoice, onRemove, onClose }: Props) {
  const isAll = picked.size === lines.length;
  return (
    <div className="bg-accent/50 mb-2 flex flex-wrap items-center gap-2 rounded-lg px-3 py-2 text-sm">
      <p className="mr-auto tabular-nums" role="status">
        {picked.size === 0
          ? "Đánh dấu các câu cần xóa, hoặc các câu của một nhân vật. Giữ Shift để chọn cả đoạn."
          : `Đã chọn ${count(picked.size)} câu${hidden > 0 ? `, ${count(hidden)} câu đang bị bộ lọc ẩn` : ""}.${isAll ? " Muốn xóa thì phải chừa lại ít nhất một câu." : ""}`}
      </p>
      {picked.size > 0 && (
        <>
          <Button variant="outline" size="sm" disabled={isAll} onClick={onRemove}>
            <TrashIcon /> Xóa {count(picked.size)} câu
          </Button>
          <DubAddress lines={lines} picked={picked} onReplace={onReplace} />
        </>
      )}
      {picked.size > 0 && readAloud && (
        <DubVoiceSelect
          // Starts over for every choice, so that the same voice can be given twice.
          key={[...picked].join()}
          label="Giọng cho các câu đã chọn"
          className="w-56"
          voices={voices}
          usual={usualVoice}
          value={sameVoice(picked, lines)}
          onChange={onVoice}
        />
      )}
      <Button variant="ghost" size="sm" onClick={onClose}>
        Xong
      </Button>
    </div>
  );
}
