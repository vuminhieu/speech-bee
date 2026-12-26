import { WarningIcon, XIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { type KeyboardEvent, useId, useRef } from "react";
import { SegmentedChoice } from "@/components/segmented-choice";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { VideoAdds } from "@/lib/dubbing-api";
import type { Film } from "@/lib/film-api";
import { baseName, fileName } from "@/lib/format";
import { filmFolderName, finishedName, isFilm, missingEpisodes, type Naming, problemsOf } from "@/lib/new-film";
import { digitsFor, episodeFrom, episodeTitle } from "@/lib/video-names";

const KINDS = [
  { id: "film", name: "Một bộ phim" },
  { id: "videos", name: "Các video riêng" },
] as const;

interface NameProps {
  naming: Naming;
  /** The film that gets more episodes. */
  known: Film | null;
  disabled: boolean;
  onChange: (part: Partial<Naming>) => void;
}

/** Whether the videos are one film, and what that is called. */
export function DubFilmName({ naming, known, disabled, onChange }: NameProps) {
  const id = useId();
  if (known) {
    return (
      <div>
        <p className="text-muted-foreground text-sm">Thêm vào phim</p>
        <p className="text-lg font-semibold [overflow-wrap:anywhere]">{known.name}</p>
        <p className="text-muted-foreground mt-1 text-sm">Đã điền sẵn giọng, kiểu phụ đề và tên riêng của phim. Đổi ở đây chỉ áp dụng cho các tập đang thêm.</p>
        <Button variant="outline" size="sm" className="mt-2.5" disabled={disabled} onClick={() => onChange({ known: null })}>
          Không phải phim này
        </Button>
      </div>
    );
  }
  const folder = filmFolderName(naming.film);
  return (
    <div className="grid content-start gap-3">
      <SegmentedChoice label="Những video này là" labelHidden options={[...KINDS]} value={naming.asFilm ? "film" : "videos"} onChange={(kind) => onChange({ asFilm: kind === "film" })} />
      {naming.asFilm ? (
        <div>
          <label htmlFor={id} className="mb-1 block text-sm font-medium">
            Tên phim
          </label>
          <Input
            id={id}
            aria-describedby={`${id}-about`}
            className="h-10 text-base font-medium md:text-base"
            value={naming.film}
            placeholder="Ví dụ: Đường Về"
            maxLength={150}
            disabled={disabled}
            spellCheck={false}
            onChange={(e) => onChange({ film: e.target.value, filmTyped: true })}
          />
          <p id={`${id}-about`} className="text-muted-foreground mt-1.5 text-sm">
            {folder ? (
              <>
                Video mới nằm trong thư mục <span className="text-foreground">{folder}</span>, cạnh các tập gốc.
              </>
            ) : (
              "Tên này dùng cho cả phim và tên tệp của từng tập."
            )}
          </p>
        </div>
      ) : (
        <p className="text-muted-foreground text-sm">Mỗi video có tên riêng, tệp mới nằm cạnh tệp gốc.</p>
      )}
    </div>
  );
}

interface Props {
  videos: string[];
  naming: Naming;
  known: Film | null;
  /** Episodes that film has already. */
  taken: string[];
  adds: VideoAdds;
  /** The one shown beside the options. */
  shown: string | null;
  disabled: boolean;
  onShow: (video: string) => void;
  onRemove: (video: string) => void;
  onRemoveAll: () => void;
  onChange: (part: Partial<Naming>) => void;
  /** The user is done with the numbers for now, so the videos can be put in order. */
  onSort: () => void;
}

/** Numbers or names of several videos, and what their finished files will be called. */
export function DubNewVideos({ videos, naming, known, taken, adds, shown, disabled, onShow, onRemove, onRemoveAll, onChange, onSort }: Props) {
  const id = useId();
  const list = useRef<HTMLTableSectionElement>(null);
  const areEpisodes = isFilm(videos, naming);
  const problems = problemsOf(videos, naming, taken);
  const numbers = videos.flatMap((video) => episodeFrom(naming.episodes[video] ?? "") ?? []);
  const digits = known?.digits ?? digitsFor(numbers);
  const missing = areEpisodes ? missingEpisodes([...numbers, ...taken]) : [];
  const film = known?.name ?? naming.film;

  const titleOf = (video: string) => {
    if (!areEpisodes) return naming.names[video]?.trim() || null;
    return episodeTitle(film.trim() || "Tên phim", episodeFrom(naming.episodes[video] ?? "") ?? "", digits);
  };
  /** Enter goes to the next field, like in a list on paper. */
  const goOn = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key !== "Enter") return;
    event.preventDefault();
    const fields = [...(list.current?.querySelectorAll("input") ?? [])];
    fields[fields.indexOf(event.currentTarget) + (event.shiftKey ? -1 : 1)]?.focus();
  };

  return (
    <div className="@container">
      <div className="mb-2 flex min-h-8 items-center gap-3">
        <h2 className="shrink-0 text-lg">
          {videos.length} {areEpisodes ? "tập" : "video"}
        </h2>
        {missing.length > 0 && (
          <p className="text-muted-foreground min-w-0 text-sm">
            Không thấy tập {missing.slice(0, 5).join(", ")}
            {missing.length > 5 && ` và ${missing.length - 5} tập khác`}. Vẫn làm được, thêm vào sau.
          </p>
        )}
        <Button variant="ghost" size="sm" className="ml-auto shrink-0" disabled={disabled} onClick={onRemoveAll}>
          Bỏ hết
        </Button>
      </div>
      <table className="w-full table-fixed border-collapse text-left">
        <thead className="text-muted-foreground text-sm">
          <tr>
            <th className={cn("pb-1.5 pl-1 font-medium", areEpisodes ? "w-24" : "w-[34%]")}>{areEpisodes ? "Tập" : "Tên"}</th>
            <th className={cn("hidden pb-1.5 pl-2 font-medium @xl:table-cell", areEpisodes ? "w-[34%]" : "w-[26%]")}>Video gốc, giữ nguyên tên</th>
            <th className="pb-1.5 pl-2 font-medium">Tệp mới</th>
            <th className="w-10">
              <span className="sr-only">Bỏ</span>
            </th>
          </tr>
        </thead>
        <tbody
          ref={list}
          // Not while going from one number to the next: the fields would jump about.
          onBlur={(e) => !e.currentTarget.contains(e.relatedTarget) && areEpisodes && onSort()}
        >
          {videos.map((video, index) => {
            const problem = problems.get(video);
            const about = `${id}-${index}`;
            const original = (
              <button
                type="button"
                aria-pressed={video === shown}
                title={`${video}\nBấm để xem thử trên video này`}
                onClick={() => onShow(video)}
                className="text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 block w-full cursor-pointer truncate rounded-md px-2 py-1 text-left outline-none focus-visible:ring-3 @xl:py-2"
              >
                {fileName(video)}
              </button>
            );
            return (
              <tr key={video} className={cn("border-t", video === shown && "bg-accent/50")}>
                <td className="py-1.5 pr-1 pl-1">
                  <Input
                    aria-label={`${areEpisodes ? "Số tập" : "Tên"} của ${fileName(video)}`}
                    aria-describedby={about}
                    aria-invalid={problem !== undefined}
                    className={cn("bg-background", areEpisodes && "w-20 text-center font-semibold tabular-nums", problem && "border-warning bg-warning-soft dark:bg-warning-soft aria-invalid:border-warning dark:aria-invalid:border-warning aria-invalid:ring-0 aria-invalid:focus-visible:ring-3")}
                    value={(areEpisodes ? naming.episodes[video] : naming.names[video]) ?? ""}
                    placeholder={areEpisodes ? "?" : baseName(video)}
                    maxLength={areEpisodes ? 9 : 200}
                    disabled={disabled}
                    spellCheck={false}
                    onKeyDown={goOn}
                    onFocus={(e) => areEpisodes && e.target.select()}
                    onChange={(e) => {
                      const field = areEpisodes ? "episodes" : "names";
                      onChange({ [field]: { ...naming[field], [video]: e.target.value } });
                    }}
                  />
                </td>
                <td className="hidden p-0 @xl:table-cell">{original}</td>
                <td id={about} className="px-2">
                  <div className="-mx-2 text-sm @xl:hidden">{original}</div>
                  {problem ? (
                    <span className="text-warning flex items-start gap-1.5 text-sm">
                      <WarningIcon weight="fill" className="mt-0.5 size-3.5 shrink-0" aria-hidden /> {problem}
                    </span>
                  ) : (
                    <span className="line-clamp-2 [overflow-wrap:anywhere]">{finishedName(titleOf(video), video, adds)}</span>
                  )}
                </td>
                <td>
                  <Button variant="ghost" size="icon-sm" disabled={disabled} aria-label={`Bỏ ${fileName(video)}`} title="Bỏ video này" onClick={() => onRemove(video)}>
                    <XIcon />
                  </Button>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
