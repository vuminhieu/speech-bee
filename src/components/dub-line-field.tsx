import { CheckIcon, PencilSimpleIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import type { KeyboardEvent } from "react";
import type { useSavedText } from "@/hooks/use-saved-text";
import type { LineTextField } from "@/lib/unsaved-text";

interface Props {
  label: string;
  field: ReturnType<typeof useSavedText>;
  /** Marks whether this textarea edits the Vietnamese or original line text. */
  fieldKind?: LineTextField;
  /** The user wrote what is there. */
  edited?: boolean;
  /** Smaller, for the original words above the translation. */
  quiet?: boolean;
  /** Larger, for the one line that is worked on. */
  large?: boolean;
  /** Leads to the next line. Otherwise it is the next one in the list. */
  onNext?: () => void;
  lang?: string;
  placeholder?: string;
  className?: string;
}

/** Marks the fields that Enter goes through. */
const STOP = "data-line-stop";

/** The same field of the next line that is shown. */
function goToNext(field: HTMLTextAreaElement) {
  const stops = [...(field.closest("ol")?.querySelectorAll<HTMLTextAreaElement>(`[${STOP}]`) ?? [])];
  const next = stops[stops.indexOf(field) + 1];
  if (!next) return field.blur();
  next.focus();
  next.setSelectionRange(next.value.length, next.value.length);
  next.closest("li")?.scrollIntoView({ block: "nearest" });
}

/** Words of a line that can be changed. It looks like a field all the time, because plain text does not invite anyone to click it. */
export function DubLineField({ label, field, fieldKind, edited = false, quiet = false, large = false, onNext, lang, placeholder, className }: Props) {
  const { text, setText, save, restore, justSaved } = field;
  const onKeyDown = (e: KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.nativeEvent.isComposing) return;
    if (e.key === "Escape") restore();
    else if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      if (quiet || (large && !onNext)) e.currentTarget.blur();
      else if (onNext) {
        // The field goes away with its line, before it could lose the cursor.
        void save();
        onNext();
      }
      else goToNext(e.currentTarget);
    }
  };
  return (
    <div className={cn("group/field relative", className)}>
      <textarea
        {...(quiet || large ? {} : { [STOP]: "" })}
        data-line-field={fieldKind}
        aria-label={label}
        aria-description={edited ? "Bạn đã sửa câu này" : undefined}
        title={edited ? "Bạn đã sửa câu này. Bấm để sửa tiếp" : "Bấm để sửa"}
        lang={lang}
        rows={1}
        value={text}
        placeholder={placeholder}
        onChange={(e) => setText(e.target.value)}
        onBlur={() => void save()}
        onKeyDown={onKeyDown}
        className={cn(
          "bg-surface-elevated border-input/55 hover:border-input focus-visible:border-ring focus-visible:ring-ring/50 placeholder:text-muted-foreground block field-sizing-content w-full resize-none rounded-lg border py-1.5 pr-8 pl-2.5 transition-[border-color,box-shadow] duration-150 outline-none placeholder:text-sm focus-visible:ring-3",
          quiet ? "text-muted-foreground focus:text-foreground py-1 text-[0.8125rem]" : large ? "text-lg leading-snug" : "text-base",
        )}
      />
      <span
        aria-hidden
        className={cn(
          "text-muted-foreground group-hover/field:text-foreground pointer-events-none absolute top-0 right-2.5 grid place-items-center",
          quiet ? "h-7 [&_svg]:size-3.5" : "h-9.5 [&_svg]:size-4",
          edited && "text-ring group-hover/field:text-ring",
          justSaved && "text-success group-hover/field:text-success",
        )}
      >
        {justSaved ? <CheckIcon weight="bold" /> : <PencilSimpleIcon weight={edited ? "fill" : "regular"} />}
      </span>
      <span className="sr-only" role="status">
        {justSaved && "Đã lưu"}
      </span>
    </div>
  );
}
