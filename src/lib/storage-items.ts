export type StorageKind = "reading" | "transcript" | "dubbing" | "download";

/** One thing the app keeps, whatever it is. */
export interface StorageItem {
  kind: StorageKind;
  id: string;
  name: string;
  createdAt: number;
  bytes: number;
  /** What removing only the large working files gives back; 0 when that is not possible. */
  freeableBytes: number;
  /** Why it cannot be opened. */
  problem: string | null;
}

export type StorageFilter = StorageKind | "all";
export type StorageOrder = "largest" | "oldest";

export const keyOf = (item: Pick<StorageItem, "kind" | "id">) => `${item.kind}:${item.id}`;

/** While one video is being dubbed no dubbing can be deleted. */
export const isLocked = (item: StorageItem, dubbing: boolean) => dubbing && item.kind === "dubbing";

export function listed(items: StorageItem[], filter: StorageFilter, order: StorageOrder): StorageItem[] {
  const compare = order === "largest" ? (a: StorageItem, b: StorageItem) => b.bytes - a.bytes : (a: StorageItem, b: StorageItem) => a.createdAt - b.createdAt;
  return items.filter((item) => filter === "all" || item.kind === filter).sort(compare);
}

/** Only what the user can see is ever deleted. */
export const chosen = (visible: StorageItem[], selected: ReadonlySet<string>, dubbing: boolean) =>
  visible.filter((item) => selected.has(keyOf(item)) && !isLocked(item, dubbing));

export const sum = (items: StorageItem[], of: "bytes" | "freeableBytes" = "bytes") => items.reduce((total, item) => total + item[of], 0);

/** Works through all items, whatever happens to one of them. Returns those that failed. */
export async function forEach(items: StorageItem[], work: (item: StorageItem) => Promise<unknown>) {
  const failed: { item: StorageItem; error: unknown }[] = [];
  for (const item of items) {
    try {
      await work(item);
    } catch (error) {
      failed.push({ item, error });
    }
  }
  return failed;
}
