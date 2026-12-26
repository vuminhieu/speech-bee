import { useState } from "react";
import { RenameDialog } from "@/components/rename-dialog";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { RENAME_EFFECT } from "@/lib/dub-state";
import type { EpisodeOf } from "@/lib/dubbing-api";
import { setEpisode } from "@/lib/film-api";
import { baseName, errorMessage } from "@/lib/format";
import { episodeFrom } from "@/lib/video-names";

interface Props {
  dubbing: { id: string; title: string; video: string; film: EpisodeOf | null };
  onClose: () => void;
  onRename: (name: string) => void;
  /** An episode got another number. */
  onChanged: () => void;
}

/** A video gets another name, an episode of a film another number. Mount it only while it is open. */
export function DubRename({ dubbing, onClose, onRename, onChanged }: Props) {
  if (dubbing.film) return <EpisodeDialog id={dubbing.id} film={dubbing.film} onClose={onClose} onChanged={onChanged} />;
  return <RenameDialog title="Đổi tên bản lồng tiếng" effect={RENAME_EFFECT} name={dubbing.title} usual={baseName(dubbing.video)} onClose={onClose} onRename={onRename} />;
}

function EpisodeDialog({ id, film, onClose, onChanged }: { id: string; film: EpisodeOf } & Pick<Props, "onClose" | "onChanged">) {
  const [text, setText] = useState(film.episode);
  const [error, setError] = useState<string | null>(null);
  const episode = episodeFrom(text);
  const save = async () => {
    if (episode === null) return;
    try {
      if (episode !== film.episode) {
        await setEpisode(id, episode);
        onChanged();
      }
      onClose();
    } catch (e) {
      setError(errorMessage(e));
    }
  };
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent title="Đổi số tập">
        <DialogDescription className="text-muted-foreground mb-3 text-sm">
          Tập của phim “{film.name}”. Ghi 7, hoặc 7-8 khi một tệp có hai tập. {RENAME_EFFECT}
        </DialogDescription>
        <form
          onSubmit={(e) => {
            e.preventDefault();
            void save();
          }}
        >
          <Input
            autoFocus
            aria-label="Số tập"
            aria-invalid={error !== null}
            className="w-28 text-center font-semibold"
            value={text}
            maxLength={9}
            onFocus={(e) => e.target.select()}
            onChange={(e) => {
              setText(e.target.value);
              setError(null);
            }}
          />
          {error && (
            <p role="alert" className="text-destructive mt-2 text-sm">
              {error}
            </p>
          )}
          <div className="mt-5 flex justify-end gap-2">
            <Button type="button" variant="outline" onClick={onClose}>
              Để nguyên
            </Button>
            <Button type="submit" disabled={episode === null}>
              Đổi số tập
            </Button>
          </div>
        </form>
      </DialogContent>
    </Dialog>
  );
}
