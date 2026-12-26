import { FilmSlateIcon } from "@phosphor-icons/react";
import { DUB_PICTURE_HEIGHT } from "@/lib/dub-layout";
import { fileUrl } from "@/lib/dubbing-api";

/** A frame of the video, as large as it was while the video was prepared. */
export function DubPicture({ path }: { path: string | null }) {
  return (
    <div className="relative mx-auto grid aspect-video w-full place-items-center overflow-hidden rounded-xl bg-black text-white/60" style={{ maxWidth: `calc(${DUB_PICTURE_HEIGHT} * 16 / 9)` }}>
      {path ? <img src={fileUrl(path)} alt="" className="absolute inset-0 size-full object-contain" /> : <FilmSlateIcon className="size-12" />}
    </div>
  );
}
