import { useMemo, useState } from "react";
import { cn } from "cn";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { type AddressChange, type AddressHit, addressHits, addressParts, addressWords, changeAddress, undoAddress } from "@/lib/dub-address";
import type { DubLine, LineChange } from "@/lib/dubbing-api";

interface Props {
  lines: DubLine[];
  /** The lines of one character. */
  picked: ReadonlySet<number>;
  /** Works on the newest lines, also when a change to one is still being saved. */
  onReplace: (changesFor: (lines: DubLine[]) => LineChange[]) => Promise<boolean>;
}

/** Changes how one character calls others, in all lines picked for him. */
export function DubAddress(props: Props) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button variant="outline" size="sm" onClick={() => setOpen(true)}>
        Đổi xưng hô
      </Button>
      {/* Only there while it is open: its first field takes the focus, and the dialog remembers whom to give it back from the moment it is made. */}
      {open && (
        <Dialog open onOpenChange={setOpen}>
          <DialogContent title="Đổi xưng hô" className="max-w-2xl">
            <AddressForm {...props} onClose={() => setOpen(false)} />
          </DialogContent>
        </Dialog>
      )}
    </>
  );
}

const count = (number: number) => number.toLocaleString("vi-VN");

function AddressForm({ lines, picked, onReplace, onClose }: Props & { onClose: () => void }) {
  const words = useMemo(() => addressWords(lines, picked), [lines, picked]);
  /** What each word becomes, as typed. */
  const [replacements, setReplacements] = useState<Record<string, string>>({});
  /** A word that is not in the list. */
  const [other, setOther] = useState({ from: "", to: "" });
  /** Places where the user decided otherwise than proposed. */
  const [switched, setSwitched] = useState<ReadonlySet<string>>(new Set());
  const [saving, setSaving] = useState(false);

  const changes: AddressChange[] = [...words.map(({ word }): AddressChange => [word, replacements[word] ?? ""]), [other.from, other.to] as const].filter(([from, to]) => from.trim() && to.trim());
  const hits = addressHits(lines, picked, changes);
  const isOn = (hit: AddressHit) => hit.likely !== switched.has(hit.key);
  const wanted = hits.filter(isOn);
  const shown = [...new Set(hits.map((hit) => hit.index))];
  const changedLines = new Set(wanted.map((hit) => hit.index)).size;

  const toggle = (key: string) =>
    setSwitched((before) => {
      const next = new Set(before);
      if (!next.delete(key)) next.add(key);
      return next;
    });

  const apply = async () => {
    setSaving(true);
    let before: DubLine[] = [];
    let done: LineChange[] = [];
    const saved = await onReplace((newest) => {
      before = newest;
      done = changeAddress(newest, wanted);
      return done;
    });
    setSaving(false);
    // What went wrong is told by the screen, and what was typed stays.
    if (!saved) return;
    const undo = () => void onReplace((newest) => undoAddress(before, done, newest));
    toast.success(`Đã đổi xưng hô trong ${count(done.length)} câu`, { duration: 12_000, action: { label: "Hoàn tác", onClick: undo } });
    onClose();
  };

  return (
    <form
      onSubmit={(e) => {
        e.preventDefault();
        if (wanted.length > 0 && !saving) void apply();
      }}
    >
      <DialogDescription className="text-muted-foreground mb-3 text-sm">
        {words.length > 0 ? `Trong ${count(picked.size)} câu đã chọn có các từ dưới đây. Ghi từ mới vào chỗ cần đổi, để trống chỗ giữ nguyên.` : `${count(picked.size)} câu đã chọn không có từ xưng hô quen thuộc nào. Bạn có thể tự ghi từ cần đổi.`}
      </DialogDescription>
      <div className="grid grid-cols-[repeat(auto-fill,minmax(13rem,1fr))] gap-x-5 gap-y-2">
        {words.map(({ word, count: times }, index) => (
          <label key={word} className="flex items-center gap-2 text-sm">
            <span className="w-20 shrink-0">
              <span className="font-medium">{word}</span> <span className="text-muted-foreground tabular-nums">({count(times)})</span>
            </span>
            <span aria-hidden>→</span>
            <Input autoFocus={index === 0} aria-label={`Đổi “${word}” thành`} maxLength={30} value={replacements[word] ?? ""} onChange={(e) => setReplacements({ ...replacements, [word]: e.target.value })} />
          </label>
        ))}
        <div className="flex items-center gap-2 text-sm">
          <Input className="w-20 shrink-0" aria-label="Từ khác" placeholder="Từ khác" maxLength={30} value={other.from} onChange={(e) => setOther({ ...other, from: e.target.value })} />
          <span aria-hidden>→</span>
          <Input aria-label="Đổi từ khác thành" maxLength={30} value={other.to} onChange={(e) => setOther({ ...other, to: e.target.value })} />
        </div>
      </div>
      {changes.length > 0 && hits.length === 0 && <p className="mt-4 text-sm">Không thấy từ này trong các câu đã chọn.</p>}
      {hits.length > 0 && (
        <>
          <p className="mt-4 mb-1.5 text-sm font-medium">Xem trước</p>
          <p className="text-muted-foreground mb-2 text-sm">Bấm vào từ có khung để đổi hoặc giữ nguyên. Chỗ có vẻ nói về người khác, như “ông ấy”, được giữ sẵn.</p>
          <ul className="selectable max-h-72 divide-y overflow-y-auto rounded-lg border text-sm">
            {shown.map((index) => (
              <li key={index} className="flex gap-3 px-3 py-2">
                <span className="text-muted-foreground w-8 shrink-0 text-right leading-7 tabular-nums">{index + 1}</span>
                <span className="min-w-0 leading-7 [overflow-wrap:anywhere]">
                  {addressParts(lines[index], hits.filter((hit) => hit.index === index)).map((part, place) =>
                    typeof part === "string" ? (
                      <span key={place}>{part}</span>
                    ) : (
                      <button
                        key={place}
                        type="button"
                        aria-pressed={isOn(part)}
                        aria-label={`Câu ${index + 1}: đổi “${part.found}” thành “${part.replacement}”`}
                        onClick={() => toggle(part.key)}
                        className={cn("focus-visible:ring-ring/50 rounded-md border px-1.5 outline-none focus-visible:ring-3", isOn(part) ? "border-primary bg-accent text-accent-foreground" : "border-muted-foreground/70 border-dashed")}
                      >
                        {isOn(part) ? (
                          <>
                            <s className="opacity-60">{part.found}</s> <span className="font-medium">{part.replacement}</span>
                          </>
                        ) : (
                          part.found
                        )}
                      </button>
                    ),
                  )}
                </span>
              </li>
            ))}
          </ul>
        </>
      )}
      <div className="mt-4 flex items-center justify-end gap-3 border-t pt-4">
        <p className="text-muted-foreground mr-auto text-sm">Câu được đổi tính là câu bạn tự sửa: dịch lại không ghi đè.</p>
        <Button type="submit" disabled={wanted.length === 0 || saving}>
          {wanted.length > 0 ? `Đổi ${count(wanted.length)} chỗ trong ${count(changedLines)} câu` : "Đổi"}
        </Button>
      </div>
    </form>
  );
}
