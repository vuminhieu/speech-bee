import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";

interface Props {
  /** "Đổi tên giọng" */
  title: string;
  /** What it is called now. */
  name: string;
  /** Shown while nothing is typed: what it is called then. Without it a name is needed. */
  usual?: string;
  /** What the new name means for files. */
  effect?: string;
  onClose: () => void;
  onRename: (name: string) => void;
}

/** Mount it only while it is open, so that it starts with the present name. */
export function RenameDialog({ title, name, usual, effect = "Chỉ đổi tên hiện trong ứng dụng, tệp trên máy giữ nguyên tên.", onClose, onRename }: Props) {
  const [text, setText] = useState(name);
  const missing = usual === undefined && text.trim() === "";
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent title={title}>
        <DialogDescription className="text-muted-foreground mb-3 text-sm">
          {effect}
          {usual !== undefined && " Để trống để dùng lại tên ban đầu."}
        </DialogDescription>
        <form
          onSubmit={(e) => {
            e.preventDefault();
            if (missing) return;
            if (text.trim() !== name) onRename(text.trim());
            onClose();
          }}
        >
          <Input autoFocus aria-label="Tên mới" value={text} placeholder={usual} maxLength={200} onFocus={(e) => e.target.select()} onChange={(e) => setText(e.target.value)} />
          <div className="mt-5 flex justify-end gap-2">
            <Button type="button" variant="outline" onClick={onClose}>
              Để nguyên
            </Button>
            <Button type="submit" disabled={missing}>
              Đổi tên
            </Button>
          </div>
        </form>
      </DialogContent>
    </Dialog>
  );
}
