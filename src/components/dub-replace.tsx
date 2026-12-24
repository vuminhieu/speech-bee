import { useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { replaceAll } from "@/lib/dub-lines";
import type { DubLine, LineChange } from "@/lib/dubbing-api";

interface Props {
  lines: DubLine[];
  /** Works on the newest lines, also when a change to one is still being saved. */
  onReplace: (changesFor: (lines: DubLine[]) => LineChange[]) => Promise<boolean>;
}

/** Corrects a name in the whole video at once. */
export function DubReplace({ lines, onReplace }: Props) {
  const [find, setFind] = useState("");
  const [replacement, setReplacement] = useState("");
  const [matchCase, setMatchCase] = useState(true);
  const { changes, count } = replaceAll(lines, find, replacement, matchCase);

  const replace = async () => {
    if (await onReplace((newest) => replaceAll(newest, find, replacement, matchCase).changes)) toast.success(`Đã thay ${count} chỗ`);
  };

  return (
    <form
      className="flex flex-wrap items-center gap-2 pb-3 [&_input[data-slot=input]]:min-w-24 [&_input[data-slot=input]]:flex-1"
      onSubmit={(e) => {
        e.preventDefault();
        if (changes.length) void replace();
      }}
    >
      <Input autoFocus aria-label="Tìm trong lời Việt" placeholder="Tìm" value={find} onChange={(e) => setFind(e.target.value)} />
      <Input aria-label="Thay bằng" placeholder="Thay bằng" value={replacement} onChange={(e) => setReplacement(e.target.value)} />
      <label className="flex shrink-0 items-center gap-2 text-sm">
        <Checkbox checked={matchCase} onCheckedChange={(checked) => setMatchCase(checked === true)} />
        Phân biệt hoa thường
      </label>
      <Button type="submit" variant="outline" disabled={!changes.length}>
        {find ? `Thay ${count} chỗ` : "Thay"}
      </Button>
    </form>
  );
}
