import { PaintBrushIcon, SpinnerIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { type PointerEvent, useEffect, useRef, useState } from "react";
import { SegmentedChoice } from "@/components/segmented-choice";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";
import { Slider } from "@/components/ui/slider";
import { areaBetween, bottomPercent, describeLook, fromPercent, HIGHEST, nudged, SIZES, type SubtitleLook, USUAL_COVER, USUAL_LOOK, withCover } from "@/lib/dub-look";
import { drawSubtitleSample, fileUrl } from "@/lib/dubbing-api";
import { clock, errorMessage } from "@/lib/format";

const SAMPLE = "Phụ đề tiếng Việt sẽ trông như thế này,\nkể cả khi câu dài hai dòng.";

const COLOURS: { id: SubtitleLook["colour"]; name: string }[] = [
  { id: "white", name: "Trắng" },
  { id: "yellow", name: "Vàng" },
];
const BEHIND: { id: SubtitleLook["behind"]; name: string }[] = [
  { id: "edges", name: "Viền đen" },
  { id: "box", name: "Nền đen mờ" },
];
const COVERS = [
  { id: "none", name: "Không che" },
  { id: "blur", name: "Làm mờ" },
  { id: "solid", name: "Nền đen" },
] as const;

interface Props {
  /** Path of the video the sample is taken from. Null while none is chosen. */
  video: string | null;
  /** Its length in seconds, when that is known. */
  seconds: number | null;
  look: SubtitleLook;
  onChange: (look: SubtitleLook) => void;
}

/** Opens a window where the subtitles are shown on a frame of the video, drawn exactly like in the finished one. */
export function DubLook({ video, seconds, look, onChange }: Props) {
  const [open, setOpen] = useState(false);
  return (
    <div>
      <Button variant="outline" size="sm" className="mt-2" disabled={video === null} onClick={() => setOpen(true)}>
        <PaintBrushIcon /> Kiểu chữ và che chữ có sẵn
      </Button>
      <p className="text-muted-foreground mt-1.5 text-sm">{video === null ? "Chọn video trước để xem thử cỡ, màu và vị trí." : `${describeLook(look)}.`}</p>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent title="Kiểu phụ đề" className="max-w-5xl">
          <DialogDescription className="sr-only">Xem trước phụ đề trên một khung hình của video</DialogDescription>
          {open && video !== null && <LookEditor video={video} seconds={seconds} look={look} onChange={onChange} />}
          <Button size="lg" className="mt-5 w-full" onClick={() => setOpen(false)}>
            Xong
          </Button>
        </DialogContent>
      </Dialog>
    </div>
  );
}

/** Its choices beside a frame of the video that shows them. */
export function LookEditor({ video, seconds, look, onChange }: Props & { video: string }) {
  const length = seconds ?? 600;
  const [at, setAt] = useState(Math.round(length * 0.3));
  const [sample, setSample] = useState<{ url: string | null; busy: boolean; error: string | null }>({ url: null, busy: true, error: null });
  const newest = useRef(0);
  /** Where the pointer went down, and the area drawn so far. */
  const [drawing, setDrawing] = useState<{ from: { x: number; y: number }; area: ReturnType<typeof areaBetween> } | null>(null);
  /** Width of the picture for a height of one. */
  const [shape, setShape] = useState(16 / 9);
  const picture = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const own = ++newest.current;
    setSample((before) => ({ ...before, busy: true }));
    // Sliders send many values, and each sample takes a moment.
    const timer = setTimeout(() => {
      drawSubtitleSample(video, look, at, SAMPLE).then(
        (path) => own === newest.current && setSample({ url: fileUrl(path), busy: false, error: null }),
        (e) => own === newest.current && setSample((before) => ({ ...before, busy: false, error: errorMessage(e) })),
      );
    }, 200);
    return () => clearTimeout(timer);
  }, [video, look, at]);

  const cover = look.cover;
  const shown = drawing?.area ?? cover;
  const point = (event: PointerEvent) => {
    const box = picture.current?.getBoundingClientRect();
    return box ? { x: (event.clientX - box.left) / box.width, y: (event.clientY - box.top) / box.height } : { x: 0, y: 0 };
  };

  return (
    <div className="grid gap-6 md:grid-cols-[minmax(0,1.6fr)_minmax(15rem,1fr)]">
      <div>
        <div
          ref={picture}
          // A tall video would push everything else out of the window.
          style={{ maxWidth: `calc(52vh * ${shape})` }}
          className={cn("relative mx-auto overflow-hidden rounded-xl bg-black select-none", !sample.url && "grid aspect-video place-items-center text-white/70", cover && "cursor-crosshair touch-none")}
          onPointerDown={(event) => {
            if (!cover || event.button !== 0) return;
            event.currentTarget.setPointerCapture(event.pointerId);
            const from = point(event);
            setDrawing({ from, area: areaBetween(from, from) });
          }}
          onPointerMove={(event) => drawing && setDrawing({ ...drawing, area: areaBetween(drawing.from, point(event)) })}
          onPointerUp={(event) => {
            if (!drawing) return;
            const area = areaBetween(drawing.from, point(event));
            // A mere click does not replace the area.
            if (area.width > 0.04 || area.height > 0.04) onChange(withCover(look, area));
            setDrawing(null);
          }}
          onPointerCancel={() => setDrawing(null)}
        >
          {sample.url ? <img src={sample.url} alt="Khung hình mẫu có phụ đề" draggable={false} onLoad={({ currentTarget: { naturalWidth, naturalHeight } }) => naturalHeight > 0 && setShape(naturalWidth / naturalHeight)} className="block w-full" /> : !sample.error && <SpinnerIcon className="size-8 animate-spin" />}
          {shown && sample.url && (
            <div
              role="slider"
              tabIndex={0}
              aria-label="Vùng che. Mũi tên để dời, Shift và mũi tên để đổi cỡ."
              aria-valuenow={Math.round(shown.y * 100)}
              aria-valuetext={`Cách mép trên ${Math.round(shown.y * 100)}%, cao ${Math.round(shown.height * 100)}%, rộng ${Math.round(shown.width * 100)}%`}
              className="border-ring focus-visible:ring-ring/60 absolute border-2 border-dashed outline-none focus-visible:ring-3"
              style={{ left: `${shown.x * 100}%`, top: `${shown.y * 100}%`, width: `${shown.width * 100}%`, height: `${shown.height * 100}%` }}
              onKeyDown={(event) => {
                const next = nudged(shown, event.key, event.shiftKey);
                if (!next) return;
                event.preventDefault();
                onChange(withCover(look, next));
              }}
            />
          )}
          {sample.busy && sample.url && <SpinnerIcon className="absolute top-3 right-3 size-5 animate-spin text-white drop-shadow" aria-label="Đang vẽ lại" />}
        </div>
        <div className="mt-3 flex items-center gap-3">
          <Slider aria-label="Chọn khung hình để xem" min={0} max={Math.max(1, Math.floor(length))} step={1} value={[at]} onValueChange={([next]) => setAt(next)} />
          <span className="text-muted-foreground w-16 shrink-0 text-right text-sm tabular-nums">{clock(at)}</span>
        </div>
        {sample.error && (
          <p role="alert" className="text-destructive mt-2 text-sm">
            {sample.error}
          </p>
        )}
        {cover && <p className="text-muted-foreground mt-2 text-sm">Kéo chuột trên hình để khoanh vùng cần che. Tìm một khung hình có chữ để khoanh cho đúng.</p>}
      </div>
      <div className="grid content-start gap-5">
        <SegmentedChoice label="Cỡ chữ" options={SIZES} value={String(look.size)} onChange={(size) => onChange(look.cover ? withCover({ ...look, size: Number(size) }, look.cover) : { ...look, size: Number(size) })} />
        <SegmentedChoice label="Màu chữ" options={COLOURS} value={look.colour} onChange={(colour) => onChange({ ...look, colour })} />
        <SegmentedChoice label="Quanh chữ" options={BEHIND} value={look.behind} onChange={(behind) => onChange({ ...look, behind })} />
        <div>
          <p className="mb-2 text-sm font-medium">Cách mép dưới {bottomPercent(look)}%</p>
          <Slider aria-label="Khoảng cách tới mép dưới" min={0} max={HIGHEST} step={1} value={[bottomPercent(look)]} onValueChange={([percent]) => onChange({ ...look, bottom: fromPercent(percent) })} />
        </div>
        <div>
          <SegmentedChoice
            label="Che chữ có sẵn trong hình"
            options={[...COVERS]}
            value={!cover ? "none" : cover.solid ? "solid" : "blur"}
            onChange={(kind) => onChange(withCover(look, kind === "none" ? null : (cover ?? USUAL_COVER), kind === "solid"))}
          />
          {cover && <p className="text-muted-foreground mt-1.5 text-sm">Vùng này được che suốt video, và phụ đề Việt nằm vào đó.</p>}
        </div>
        <Button variant="ghost" size="sm" className="justify-self-start" disabled={JSON.stringify(look) === JSON.stringify(USUAL_LOOK)} onClick={() => onChange(USUAL_LOOK)}>
          Trả về kiểu ban đầu
        </Button>
      </div>
    </div>
  );
}
