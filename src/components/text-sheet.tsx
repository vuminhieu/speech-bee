import { ArrowsInSimpleIcon, ArrowsOutSimpleIcon, ClipboardTextIcon, FileTextIcon, FolderOpenIcon, TrashIcon } from "@phosphor-icons/react";
import { open } from "@tauri-apps/plugin-dialog";
import { cn } from "cn";
import { type ReactNode, type RefObject, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { useFileDrop } from "@/hooks/use-file-drop";
import type { Draft } from "@/hooks/use-text-draft";
import { readDocument } from "@/lib/api";
import { errorMessage } from "@/lib/format";

const EXTENSIONS = ["docx", "doc", "txt"];

export interface TextRange {
  start: number;
  end: number;
}

interface Notice {
  message: string;
  /** Shown only as long as the sheet has this text. */
  about: string;
  isError: boolean;
  /** The letters as stored in the file, offered when they were converted. */
  original?: Draft;
}

interface Props {
  active: boolean;
  textarea: RefObject<HTMLTextAreaElement | null>;
  draft: Draft;
  /** The user typed or pasted. */
  onEdit: (text: string) => void;
  /** Puts other text in place of all of it, which can be undone. */
  onReplace: (draft: Draft, message: string) => void;
  onSelect: (range: TextRange) => void;
  onSubmit: () => void;
  /** Missing when there is nothing to make room from. */
  onToggleExpanded?: () => void;
  expanded: boolean;
  /** Controls at the bottom of the sheet. */
  children: ReactNode;
}

/** The sheet of paper the user writes on, or opens a file into. */
export function TextSheet({ active, textarea, draft, onEdit, onReplace, onSelect, onSubmit, onToggleExpanded, expanded, children }: Props) {
  const [notice, setNotice] = useState<Notice | null>(null);
  const lastOpened = useRef(0);
  const currentText = useRef(draft.text);
  currentText.current = draft.text;
  const shownNotice = notice?.about === draft.text ? notice : null;
  const showError = (message: string) => setNotice({ message, isError: true, about: currentText.current });

  const latestOnSelect = useRef(onSelect);
  latestOnSelect.current = onSelect;

  // React's onSelect misses selections made without a key or the mouse, such as "Select all" in the context menu.
  useEffect(() => {
    const report = () => {
      const box = textarea.current;
      if (box && document.activeElement === box) latestOnSelect.current({ start: box.selectionStart, end: box.selectionEnd });
    };
    document.addEventListener("selectionchange", report);
    return () => document.removeEventListener("selectionchange", report);
  }, [textarea]);

  const openFile = async (path: string, count = 1) => {
    const request = ++lastOpened.current;
    try {
      const { name, text, originalText, legacyFont } = await readDocument(path);
      if (request !== lastOpened.current) return;
      onReplace({ text, fileName: name }, `Đã mở “${name}”${count > 1 ? ", mỗi lần chỉ mở một tệp" : ""}`);
      if (originalText !== null) {
        const original = { text: originalText, fileName: name };
        setNotice({ message: "Tệp dùng phông .VnTime cũ, chữ đã được chuyển sang Unicode.", isError: false, about: text, original });
      } else if (legacyFont) {
        setNotice({ message: "Tệp dùng phông VNI cũ nên chữ có thể sai. Hãy chuyển sang Unicode trước khi đọc.", isError: true, about: text });
      } else setNotice(null);
    } catch (e) {
      if (request === lastOpened.current) showError(errorMessage(e));
    }
  };

  const hovering = useFileDrop({
    extensions: EXTENSIONS,
    enabled: active,
    onFile: (path, count) => void openFile(path, count),
    onReject: (name) => showError(`Không mở được “${name}”. Chỉ nhận tệp Word (.docx, .doc) và .txt.`),
  });

  const browse = async () => {
    const path = await open({ filters: [{ name: "Word và văn bản", extensions: EXTENSIONS }] });
    if (path) await openFile(path);
  };

  const paste = async () => {
    try {
      const text = await navigator.clipboard.readText();
      if (text === "") return void toast("Chưa sao chép chữ nào");
      textarea.current?.focus();
      // Deprecated, but the only way to insert text that Ctrl+Z can take back.
      document.execCommand("insertText", false, text);
    } catch {
      toast.error("Không lấy được chữ đã sao chép. Hãy bấm vào ô nhập rồi nhấn Ctrl + V.");
    }
  };

  const clear = () => onReplace({ text: "", fileName: null }, "Đã xóa văn bản");

  return (
    <div className="@container/sheet bg-popover border-border/90 focus-within:border-ring focus-within:shadow-[0_0_0_3px_var(--ring-soft)] studio-surface relative flex min-h-0 flex-1 flex-col overflow-hidden rounded-2xl border transition-[border-color,box-shadow] duration-200">
      <div role="toolbar" aria-label="Công cụ văn bản" className="bg-background/45 flex items-center gap-1 border-b px-2.5 py-1.5 short:py-0.5">
        <Button variant="ghost" size="sm" onClick={() => void browse()} title="Mở tệp Word hoặc .txt">
          <FolderOpenIcon /> Mở tệp
        </Button>
        <Button variant="ghost" size="sm" onClick={() => void paste()}>
          <ClipboardTextIcon /> Dán
        </Button>
        <Button variant="ghost" size="sm" disabled={draft.text === ""} onClick={clear}>
          <TrashIcon /> Xóa
        </Button>
        {onToggleExpanded && (
          <Button variant="ghost" size="sm" className="ml-auto" aria-pressed={expanded} aria-label={expanded ? "Thu gọn" : "Mở rộng"} title={expanded ? "Thu gọn" : "Mở rộng"} onClick={onToggleExpanded}>
            {expanded ? <ArrowsInSimpleIcon /> : <ArrowsOutSimpleIcon />} <span className="hidden @min-[22rem]/sheet:inline">{expanded ? "Thu gọn" : "Mở rộng"}</span>
          </Button>
        )}
      </div>

      {shownNotice && (
        <div role={shownNotice.isError ? "alert" : "status"} className="bg-accent/40 flex items-center gap-3 border-b px-4 py-2 text-sm">
          <p className={cn("mr-auto min-w-0 break-words", shownNotice.isError && "text-destructive")}>{shownNotice.message}</p>
          {shownNotice.original && (
            <Button variant="outline" size="sm" onClick={() => onReplace(shownNotice.original!, "Đã trả về chữ gốc trong tệp")}>
              Dùng chữ gốc
            </Button>
          )}
        </div>
      )}

      <Textarea
        ref={textarea}
        value={draft.text}
        onChange={(e) => onEdit(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) onSubmit();
        }}
        aria-label="Văn bản cần đọc"
        spellCheck={false}
        placeholder="Gõ, dán, hoặc thả tệp Word hay .txt vào đây…"
        className="field-sizing-fixed min-h-0 flex-1 resize-none rounded-none border-0 bg-transparent px-4 py-3.5 text-lg leading-relaxed shadow-none focus-visible:ring-0 md:text-lg dark:bg-transparent"
      />
      {children}

      {hovering && (
        <div className="bg-accent/95 text-accent-foreground border-ring absolute inset-0 z-20 grid place-content-center justify-items-center gap-2.5 rounded-2xl border-2 border-dashed backdrop-blur-[2px]">
          <span className="bg-primary text-primary-foreground grid size-14 place-items-center rounded-full shadow-(--shadow-primary)">
            <FileTextIcon weight="duotone" className="size-7" />
          </span>
          <p className="font-heading text-base font-semibold">Thả tệp Word hoặc .txt vào đây</p>
        </div>
      )}
    </div>
  );
}
