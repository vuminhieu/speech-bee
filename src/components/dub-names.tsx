import { PlusIcon, XIcon } from "@phosphor-icons/react";
import { Button } from "@/components/ui/button";
import type { VideoName } from "@/lib/dubbing-api";

const CELL = "placeholder:text-muted-foreground focus-visible:ring-ring/50 h-9 w-full min-w-0 rounded-md bg-transparent px-2.5 text-sm outline-none focus-visible:ring-3";

/** How the names in a video are written, and what the recogniser makes of them. */
export function DubNames({ names, onChange }: { names: VideoName[]; onChange: (names: VideoName[]) => void }) {
  const change = (index: number, part: Partial<VideoName>) => onChange(names.map((name, i) => (i === index ? { ...name, ...part } : name)));
  return (
    <fieldset>
      <legend className="mb-1.5 text-sm font-medium">Tên riêng trong video</legend>
      <div className="overflow-hidden rounded-lg border">
        {names.length > 0 && (
          <div aria-hidden className="text-muted-foreground grid grid-cols-[1fr_1fr_2rem] border-b px-2.5 py-1.5 text-[0.8125rem]">
            <span>Tên đúng</span>
            <span className="pl-2.5">Hay bị nghe thành</span>
          </div>
        )}
        {names.map((name, index) => (
          <div key={index} className="grid grid-cols-[1fr_1fr_2rem] items-center border-b">
            <input
              // Added just now by the button below.
              autoFocus={!name.name && !name.heard}
              aria-label={`Tên đúng ${index + 1}`}
              className={CELL}
              placeholder="Dyle"
              value={name.name}
              onChange={(e) => change(index, { name: e.target.value })}
            />
            <input
              aria-label={`${name.name || `Tên ${index + 1}`} hay bị nghe thành`}
              className={CELL}
              placeholder="Dial, Dahl"
              value={name.heard}
              onChange={(e) => change(index, { heard: e.target.value })}
            />
            <Button variant="ghost" size="icon-sm" aria-label={`Bỏ tên ${name.name || index + 1}`} onClick={() => onChange(names.filter((_, i) => i !== index))}>
              <XIcon />
            </Button>
          </div>
        ))}
        <Button variant="ghost" className="w-full justify-start rounded-none" onClick={() => onChange([...names, { name: "", heard: "" }])}>
          <PlusIcon /> Thêm tên
        </Button>
      </div>
      <p className="text-muted-foreground mt-1.5 text-sm">Máy hay nghe một tên thành nhiều kiểu. Ghi các kiểu đó, cách nhau bằng dấu phẩy.</p>
    </fieldset>
  );
}
