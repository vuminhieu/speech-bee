import { SegmentedChoice } from "@/components/segmented-choice";
import type { MotionChoice as Motion } from "@/lib/settings";

const CHOICES: { id: Motion; name: string }[] = [
  { id: "full", name: "Mượt" },
  { id: "system", name: "Theo máy" },
  { id: "reduced", name: "Giảm" },
];

interface Props {
  value: Motion;
  /** What `value` comes to now. */
  calm: boolean;
  onChange: (motion: Motion) => void;
}

export function MotionChoice({ value, calm, onChange }: Props) {
  const hint = {
    full: "Luôn chuyển động đầy đủ, kể cả khi Windows đã tắt hiệu ứng.",
    // Remote Desktop switches them off without telling anyone.
    system: calm ? "Windows đang tắt hiệu ứng, thường gặp khi dùng Remote Desktop. Chọn Mượt để vẫn thấy chuyển động." : "Theo hiệu ứng hoạt họa của Windows.",
    reduced: "Chỉ mờ dần khi chuyển màn, không di chuyển.",
  }[value];
  return (
    <>
      <SegmentedChoice label="Chuyển động" labelHidden options={CHOICES} value={value} onChange={onChange} className="max-w-md" />
      <p className="text-muted-foreground mt-3 text-sm" role="status">
        {hint}
      </p>
    </>
  );
}
