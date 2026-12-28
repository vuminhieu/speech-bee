import { BroomIcon, FilmSlateIcon, PencilSimpleIcon, TrashIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useState } from "react";
import { DubFilmCard } from "@/components/dub-film-card";
import { DubDeleteDialog } from "@/components/dub-delete-dialog";
import { DubTrimDialog } from "@/components/dub-trim-dialog";
import { DubRename } from "@/components/dub-rename";
import { FilterChips } from "@/components/filter-chips";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { groupOf, type StateGroup, stateOf } from "@/lib/dub-state";
import { type DubbingSummary, fileUrl } from "@/lib/dubbing-api";
import type { Film } from "@/lib/film-api";
import { countsOf, type EpisodeRow } from "@/lib/films";
import { clock, fileSize } from "@/lib/format";
import { plainText } from "@/lib/plain-text";

const FILTERS: { id: StateGroup | "all"; name: string }[] = [
  { id: "all", name: "Tất cả" },
  { id: "waiting", name: "Chờ duyệt" },
  { id: "open", name: "Đang dở" },
  { id: "done", name: "Đã xong" },
];
const KINDS = [
  { id: "all", name: "Mọi loại" },
  { id: "film", name: "Phim" },
  { id: "video", name: "Video lẻ" },
] as const;
type KindId = (typeof KINDS)[number]["id"];

/** One card: a film with all its episodes, or a single video. */
type Entry = { film: Film; rows: EpisodeRow[]; title: string; group: StateGroup } | { film: null; item: DubbingSummary; title: string; group: StateGroup };

function filmGroup(rows: EpisodeRow[]): StateGroup {
  const { all, waiting, done } = countsOf(rows);
  return waiting > 0 ? "waiting" : all > 0 && done === all ? "done" : "open";
}

/** Fewer are found faster by looking. */
const SEARCH_FROM = 9;

interface Props {
  /** The one used last first, like `list`. */
  films: { film: Film; rows: EpisodeRow[] }[];
  /** Without episodes of a film. */
  list: DubbingSummary[];
  /** Ids of all dubbings, the one used last first. */
  order: string[];
  onFilm: (id: string) => void;
  disabled: boolean;
  onOpen: (id: string) => void;
  onRemove: (id: string, withVideos: boolean) => void;
  onTrim: (id: string) => void;
  onRename: (id: string, name: string) => void;
  /** One of them was changed. */
  onChanged: () => void;
}

