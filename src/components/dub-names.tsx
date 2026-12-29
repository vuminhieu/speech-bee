import { PlusIcon, XIcon } from "@phosphor-icons/react";
import { Button } from "@/components/ui/button";
import type { DubbingLanguage, VideoName } from "@/lib/dubbing-api";

const CELL = "placeholder:text-muted-foreground focus-visible:ring-ring/50 h-9 w-full min-w-0 rounded-md bg-transparent px-2.5 text-sm outline-none focus-visible:ring-3";

const TEXTS: Record<DubbingLanguage, { name: string; heard: string; exampleName: string; exampleHeard: string; hint: string }> = {
  english: {
    name: "Tên đúng",
    heard: "Hay bị nghe thành",
    exampleName: "Dyle",
    exampleHeard: "Dial, Dahl",
    hint: "Máy hay nghe một tên thành nhiều kiểu. Ghi các kiểu đó, cách nhau bằng dấu phẩy.",
  },
  japanese: {
    name: "Tên trong bản dịch",
    heard: "Tên tiếng Nhật",
    exampleName: "Haibara",
    exampleHeard: "灰原",
    hint: "Ghi tên người bằng chữ Nhật để máy dịch thống nhất cả phim. Ghi sau khi đã dịch thì chọn dịch lại trong Tùy chọn. Muốn giữ chữ senpai thì ghi senpai và 先輩.",
  },
  chinese: {
    name: "Tên Việt",
    heard: "Tên tiếng Trung",
    exampleName: "Lâm Hiểu Vũ",
    exampleHeard: "林晓雨",
    hint: "Ghi tên người và từ chuyên môn bằng chữ Hán để máy nghe và dịch đúng. Ghi trước khi bắt đầu thì tốt nhất; ghi sau thì dùng nút nghe lại trong Tùy chọn.",
  },
};

interface Props {
  language: DubbingLanguage;
  names: VideoName[];
  onChange: (names: VideoName[]) => void;
}

/** How the names in a video are written, and what the recogniser makes of them or how they are written in Chinese or Japanese. */
export function DubNames({ language, names, onChange }: Props) {
  const texts = TEXTS[language];
  const change = (index: number, part: Partial<VideoName>) => onChange(names.map((name, i) => (i === index ? { ...name, ...part } : name)));
  return (
    <fieldset>
      <legend className="mb-1.5 text-sm font-medium">Tên riêng trong video</legend>
      <div className="overflow-hidden rounded-lg border">
        {names.length > 0 && (
          <div aria-hidden className="text-muted-foreground grid grid-cols-[1fr_1fr_2rem] border-b px-2.5 py-1.5 text-[0.8125rem]">
            <span>{texts.name}</span>
            <span className="pl-2.5">{texts.heard}</span>
          </div>
        )}
        {names.map((name, index) => (
          <div key={index} className="grid grid-cols-[1fr_1fr_2rem] items-center border-b">
            <input
              // Added just now by the button below.
              autoFocus={!name.name && !name.heard}
              aria-label={`${texts.name} ${index + 1}`}
              className={CELL}
              placeholder={texts.exampleName}
              value={name.name}
              onChange={(e) => change(index, { name: e.target.value })}
            />
            <input
              aria-label={`${name.name || `Tên ${index + 1}`}: ${texts.heard.toLowerCase()}`}
              className={CELL}
              placeholder={texts.exampleHeard}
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
      <p className="text-muted-foreground mt-1.5 text-sm">{texts.hint}</p>
    </fieldset>
  );
}
