import { ExportIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";

const CHOICES = [
  { burn: false, name: "Giữ nguyên hình gốc", about: "Hình giống hệt bản gốc. Phụ đề là lớp rời, bật tắt được khi xem." },
  { burn: true, name: "In phụ đề vào hình", about: "Phụ đề luôn hiện, kể cả khi đăng lên mạng. Hình phải nén lại." },
];

interface Props {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  burnedBefore: boolean;
  onExport: (burn: boolean) => void;
}

export function DubExport({ open, onOpenChange, burnedBefore, onExport }: Props) {
  const [burn, setBurn] = useState(burnedBefore);
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent title="Xuất video">
        <DialogDescription className="text-muted-foreground mb-4 text-sm">Video có giọng Việt, kèm tiếng gốc ở luồng thứ hai và một tệp phụ đề .srt.</DialogDescription>
        <fieldset className="grid gap-2">
          <legend className="sr-only">Phụ đề</legend>
          {CHOICES.map((choice) => (
            <label
              key={choice.name}
              className={cn("has-focus-visible:ring-ring/50 flex cursor-pointer gap-3 rounded-lg border p-3 has-focus-visible:ring-3", burn === choice.burn && "border-ring bg-accent/40")}
            >
              <input type="radio" name="burn" className="accent-primary mt-1 size-4" checked={burn === choice.burn} onChange={() => setBurn(choice.burn)} />
              <span>
                <span className="font-medium">{choice.name}</span>
                <span className="text-muted-foreground block text-sm">{choice.about}</span>
              </span>
            </label>
          ))}
        </fieldset>
        <Button
          size="lg"
          className="mt-5 w-full"
          onClick={() => {
            onOpenChange(false);
            onExport(burn);
          }}
        >
          <ExportIcon weight="fill" /> Chọn nơi lưu và xuất
        </Button>
      </DialogContent>
    </Dialog>
  );
}
