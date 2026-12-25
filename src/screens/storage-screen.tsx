import { FolderOpenIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useState } from "react";
import { toast } from "sonner";
import { TRIM_MEANS } from "@/components/dub-trim-dialog";
import { SegmentedChoice } from "@/components/segmented-choice";
import { SplitView } from "@/components/split-view";
import { StorageBar } from "@/components/storage-bar";
import { StorageSelection } from "@/components/storage-selection";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { useStorage } from "@/hooks/use-storage";
import { errorMessage, fileSize, shortTime } from "@/lib/format";
import { showDataFolder } from "@/lib/storage-api";
import { chosen, isLocked, keyOf, listed, type StorageFilter, type StorageItem, type StorageKind, type StorageOrder, sum } from "@/lib/storage-items";

const KINDS: { id: StorageKind; name: string; one: string }[] = [
  { id: "reading", name: "Bản đọc", one: "bản đọc" },
  { id: "transcript", name: "Bản chép lời", one: "bản chép lời" },
  { id: "dubbing", name: "Lồng tiếng", one: "bản lồng tiếng" },
];
const FILTERS: { id: StorageFilter; name: string }[] = [{ id: "all", name: "Tất cả" }, ...KINDS];
const ORDERS: { id: StorageOrder; name: string }[] = [
  { id: "largest", name: "Nặng nhất" },
  { id: "oldest", name: "Cũ nhất" },
];

interface Props {
  active: boolean;
  /** A video is being dubbed. */
  dubbing: boolean;
  onChanged: () => void;
}