/** Dubbings on this computer, finished or not. */
export function DubRecent({ films, list, order, onFilm, disabled, onOpen, onRemove, onTrim, onRename, onChanged }: Props) {
  const [deleting, setDeleting] = useState<DubbingSummary | null>(null);
  const [renaming, setRenaming] = useState<DubbingSummary | null>(null);
  const [trimming, setTrimming] = useState<DubbingSummary | null>(null);
  const [chosenFilter, setFilter] = useState<StateGroup | "all">("all");
  const [typed, setTyped] = useState("");
  const [chosenKind, setKind] = useState<KindId>("all");
  const place = (entry: Entry) => {
    const places = (entry.film ? entry.rows.map(({ id }) => id) : [entry.item.id]).map((id) => order.indexOf(id));
    // A film without episodes was not used for long.
    return Math.min(order.length, ...places);
  };
  const everything: Entry[] = [
    ...films.map(({ film, rows }) => ({ film, rows, title: film.name, group: filmGroup(rows) })),
    ...list.map((item) => ({ film: null, item, title: item.title, group: groupOf(item) })),
  ].sort((a, b) => place(a) - place(b));
  const kinds = { all: everything.length, film: films.length, video: list.length };
  const kind = kinds[chosenKind] > 0 ? chosenKind : "all";
  const entries = everything.filter((entry) => kind === "all" || (kind === "film") === (entry.film !== null));
  const counts = { all: entries.length, waiting: 0, open: 0, done: 0 };
  for (const entry of entries) counts[entry.group]++;
  const filters = FILTERS.filter(({ id }) => counts[id] > 0);
  // Its last video may just have moved on.
  const filter = counts[chosenFilter] > 0 ? chosenFilter : "all";
  const searches = everything.length >= SEARCH_FROM;
  const wanted = searches ? plainText(typed.trim()) : "";
  const shown = entries.filter((entry) => (filter === "all" || entry.group === filter) && plainText(entry.title).includes(wanted));
  return (
    <section aria-label="Đã làm">
      <div className="mb-3 flex min-h-8 flex-wrap items-center gap-x-4 gap-y-2">
        <h2 className="mr-auto text-lg">Đã làm</h2>
        {films.length > 0 && list.length > 0 && <FilterChips filters={KINDS} counts={kinds} value={kind} onChange={setKind} />}
        {/* With "all" and one kind there is nothing to choose. */}
        {filters.length > 2 && <FilterChips filters={filters} counts={counts} value={filter} onChange={setFilter} />}
        {searches && <Input type="search" aria-label="Tìm video theo tên" placeholder="Tìm theo tên" className="h-8 w-44" value={typed} onChange={(e) => setTyped(e.target.value)} />}
      </div>
      {everything.length === 0 && <p className="text-muted-foreground text-sm">Video bạn lồng tiếng sẽ nằm ở đây, kể cả khi đang làm dở.</p>}
      {everything.length > 0 && shown.length === 0 && <p className="text-muted-foreground text-sm">Không có video nào tên như vậy.</p>}
      <ul className="grid grid-cols-[repeat(auto-fill,minmax(min(12rem,calc(50%-0.5rem)),1fr))] gap-4">
        {shown.map((entry) => {
          if (entry.film) {
            const { film, rows } = entry;
            return (
              <li key={film.id}>
                <DubFilmCard name={film.name} rows={rows} disabled={disabled} onOpen={() => onFilm(film.id)} />
              </li>
            );
          }
          const { item } = entry;
          return (
            <li key={item.id} className="group relative">
              <button
                type="button"
                disabled={disabled || item.problem !== null}
                onClick={() => onOpen(item.id)}
                className="bg-surface-elevated/70 hover:bg-surface-elevated hover:border-ring/40 focus-visible:ring-ring/50 studio-surface block w-full cursor-pointer rounded-2xl border p-2 text-left transition-[transform,border-color,background-color,box-shadow] duration-200 outline-none hover:-translate-y-0.5 focus-visible:ring-3 disabled:cursor-not-allowed disabled:hover:translate-y-0"
              >
                <span className="bg-muted text-muted-foreground relative grid aspect-video place-items-center overflow-hidden rounded-xl">
                  {item.picture ? (
                    <img
                      src={fileUrl(item.picture)}
                      alt=""
                      className="absolute inset-0 size-full object-cover transition-transform duration-300 ease-out group-hover:scale-[1.04]"
                    />
                  ) : (
                    <FilmSlateIcon className="size-8" />
                  )}
                  {item.seconds !== null && (
                    <span className="absolute right-1.5 bottom-1.5 rounded-md bg-black/75 px-1.5 py-0.5 text-[0.7rem] font-medium text-white tabular-nums backdrop-blur-xs">
                      {clock(item.seconds)}
                    </span>
                  )}
                </span>
                <span className="mt-2.5 block truncate px-1 font-medium">{item.title}</span>
                <span className="mt-0.5 flex items-center justify-between gap-2 px-1 pb-0.5 text-xs">
                  <span
                    className={cn(
                      "truncate font-medium",
                      item.problem ? "text-destructive" : item.exported && item.placesToWatch > 0 ? "text-warning" : item.exported ? "text-success" : item.waitsForReview ? "text-warning" : "text-muted-foreground",
                    )}
                  >
                    {stateOf(item)}
                  </span>
                  <span className="text-muted-foreground shrink-0 tabular-nums">{fileSize(item.bytes)}</span>
                </span>
              </button>
              <div className="absolute top-3.5 right-3.5 flex gap-1 opacity-0 transition-opacity duration-150 group-hover:opacity-100 focus-within:opacity-100">
                {item.freeable > 0 && (
                  <Button variant="secondary" size="icon-sm" className="shadow-sm" aria-label={`Dọn tệp nặng của ${item.title}`} title="Dọn tệp nặng" disabled={disabled} onClick={() => setTrimming(item)}>
                    <BroomIcon />
                  </Button>
                )}
                {item.problem === null && (
                  <Button variant="secondary" size="icon-sm" className="shadow-sm" aria-label={`${item.film ? "Đổi số tập của" : "Đổi tên"} ${item.title}`} title={item.film ? "Đổi số tập" : "Đổi tên"} disabled={disabled} onClick={() => setRenaming(item)}>
                    <PencilSimpleIcon />
                  </Button>
                )}
                <Button variant="secondary" size="icon-sm" className="shadow-sm" aria-label={`Xóa ${item.title}`} title="Xóa" disabled={disabled} onClick={() => setDeleting(item)}>
                  <TrashIcon />
                </Button>
              </div>
            </li>
          );
        })}
      </ul>

      {deleting && (
        <DubDeleteDialog
          key={deleting.id}
          id={deleting.id}
          name={deleting.title}
          damaged={deleting.problem !== null}
          onClose={() => setDeleting(null)}
          onDelete={(withVideos) => onRemove(deleting.id, withVideos)}
        />
      )}
      {renaming && (
        <DubRename dubbing={renaming} onClose={() => setRenaming(null)} onRename={(name) => onRename(renaming.id, name)} onChanged={onChanged} />
      )}
      {trimming && <DubTrimDialog name={trimming.title} bytes={trimming.freeable} onClose={() => setTrimming(null)} onTrim={() => onTrim(trimming.id)} />}
    </section>
  );
}
