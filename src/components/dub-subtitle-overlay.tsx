/**
 * Preview overlay for subtitles and cover box inside `DubPlayer`.
 * Sizes itself to the actual video picture (excluding letterbox black bars) via CSS container queries
 * so text size, position, outline/box, and cover match the exported ffmpeg/libass render.
 */
import type { CSSProperties } from "react";
import { type Cover, PARTS, previewCoverMetrics, previewSubtitleMarginCss, previewTextMetrics, type SubtitleLook } from "@/lib/dub-look";
import type { Cue } from "@/lib/dubbing-api";

export type OverlayMode = "styled" | "simple" | "none";

export interface DubSubtitleOverlayProps {
  /** Active cue to show at the current video frame, or null when silent. */
  cue: Cue | null;
  /** Subtitle look and cover settings (used when `mode === "styled"`). */
  look: SubtitleLook;
  /** Natural video aspect ratio (`videoWidth / videoHeight`). Null hides the overlay until metadata loads. */
  ratio: number | null;
  /** `"styled"` for burned-in subtitles, `"simple"` for soft subtitles / review-only, `"none"` to hide all. */
  mode: OverlayMode;
  /** Temporarily hides the cover box in preview without changing export settings. */
  coverHidden?: boolean;
  /** False when the project has no subtitle cues, matching export which omits the cover box. */
  allowCover?: boolean;
}

const cqh = (parts: number) => `${(parts / PARTS) * 100}cqh`;

function styledStyles(look: SubtitleLook): { wrapperStyle: CSSProperties; textStyle: CSSProperties } {
  const m = previewTextMetrics(look);
  const sideMargin = previewSubtitleMarginCss(m.paddingParts);
  // Flex alignment avoids stray inline-block baseline gaps below the subtitle box.
  const wrapperStyle: CSSProperties = {
    position: "absolute",
    left: sideMargin,
    right: sideMargin,
    bottom: cqh(m.bottomParts),
    display: "flex",
    justifyContent: "center",
  };
  const textStyle: CSSProperties = {
    fontFamily: "Arial, sans-serif",
    fontSize: cqh(m.fontSizeParts),
    lineHeight: cqh(m.lineHeightParts),
    color: m.colour,
    textAlign: "center",
    ...(m.background !== null
      ? {
          backgroundColor: m.background,
          padding: cqh(m.paddingParts),
        }
      : {
          WebkitTextStroke: `${cqh(m.strokeParts)} #000000`,
          paintOrder: "stroke fill",
        }),
  };
  return { wrapperStyle, textStyle };
}

function coverStyle(cover: Cover): CSSProperties {
  const m = previewCoverMetrics(cover);
  const blur = `${m.blurCqh}cqh`;
  return {
    position: "absolute",
    left: `${m.leftPercent}%`,
    top: `${m.topPercent}%`,
    width: `${m.widthPercent}%`,
    height: `${m.heightPercent}%`,
    ...(m.solid
      ? { backgroundColor: "#000000" }
      : {
          backdropFilter: `blur(${blur})`,
          WebkitBackdropFilter: `blur(${blur})`,
        }),
  };
}

/** Draws subtitles and optional cover box inside the actual video picture bounds. */
export function DubSubtitleOverlay({ cue, look, ratio, mode, coverHidden = false, allowCover = true }: DubSubtitleOverlayProps) {
  if (mode === "none" || ratio === null || !Number.isFinite(ratio) || ratio <= 0) {
    return null;
  }

  const text = cue?.text.trim() ? cue.text : null;
  const showCover = mode === "styled" && allowCover && look.cover !== null && !coverHidden && (!look.cover.timed || text !== null);

  if (!text && !showCover) {
    return null;
  }

  const styled = mode === "styled" && text ? styledStyles(look) : null;

  return (
    <div aria-hidden="true" className="pointer-events-none absolute inset-0 select-none [container-type:size]">
      <div
        className="overflow-hidden"
        style={{
          position: "absolute",
          inset: 0,
          margin: "auto",
          containerType: "size",
          width: `min(100cqw, 100cqh * ${ratio})`,
          height: `min(100cqh, 100cqw / ${ratio})`,
        }}
      >
        {showCover && look.cover && <div data-subtitle-cover="" style={coverStyle(look.cover)} />}
        {text && mode === "simple" && (
          <p className="absolute inset-x-[8%] bottom-[5%] text-center text-lg font-medium whitespace-pre-line text-balance text-white [text-shadow:0_0_4px_#000,0_1px_3px_#000]">
            {text}
          </p>
        )}
        {text && styled && (
          <div style={styled.wrapperStyle}>
            <span className="max-w-full whitespace-pre-line text-balance [overflow-wrap:break-word]" style={styled.textStyle}>
              {text}
            </span>
          </div>
        )}
      </div>
    </div>
  );
}