export function StorageScreen({ active, dubbing, onChanged }: Props) {
  const { usage, working, remove, trim } = useStorage(active, onChanged);
  const [filter, setFilter] = useState<StorageFilter>("all");
  const [order, setOrder] = useState<StorageOrder>("largest");
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  /** Kept while the question closes, so that its words do not change on the way out. */
  const [question, setQuestion] = useState<{ trim: boolean; items: StorageItem[] }>({ trim: false, items: [] });
  const [asking, setAsking] = useState(false);

  const items = usage?.items ?? [];
  const visible = listed(items, filter, order);
  const free = visible.filter((item) => !isLocked(item, dubbing));
  const picked = chosen(visible, selected, dubbing);
  const trimmable = picked.filter((item) => item.freeableBytes > 0);
  const total = sum(items) + (usage?.unlistedBytes ?? 0);

  const select = (keys: string[], on: boolean) => {
    const next = new Set(selected);
    for (const key of keys) on ? next.add(key) : next.delete(key);
    setSelected(next);
  };

  const ask = (next: typeof question) => {
    setQuestion(next);
    setAsking(true);
  };

  const confirm = () => {
    void (question.trim ? trim(question.items) : remove(question.items));
    setSelected(new Set());
  };

  const counts = KINDS.map(({ id, one }) => ({ one, count: question.items.filter((item) => item.kind === id).length })).filter(({ count }) => count > 0);

  return (
    <div className="flex h-full flex-col">
      <div className="flex items-center gap-3 px-7 pt-7 pb-5 short:pt-4 short:pb-3">
        <h1 className="mr-auto text-2xl">Dung lượng</h1>
        <Button variant="outline" onClick={() => void showDataFolder().catch((e) => toast.error(errorMessage(e)))}>
          <FolderOpenIcon /> Mở thư mục dữ liệu
        </Button>
      </div>
      {usage?.notice && <p className="text-destructive px-7 pb-4 text-sm">{usage.notice}</p>}
      <div className="min-h-0 flex-1">
        <SplitView
          id="storage"
          label="Tổng dung lượng và mục đã chọn"
          narrow="around"
          side={
            <div className="contents @min-[62rem]/screen:flex @min-[62rem]/screen:flex-col @min-[62rem]/screen:gap-4 @min-[62rem]/screen:px-6 @min-[62rem]/screen:pt-1 @min-[62rem]/screen:pb-7">
              <div className="order-first px-7 pb-4 @min-[62rem]/screen:p-0">
                {usage && (
                  <div className="bg-background/50 studio-surface rounded-2xl border p-4">
                    <div className="mb-3 flex flex-wrap items-baseline justify-between gap-4">
                      <div>
                        <p className="text-muted-foreground text-xs font-medium tracking-wide uppercase">Tổng dung lượng Speech Bee</p>
                        <p className="font-heading text-2xl font-semibold tabular-nums">{total === 0 ? "0" : fileSize(total)}</p>
                      </div>
                      {usage.freeBytes !== null && (
                        <div className="text-right @min-[62rem]/screen:text-left">
                          <p className="text-muted-foreground text-xs">Ổ đĩa còn trống</p>
                          <p className="text-base font-medium tabular-nums">{fileSize(usage.freeBytes)}</p>
                        </div>
                      )}
                    </div>
                    <StorageBar
                      total={total}
                      segments={[
                        { id: "reading", label: "Bản đọc", bytes: sum(items.filter((i) => i.kind === "reading")), color: "bg-primary" },
                        { id: "transcript", label: "Bản chép lời", bytes: sum(items.filter((i) => i.kind === "transcript")), color: "bg-shortened" },
                        { id: "dubbing", label: "Lồng tiếng", bytes: sum(items.filter((i) => i.kind === "dubbing")), color: "bg-success" },
                        ...(usage.unlistedBytes > 0
                          ? [{ id: "unlisted", label: "Khác", bytes: usage.unlistedBytes, color: "bg-input" }]
                          : []),
                      ]}
                    />
                  </div>
                )}
              </div>
              <StorageSelection
                picked={picked}
                trimmable={trimmable}
                disabled={working}
                onTrim={() => ask({ trim: true, items: trimmable })}
                onRemove={() => ask({ trim: false, items: picked })}
              />
            </div>
          }
        >
          <div className="flex h-full flex-col px-7">
            <div className="mb-3 flex flex-wrap items-center gap-4">
              <SegmentedChoice label="Loại" labelHidden options={FILTERS} value={filter} onChange={setFilter} />
              <SegmentedChoice label="Sắp xếp" labelHidden options={ORDERS} value={order} onChange={setOrder} />
            </div>
            {dubbing && items.some((item) => item.kind === "dubbing") && (
              <p className="text-muted-foreground mb-3 text-sm">Đang lồng tiếng một video, nên chưa xóa hay dọn bản lồng tiếng nào được.</p>
            )}
            {usage && visible.length === 0 && <p className="text-muted-foreground">Chưa có gì được lưu ở đây.</p>}
            {free.length > 0 && (
              <label className="flex w-fit cursor-pointer items-center gap-3 px-3 py-1.5 text-sm">
                <Checkbox checked={picked.length === free.length} disabled={working} onCheckedChange={(on) => select(free.map(keyOf), on === true)} />
                Chọn hết {free.length.toLocaleString("vi-VN")} mục đang hiện
              </label>
            )}
            <ul className="min-h-0 flex-1 overflow-y-auto pb-4">
              {visible.map((item) => {
                const key = keyOf(item);
                const locked = isLocked(item, dubbing);
                return (
                  <li key={key}>
                    <label className={cn("flex items-center gap-3 rounded-lg px-3 py-2", locked ? "opacity-60" : "hover:bg-muted cursor-pointer")}>
                      <Checkbox checked={selected.has(key) && !locked} disabled={locked || working} onCheckedChange={(on) => select([key], on === true)} />
                      <span className="w-20 shrink-0 text-right font-medium tabular-nums">{fileSize(item.bytes)}</span>
                      <span className="min-w-0 flex-1 pl-2">
                        <span className="block truncate font-medium" title={item.name}>
                          {item.name}
                        </span>
                        <span className="text-muted-foreground block text-[0.8125rem] tabular-nums">
                          {KINDS.find(({ id }) => id === item.kind)?.name}, {shortTime(item.createdAt)}
                        </span>
                        {item.problem && <span className="text-destructive block text-sm [overflow-wrap:anywhere]">{item.problem}</span>}
                      </span>
                    </label>
                  </li>
                );
              })}
            </ul>
          </div>
        </SplitView>
      </div>

      <AlertDialog open={asking} onOpenChange={setAsking}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>
              {question.trim ? `Dọn tệp nặng của ${question.items.length} bản lồng tiếng?` : `Xóa ${counts.map(({ one, count }) => `${count} ${one}`).join(", ")}?`}
            </AlertDialogTitle>
            <AlertDialogDescription>
              {question.trim
                ? TRIM_MEANS
                : consequences(question.items)}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Để nguyên</AlertDialogCancel>
            <AlertDialogAction variant={question.trim ? "default" : "destructive"} onClick={confirm}>
              {question.trim ? "Dọn tệp nặng" : "Xóa"}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}

/** What deleting means for the kinds that are among the items. */
function consequences(items: StorageItem[]): string {
  const has = (kind: StorageKind) => items.some((item) => item.kind === kind);
  return [
    "Không lấy lại được.",
    has("transcript") && "Tệp gốc của bản chép lời vẫn còn.",
    has("dubbing") && "Video gốc và video đã xuất vẫn còn. Muốn xóa cả video đã xuất, hãy xóa trong màn VietSub và Thuyết Minh.",
  ]
    .filter(Boolean)
    .join(" ");
}


