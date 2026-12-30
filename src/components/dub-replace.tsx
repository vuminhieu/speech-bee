import { ArrowCounterClockwiseIcon, SpinnerIcon, XIcon } from "@phosphor-icons/react";
import { type ClipboardEvent, type FormEvent, useCallback, useDeferredValue, useMemo, useRef, useState } from "react";
import { DubFindResults } from "@/components/dub-find-results";
import { SegmentedChoice } from "@/components/segmented-choice";
import { TaskError } from "@/components/task-error";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import type { TextReplaceState } from "@/hooks/use-text-replace";
import {
  choicesAfterReplacementChange,
  type FindIn,
  findHits,
  hasAlphanumeric,
  type Hit,
  type HitChoices,
  isHitEnabled,
  isReplaceStale,
  isSameFindAndReplace,
  MAX_SEARCH_LENGTH,
  nextSearchText,
  remapChoicesAfterSingle,
  setAllHitChoices,
  swapsFor,
  toggleHitChoice,
  type UnreadableReason,
  unreadableReason,
  willExceedSearchLimit,
} from "@/lib/dub-find";
import type { DubLine } from "@/lib/dubbing-api";

const SCOPES: { id: FindIn; name: string }[] = [
  { id: "vi", name: "Lời Việt" },
  { id: "original", name: "Lời gốc" },
];

const count = (n: number) => n.toLocaleString("vi-VN");

interface Props {
  /** Raw `project.lines` (not `linesFor`), so shortened lines are never missed in Vietsub mode. */
  lines: DubLine[];
  /** Indices currently passing the active filter (for the "Đang bị lọc ẩn" badge). */
  visibleIndices: ReadonlySet<number>;
  readAloud: boolean;
  replace: TextReplaceState;
  onJump: (index: number) => void;
  onClose: () => void;
}

