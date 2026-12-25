import { BookmarksIcon, TrashIcon } from "@phosphor-icons/react";
import { useEffect, useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import type { DubbingLanguage, VideoName } from "@/lib/dubbing-api";
import { errorMessage } from "@/lib/format";
import { deleteNameSet, listNameSets, type NameSet, saveNameSet } from "@/lib/saved-api";

interface Props {
  language: DubbingLanguage;
  names: VideoName[];
  notes: string;
  onUse: (part: { names: VideoName[]; notes: string }) => void;
}

/** Keeps the names and notes of a series, so that they are typed only once. */
export function DubNameSets(props: Props) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button variant="outline" size="sm" className="mt-2" onClick={() => setOpen(true)}>
        <BookmarksIcon /> Bộ tên đã lưu
      </Button>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent title="Bộ tên đã lưu">
          <NameSets {...props} onClose={() => setOpen(false)} />
        </DialogContent>
      </Dialog>
    </>
  );
}

/** Two spellings of one name, as the app compares them when saving. */
const key = (name: string) => name.trim().replace(/\s+/g, " ").toLowerCase();

function describe({ names, notes }: NameSet) {
  const count = names.length > 0 ? `${names.length} tên` : "";
  return [count, notes ? "có ghi chú" : ""].filter(Boolean).join(", ");
}

function NameSets({ language, names, notes, onUse, onClose }: Props & { onClose: () => void }) {
  /** Null until they are loaded. */
  const [sets, setSets] = useState<NameSet[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [name, setName] = useState("");
  /** The set that would replace what was typed, pressed once. */
  const [asked, setAsked] = useState<string | null>(null);

  useEffect(() => {
    listNameSets().then(setSets, (e: unknown) => setError(errorMessage(e)));
  }, []);

  const filled = names.filter((row) => row.name.trim() || row.heard.trim());
  const hasContent = filled.length > 0 || notes.trim() !== "";
  const shown = sets?.filter((set) => set.language === language).sort((a, b) => a.name.localeCompare(b.name, "vi", { numeric: true }));
  const replaces = shown?.some((set) => key(set.name) === key(name)) ?? false;

  const use = (set: NameSet) => {
    const isSame = JSON.stringify([filled, notes.trim()]) === JSON.stringify([set.names, set.notes]);
    if (hasContent && !isSame && asked !== set.id) return setAsked(set.id);
    onUse({ names: set.names, notes: set.notes });
    onClose();
  };
  const save = async () => {
    try {
      setSets(await saveNameSet({ name, language, names, notes }));
      setError(null);
      toast.success(`Đã lưu bộ tên “${name.trim()}”`);
      setName("");
    } catch (e) {
      setError(errorMessage(e));
    }
  };
  const remove = async ({ id, ...set }: NameSet) => {
    try {
      setSets(await deleteNameSet(id));
      setError(null);
      const undo = () => void saveNameSet(set).then(setSets, (e: unknown) => toast.error(errorMessage(e)));
      toast(`Đã xóa bộ tên “${set.name}”`, { duration: 8000, action: { label: "Hoàn tác", onClick: undo } });
    } catch (e) {
      setError(errorMessage(e));
    }
  };

  return (
    <>
      <DialogDescription className="text-muted-foreground mb-3 text-sm">
        Dùng lại tên riêng và ghi chú cho các tập của cùng một phim. Sửa hay xóa một bộ không làm đổi video đã làm.
      </DialogDescription>
      {error && (
        <p role="alert" className="text-destructive mb-3 text-sm">
          {error}
        </p>
      )}
      {shown?.length === 0 && <p className="mb-3 text-sm">Chưa có bộ nào cho video {language === "chinese" ? "tiếng Trung" : "tiếng Anh"}.</p>}
      {shown && shown.length > 0 && (
        <ul className="mb-4 divide-y rounded-lg border">
          {shown.map((set) => (
            <li key={set.id} className="flex items-center gap-2 py-1.5 pr-1.5 pl-3">
              <span className="min-w-0 flex-1">
                <span className="block truncate font-medium" title={set.name}>
                  {set.name}
                </span>
                <span className="text-muted-foreground block text-sm">{asked === set.id ? "Tên và ghi chú đang có sẽ bị thay." : describe(set)}</span>
              </span>
              <Button size="sm" variant={asked === set.id ? "default" : "outline"} aria-label={`${asked === set.id ? "Thay bằng" : "Dùng"} bộ tên ${set.name}`} onClick={() => use(set)}>
                {asked === set.id ? "Thay" : "Dùng"}
              </Button>
              <Button size="icon-sm" variant="ghost" aria-label={`Xóa bộ tên ${set.name}`} title="Xóa" onClick={() => void remove(set)}>
                <TrashIcon />
              </Button>
            </li>
          ))}
        </ul>
      )}
      <form
        className="border-t pt-4"
        onSubmit={(e) => {
          e.preventDefault();
          if (hasContent && name.trim()) void save();
        }}
      >
        <p className="mb-1.5 text-sm font-medium">Lưu tên và ghi chú đang có</p>
        <div className="flex gap-2">
          <Input aria-label="Tên của bộ" placeholder="Ví dụ: tên phim" value={name} maxLength={200} disabled={!hasContent} onChange={(e) => setName(e.target.value)} />
          <Button type="submit" variant="outline" disabled={!hasContent || !name.trim()}>
            {replaces ? "Thay bộ cũ" : "Lưu"}
          </Button>
        </div>
        {!hasContent && <p className="text-muted-foreground mt-1.5 text-sm">Hãy ghi tên riêng hoặc ghi chú trước, rồi lưu lại ở đây.</p>}
      </form>
    </>
  );
}
