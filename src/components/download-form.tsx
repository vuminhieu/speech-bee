import { DownloadSimpleIcon, FolderOpenIcon, SpinnerIcon } from "@phosphor-icons/react";
import { type FormEvent, useState } from "react";
import { TaskError } from "@/components/task-error";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import type { AddedLinks } from "@/lib/download-api";

interface Props {
  folder: string;
  onAdd: (text: string) => Promise<AddedLinks["refused"] | null>;
  onChooseFolder: () => void;
}

export function DownloadForm({ folder, onAdd, onChooseFolder }: Props) {
  const [text, setText] = useState("");
  const [refused, setRefused] = useState<AddedLinks["refused"]>([]);
  const [adding, setAdding] = useState(false);

  const submit = async (event?: FormEvent) => {
    event?.preventDefault();
    if (adding || !text.trim()) return;
    setAdding(true);
    const left = await onAdd(text);
    setAdding(false);
    if (left === null) return;
    // What could not be used stays, to be corrected.
    setRefused(left);
    setText(left.map(({ link }) => link).join("\n"));
  };

  return (
    <form onSubmit={(event) => void submit(event)} className="bg-background/50 studio-surface mb-8 rounded-2xl border p-5">
      <Label htmlFor="download-links" className="mb-2 text-base">
        Link video YouTube hoặc bài viết X
      </Label>
      <div className="flex items-start gap-3">
        <Textarea
          id="download-links"
          value={text}
          rows={2}
          spellCheck={false}
          disabled={adding}
          aria-describedby="download-links-hint"
          placeholder="https://youtu.be/…"
          className="max-h-48 min-h-17 flex-1 md:text-base"
          onChange={(event) => {
            setText(event.target.value);
            setRefused([]);
          }}
          onKeyDown={(event) => {
            if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return;
            event.preventDefault();
            void submit();
          }}
        />
        <Button type="submit" className="h-17 px-6 text-base" disabled={adding || !text.trim()}>
          {adding ? <SpinnerIcon className="size-5 animate-spin" /> : <DownloadSimpleIcon weight="bold" className="size-5" />} Tải xuống
        </Button>
      </div>
      <p id="download-links-hint" className="text-muted-foreground mt-2 text-sm">
        Dán nhiều link một lúc, mỗi dòng một link. Tải bản Full HD, hoặc bản nét nhất nếu video không có Full HD.
      </p>
      {refused.length > 0 && (
        <div className="mt-3 grid gap-2">
          {refused.map(({ link, reason }) => (
            <TaskError key={link} message={`${link}: ${reason}`} />
          ))}
        </div>
      )}
      <div className="mt-4 flex items-center gap-2 text-sm">
        <span className="text-muted-foreground shrink-0">Lưu vào</span>
        <span className="selectable min-w-0 truncate font-medium" title={folder}>
          {folder}
        </span>
        <Button type="button" variant="outline" size="sm" onClick={onChooseFolder}>
          <FolderOpenIcon /> Đổi thư mục
        </Button>
      </div>
    </form>
  );
}
