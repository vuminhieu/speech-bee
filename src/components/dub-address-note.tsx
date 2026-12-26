import { UsersIcon } from "@phosphor-icons/react";
import { type KeyboardEvent, useEffect, useId, useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { type Address, addressNote, withAddress } from "@/lib/address-note";
import type { VideoName } from "@/lib/dubbing-api";

const EMPTY: Address = { speaker: "", listener: "", call: "", self: "" };

interface Props {
  notes: string;
  /** Offered while a person is typed. */
  names: VideoName[];
  onChange: (notes: string) => void;
}

/** Writes a sentence about forms of address into the notes, in the words that were found to work. */
export function DubAddressNote({ notes, names, onChange }: Props) {
  const id = useId();
  const [open, setOpen] = useState(false);
  const [address, setAddress] = useState(EMPTY);
  const opener = useRef<HTMLButtonElement>(null);
  const first = useRef<HTMLInputElement>(null);
  const group = useRef<HTMLDivElement>(null);
  const wasOpen = useRef(false);
  useEffect(() => {
    if (open) {
      first.current?.focus();
      // Its button would be below the edge of the options.
      group.current?.scrollIntoView({ block: "nearest" });
    } else if (wasOpen.current) opener.current?.focus();
    wasOpen.current = open;
  }, [open]);

  const note = addressNote(address);
  const add = () => {
    if (!note) return;
    onChange(withAddress(notes, address));
    setAddress(EMPTY);
    // The next pair is often typed right away.
    first.current?.focus();
  };
  // This stands inside other forms, so it cannot be one.
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === "Enter" && event.target instanceof HTMLInputElement && !event.nativeEvent.isComposing) {
      event.preventDefault();
      add();
    }
  };
  const field = (part: keyof Address, label: string, placeholder: string) => (
    <div className="min-w-0">
      <Label htmlFor={`${id}-${part}`} className="mb-1 text-[0.8125rem]">
        {label}
      </Label>
      <Input
        ref={part === "speaker" ? first : undefined}
        id={`${id}-${part}`}
        list={part === "speaker" || part === "listener" ? `${id}-names` : undefined}
        placeholder={placeholder}
        maxLength={60}
        value={address[part]}
        onChange={(e) => setAddress({ ...address, [part]: e.target.value })}
      />
    </div>
  );

  if (!open)
    return (
      <Button ref={opener} type="button" variant="outline" size="sm" className="mt-2" onClick={() => setOpen(true)}>
        <UsersIcon /> Thêm cách xưng hô
      </Button>
    );
  return (
    <div ref={group} role="group" aria-label="Thêm cách xưng hô" className="mt-2 rounded-lg border p-3" onKeyDown={onKeyDown}>
      <div className="grid grid-cols-2 gap-x-3 gap-y-2.5">
        {field("speaker", "Người nói", "Trần Mặc")}
        {field("listener", "Nói với", "Hiểu Vũ")}
        {field("call", "Gọi người kia là", "em")}
        {field("self", "Tự xưng (không bắt buộc)", "anh")}
      </div>
      <datalist id={`${id}-names`}>
        {[...new Set(names.map(({ name }) => name.trim()).filter(Boolean))].map((name) => (
          <option key={name} value={name} />
        ))}
      </datalist>
      <p className="text-muted-foreground mt-2.5 text-sm">Nên ghi cách xưng hô hay gặp nhất. Máy không biết ai đang nói, nên các câu còn lại hãy đổi khi duyệt, bằng nút Theo nhân vật.</p>
      <div className="mt-3 flex gap-2">
        <Button type="button" size="sm" variant="outline" disabled={!note} onClick={add}>
          Thêm vào ghi chú
        </Button>
        <Button type="button" size="sm" variant="ghost" onClick={() => setOpen(false)}>
          Xong
        </Button>
      </div>
    </div>
  );
}
