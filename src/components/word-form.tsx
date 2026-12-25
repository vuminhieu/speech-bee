import { PlayIcon, SpinnerIcon, StopIcon } from "@phosphor-icons/react";
import { useEffect, useId, useState } from "react";
import { TaskError } from "@/components/task-error";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useClipPreview } from "@/hooks/use-clip-preview";
import type { Voice } from "@/lib/api";
import { errorMessage } from "@/lib/format";
import { previewWord, type WordInput } from "@/lib/settings-api";
import { takenBy, type Word } from "@/lib/word-list";

interface Props {
  /** The line being changed, or the start of a new one. */
  word: Word | { written: string };
  words: Word[];
  voice: Voice | undefined;
  /** Fails with a message for the user. */
  onSave: (word: WordInput) => Promise<void>;
  /** Changes another line instead. */
  onOpen: (word: Word) => void;
  /** Something typed here is not saved yet. */
  onDirty: (dirty: boolean) => void;
  onClose: () => void;
}

/** Give it a key that changes with the word, so that it starts with what is saved. */
export function WordForm({ word, words, voice, onSave, onOpen, onDirty, onClose }: Props) {
  const known = "id" in word ? word : null;
  const [written, setWritten] = useState(word.written);
  const [spoken, setSpoken] = useState(known?.spoken ?? "");
  const [english, setEnglish] = useState(known?.english ?? false);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const { preview, toggle } = useClipPreview();
  const id = useId();
  const taken = known?.builtIn ? undefined : takenBy(words, written, known?.id ?? null);
  const first = written.split(",").find((spelling) => spelling.trim() !== "")?.trim() ?? "";

  const dirty = written !== word.written || spoken !== (known?.spoken ?? "") || english !== (known?.english ?? false);
  useEffect(() => {
    onDirty(dirty);
    return () => onDirty(false);
  }, [dirty, onDirty]);

  const save = async () => {
    setSaving(true);
    setError(null);
    try {
      await onSave({ id: known?.id ?? null, written, spoken, english, enabled: known?.enabled ?? true });
    } catch (e) {
      setError(errorMessage(e));
    }
    setSaving(false);
  };

  const listenButton = (key: string, label: string, text: string, inEnglish: boolean) => {
    const phase = preview?.key === key ? preview.phase : null;
    return (
      <Button type="button" variant="outline" disabled={!voice || text.trim() === ""} onClick={() => voice && void toggle(key, () => previewWord(voice.id, text, inEnglish))}>
        {phase === "loading" ? <SpinnerIcon className="animate-spin" /> : phase === "playing" ? <StopIcon weight="fill" /> : <PlayIcon weight="fill" />} {label}
      </Button>
    );
  };

  return (
    <form
      className="px-7 pt-1 pb-7 @min-[62rem]/screen:px-6"
      onSubmit={(e) => {
        e.preventDefault();
        if (!saving && !taken) void save();
      }}
      onKeyDown={(e) => {
        if (e.key !== "Escape") return;
        e.preventDefault();
        onClose();
      }}
    >
      <h2 className="text-lg">{known ? "Sửa cách đọc" : "Thêm từ"}</h2>
      <p className="text-muted-foreground mb-4 text-sm">Chỉ đổi tiếng đọc. Văn bản và phụ đề giữ nguyên chữ gốc.</p>
      <Label htmlFor={`${id}-written`} className="mb-1.5">
        Viết trong bài
      </Label>
      <Input
        id={`${id}-written`}
        autoFocus={!known}
        data-first-field={known ? undefined : ""}
        readOnly={known?.builtIn}
        className="read-only:bg-muted"
        aria-describedby={`${id}-written-help`}
        value={written}
        placeholder="Zalo, zalo"
        onChange={(e) => setWritten(e.target.value)}
      />
      <p id={`${id}-written-help`} className="text-muted-foreground mt-1.5 text-sm">
        {known?.builtIn
          ? "Từ có sẵn không đổi được cách viết. Cần cách viết khác thì thêm từ mới."
          : "Chữ hoa và chữ thường là khác nhau. Có nhiều cách viết thì cách nhau bằng dấu phẩy."}
      </p>
      {taken && (
        <div role="alert" className="mt-2 flex items-center gap-3 text-sm">
          <p className="mr-auto">Đã có dòng “{taken.written}”.</p>
          <Button type="button" variant="outline" size="sm" onClick={() => onOpen(taken)}>
            Sửa dòng đó
          </Button>
        </div>
      )}

      <Label htmlFor={`${id}-spoken`} className="mt-4 mb-1.5">
        Đọc là
      </Label>
      <Input
        id={`${id}-spoken`}
        autoFocus={known !== null}
        data-first-field={known ? "" : undefined}
        aria-describedby={`${id}-spoken-help`}
        value={spoken}
        placeholder="da lô"
        maxLength={200}
        onChange={(e) => setSpoken(e.target.value)}
      />
      <Label className="mt-2.5 flex items-center gap-2.5">
        <Checkbox checked={english} onCheckedChange={(on) => setEnglish(on === true)} />
        Đọc kiểu tiếng Anh
      </Label>

      <div className="mt-4 flex flex-wrap gap-2">
        {listenButton("before", "Nghe để nguyên", first, false)}
        {listenButton("after", "Nghe cách mới", spoken, english)}
      </div>
      <p id={`${id}-spoken-help`} className="text-muted-foreground mt-2 text-sm">
        Hãy nghe thử trước khi lưu, vì vài cách viết bị đọc sai. Ví dụ “Gi” bị nuốt mất chữ, viết “Di” thì được; “Clốt” thì viết “Cờ lốt”.
      </p>
      {error && (
        <div className="mt-4">
          <TaskError message={error} />
        </div>
      )}
      <div className="mt-5 flex justify-end gap-2">
        <Button type="button" variant="outline" onClick={onClose}>
          Hủy
        </Button>
        <Button type="submit" disabled={saving || taken !== undefined || written.trim() === "" || spoken.trim() === ""}>
          {known ? "Lưu" : "Thêm từ"}
        </Button>
      </div>
    </form>
  );
}