/** Safe find-and-replace panel with per-hit preview, selective checkboxes, single/batch replace, and undo. */
export function DubReplace({ lines, visibleIndices, readAloud, replace, onJump, onClose }: Props) {
  const [findIn, setFindIn] = useState<FindIn>("vi");
  const [find, setFind] = useState("");
  const [replacement, setReplacement] = useState("");
  const [findLimited, setFindLimited] = useState(false);
  const [replaceLimited, setReplaceLimited] = useState(false);
  const [matchCase, setMatchCase] = useState(true);
  /** Explicit per-hit choices (`true` = enabled, `false` = disabled). */
  const [choices, setChoices] = useState<HitChoices>(() => new Map());
  const [saveError, setSaveError] = useState(false);

  const latestFindRef = useRef(find);
  const latestReplacementRef = useRef(replacement);
  latestFindRef.current = find;
  latestReplacementRef.current = replacement;

  const deferredFind = useDeferredValue(find);
  const deferredReplacement = useDeferredValue(replacement);
  const stale = isReplaceStale(find, deferredFind, replacement, deferredReplacement);

  const hits = useMemo(
    () => findHits(lines, deferredFind, { in: findIn, matchCase, replacement: deferredReplacement }),
    [lines, deferredFind, findIn, matchCase, deferredReplacement],
  );

  const isSame = useMemo(
    () => findIn === "vi" && isSameFindAndReplace(deferredFind, deferredReplacement, matchCase, hits),
    [findIn, deferredFind, deferredReplacement, matchCase, hits],
  );

  const enabledHits = useMemo(
    () => (findIn === "vi" ? hits.filter((hit) => isHitEnabled(hit, choices)) : []),
    [findIn, hits, choices],
  );

  const unreadableLines = useMemo(() => {
    const reasons = new Map<number, UnreadableReason>();
    if (findIn !== "vi" || (readAloud ? hasAlphanumeric(deferredReplacement) : deferredReplacement.normalize("NFC").trim() !== "")) {
      return reasons;
    }
    const byLine = new Map<number, Hit[]>();
    for (const hit of enabledHits) {
      const list = byLine.get(hit.index);
      if (list) list.push(hit);
      else byLine.set(hit.index, [hit]);
    }
    for (const [index, lineHits] of byLine) {
      const line = lines[index];
      const reason = line ? unreadableReason(line, lineHits, deferredReplacement, readAloud) : null;
      if (reason) reasons.set(index, reason);
    }
    return reasons;
  }, [findIn, readAloud, deferredReplacement, enabledHits, lines]);

  const lineCount = useMemo(() => new Set(hits.map((hit) => hit.index)).size, [hits]);
  const fullPartCount = useMemo(() => hits.filter((hit) => hit.part === "full").length, [hits]);

  const toggle = useCallback((hit: Hit) => {
    setSaveError(false);
    setChoices((before) => toggleHitChoice(hit, before));
  }, []);

  const toggleAll = (checkAll: boolean) => {
    setSaveError(false);
    setChoices(setAllHitChoices(hits, checkAll));
  };

  const flagPasteLimit = (e: ClipboardEvent<HTMLInputElement>, setLimited: (limited: boolean) => void) => {
    const el = e.currentTarget;
    if (willExceedSearchLimit(el.value, el.selectionStart, el.selectionEnd, e.clipboardData.getData("text"))) {
      setLimited(true);
    }
  };

  const flagBeforeInputLimit = (e: FormEvent<HTMLInputElement>, setLimited: (limited: boolean) => void) => {
    const native = e.nativeEvent as InputEvent;
    if (typeof native.data !== "string" || !native.data) return;
    const el = e.currentTarget;
    if (willExceedSearchLimit(el.value, el.selectionStart, el.selectionEnd, native.data)) {
      setLimited(true);
    }
  };

  const replaceSelected = async () => {
    if (
      replace.busy ||
      stale ||
      isReplaceStale(latestFindRef.current, deferredFind, latestReplacementRef.current, deferredReplacement) ||
      isSame ||
      enabledHits.length === 0
    ) {
      return;
    }
    setSaveError(false);
    const swaps = swapsFor(lines, enabledHits, deferredReplacement);
    if (swaps.length === 0) return;
    const res = await replace.apply(lines, swaps, enabledHits.length);
    if (!res.ok) setSaveError(true);
  };

  const replaceOne = useCallback(
    async (hit: Hit) => {
      if (
        replace.busy ||
        stale ||
        isReplaceStale(latestFindRef.current, deferredFind, latestReplacementRef.current, deferredReplacement) ||
        isSame
      ) {
        return;
      }
      setSaveError(false);
      const swaps = swapsFor(lines, [hit], deferredReplacement);
      if (swaps.length === 0) return;
      const res = await replace.apply(lines, swaps, 1);
      if (!res.ok) {
        setSaveError(true);
        return;
      }
      if (res.now) {
        const afterHits = findHits(res.now.lines, deferredFind, { in: findIn, matchCase, replacement: deferredReplacement });
        setChoices((before) => remapChoicesAfterSingle(hits, hit, afterHits, before, deferredReplacement));
      }
    },
    [replace, stale, isSame, lines, deferredReplacement, deferredFind, findIn, matchCase, hits],
  );

  const allChecked = hits.length > 0 && enabledHits.length === hits.length;
  const someChecked = enabledHits.length > 0 && enabledHits.length < hits.length;
  const limitNotice = findLimited || (findIn === "vi" && replaceLimited);

  return (
    <section data-dub-replace="" role="region" aria-label="Tìm và thay" className="bg-surface-elevated mb-3 short:mb-2 flex min-h-0 shrink-0 flex-col gap-2.5 short:gap-1.5 rounded-xl border p-3 short:p-2">
      <div className="flex shrink-0 flex-wrap items-center gap-2 short:gap-1.5">
        <SegmentedChoice
          label="Phạm vi tìm"
          labelHidden
          options={SCOPES}
          value={findIn}
          onChange={(scope) => {
            setFindIn(scope);
            setChoices(new Map());
            setFindLimited(false);
            setReplaceLimited(false);
            setSaveError(false);
          }}
        />
        <div className="ml-auto flex items-center gap-1.5">
          {replace.canUndo && (
            <Button
              type="button"
              variant="outline"
              size="sm"
              disabled={replace.busy || replace.working}
              title={replace.working ? "Không hoàn tác được khi đang tạo video." : "Hoàn tác lần thay gần nhất"}
              onClick={replace.undo}
            >
              <ArrowCounterClockwiseIcon /> Hoàn tác
            </Button>
          )}
          <Button type="button" variant="ghost" size="icon-sm" aria-label="Đóng Tìm và thay" title="Đóng" onClick={onClose}>
            <XIcon />
          </Button>
        </div>
      </div>

      <div className={findIn === "vi" ? "grid shrink-0 grid-cols-1 gap-2 short:gap-1.5 @min-[18rem]/lines:grid-cols-2" : "grid shrink-0 grid-cols-1 gap-2 short:gap-1.5"}>
        <Input
          autoFocus
          maxLength={MAX_SEARCH_LENGTH}
          className="short:h-7 short:text-xs"
          aria-label={findIn === "vi" ? "Tìm trong lời Việt" : "Tìm trong lời gốc"}
          placeholder={findIn === "vi" ? "Tìm..." : "Tìm trong lời gốc..."}
          value={find}
          onPaste={(e) => flagPasteLimit(e, setFindLimited)}
          onBeforeInput={(e) => flagBeforeInputLimit(e, setFindLimited)}
          onChange={(e) => {
            const isComposing = Boolean((e.nativeEvent as { isComposing?: boolean }).isComposing);
            const next = nextSearchText(e.target.value, isComposing);
            latestFindRef.current = next.text;
            setFind(next.text);
            if (next.truncated) setFindLimited(true);
            else if (next.text.length < MAX_SEARCH_LENGTH) setFindLimited(false);
            setChoices(new Map());
            setSaveError(false);
          }}
          onCompositionEnd={(e) => {
            const next = nextSearchText(e.currentTarget.value, false);
            if (next.truncated) setFindLimited(true);
            else if (next.text.length < MAX_SEARCH_LENGTH) setFindLimited(false);
            if (next.text !== latestFindRef.current) {
              latestFindRef.current = next.text;
              setFind(next.text);
              setChoices(new Map());
              setSaveError(false);
            }
          }}
        />
        {findIn === "vi" && (
          <Input
            maxLength={MAX_SEARCH_LENGTH}
            className="short:h-7 short:text-xs"
            aria-label="Thay bằng"
            placeholder="Thay bằng..."
            value={replacement}
            onPaste={(e) => flagPasteLimit(e, setReplaceLimited)}
            onBeforeInput={(e) => flagBeforeInputLimit(e, setReplaceLimited)}
            onChange={(e) => {
              const isComposing = Boolean((e.nativeEvent as { isComposing?: boolean }).isComposing);
              const next = nextSearchText(e.target.value, isComposing);
              latestReplacementRef.current = next.text;
              setReplacement(next.text);
              if (next.truncated) setReplaceLimited(true);
              else if (next.text.length < MAX_SEARCH_LENGTH) setReplaceLimited(false);
              setChoices((before) => choicesAfterReplacementChange(before));
              setSaveError(false);
            }}
            onCompositionEnd={(e) => {
              const next = nextSearchText(e.currentTarget.value, false);
              if (next.truncated) setReplaceLimited(true);
              else if (next.text.length < MAX_SEARCH_LENGTH) setReplaceLimited(false);
              if (next.text !== latestReplacementRef.current) {
                latestReplacementRef.current = next.text;
                setReplacement(next.text);
                setChoices((before) => choicesAfterReplacementChange(before));
                setSaveError(false);
              }
            }}
          />
        )}
      </div>

      {limitNotice && (
        <p role="status" className="text-warning shrink-0 text-xs">
          Tối đa {count(MAX_SEARCH_LENGTH)} ký tự, phần dư đã bị bỏ.
        </p>
      )}

      <div className="flex shrink-0 flex-wrap items-center justify-between gap-x-2 gap-y-0.5 text-sm short:text-xs">
        <label className="flex shrink-0 cursor-pointer items-center gap-2 short:gap-1.5">
          <Checkbox
            checked={matchCase}
            onCheckedChange={(checked) => {
              setMatchCase(checked === true);
              setChoices(new Map());
              setSaveError(false);
            }}
          />
          Phân biệt hoa thường
        </label>
        <p aria-live="polite" className="text-muted-foreground text-xs short:text-[0.7rem] short:leading-tight tabular-nums">
          {deferredFind &&
            (hits.length === 0
              ? "Không tìm thấy"
              : `Tìm thấy ${count(hits.length)} chỗ trong ${count(lineCount)} câu${fullPartCount > 0 ? `, có ${count(fullPartCount)} chỗ ở bản đầy đủ` : ""}`)}
        </p>
      </div>

      {saveError && <TaskError message="Không lưu được thay đổi. Chưa có câu nào bị sửa." />}

      {findIn === "vi" && deferredFind !== "" && (
        <div className="flex shrink-0 flex-wrap items-center justify-between gap-x-1.5 gap-y-1 border-t pt-2.5 short:pt-1.5 text-sm short:text-[0.72rem]">
          {hits.length > 0 ? (
            <label className="flex shrink-0 cursor-pointer items-center gap-2 short:gap-1">
              <Checkbox
                checked={allChecked ? true : someChecked ? "indeterminate" : false}
                disabled={replace.busy}
                onCheckedChange={(checked) => toggleAll(checked === true)}
              />
              <span className="whitespace-nowrap tabular-nums">
                Chọn tất cả ({count(enabledHits.length)}/{count(hits.length)})
              </span>
            </label>
          ) : (
            <span className="text-muted-foreground text-xs">Không tìm thấy</span>
          )}
          <div className="ml-auto flex items-center gap-2 short:gap-1">
            {isSame && <span className="text-muted-foreground text-xs">Chữ thay giống chữ cần tìm.</span>}
            <Button
              type="button"
              variant="default"
              size="sm"
              className="short:h-6 short:px-1.5 short:text-[0.72rem]"
              disabled={replace.busy || stale || hits.length === 0 || isSame || enabledHits.length === 0}
              onClick={() => void replaceSelected()}
            >
              {replace.busy ? (
                <>
                  <SpinnerIcon className="animate-spin" /> Đang lưu…
                </>
              ) : hits.length > 0 && enabledHits.length === 0 ? (
                "Chọn ít nhất 1 chỗ để thay"
              ) : enabledHits.length > 0 ? (
                `Thay ${count(enabledHits.length)} chỗ đã chọn`
              ) : (
                "Thay"
              )}
            </Button>
          </div>
        </div>
      )}

      {deferredFind !== "" && hits.length > 0 && (
        <DubFindResults
          key={`${findIn}|${deferredFind}|${matchCase}`}
          hits={hits}
          findIn={findIn}
          replacement={deferredReplacement}
          choices={choices}
          visibleIndices={visibleIndices}
          unreadableLines={unreadableLines}
          readAloud={readAloud}
          busy={replace.busy}
          stale={stale}
          isSame={isSame}
          onToggle={toggle}
          onJump={onJump}
          onReplaceOne={replaceOne}
        />
      )}
    </section>
  );
}
