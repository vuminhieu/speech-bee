import { cn } from "cn";
import { ChoiceCard } from "@/components/choice-card";
import type { TextSize } from "@/lib/settings";

const SIZES: { id: TextSize; name: string; hint: string; sample: string }[] = [
  { id: "small", name: "Nhỏ", hint: "Thấy được nhiều nội dung hơn", sample: "text-xl" },
  { id: "normal", name: "Vừa", hint: "Hợp với đa số màn hình", sample: "text-3xl" },
  { id: "large", name: "Lớn", hint: "Dễ đọc khi ngồi xa hoặc xem từ xa", sample: "text-5xl" },
];

export function TextSizeChoice({ value, onChange }: { value: TextSize; onChange: (size: TextSize) => void }) {
  return (
    <div className="grid grid-cols-3 gap-4">
      {SIZES.map(({ id, name, hint, sample }) => (
        <ChoiceCard
          key={id}
          group="text-size"
          name={name}
          hint={hint}
          picture={
            <span aria-hidden className={cn("bg-card font-heading grid h-20 place-items-center rounded-xl border font-semibold", sample)}>
              Aa
            </span>
          }
          selected={value === id}
          onSelect={() => onChange(id)}
        />
      ))}
    </div>
  );
}
