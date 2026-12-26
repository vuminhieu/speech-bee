import { CaretDownIcon, type Icon } from "@phosphor-icons/react";
import { cn } from "cn";
import { type ReactNode, useEffect, useId, useRef } from "react";

interface Props {
  icon: Icon;
  name: string;
  /** What is chosen inside, told while it is closed too. */
  summary: string;
  open: boolean;
  onToggle: () => void;
  children: ReactNode;
}

/** A part of the options that can be closed. Put several into one frame. */
export function OptionSection({ icon: SectionIcon, name, summary, open, onToggle, children }: Props) {
  const id = useId();
  const section = useRef<HTMLElement>(null);
  const wasOpen = useRef(open);
  useEffect(() => {
    // Another one above may have closed, which moves this one out of sight.
    if (open && !wasOpen.current) section.current?.scrollIntoView({ block: "nearest" });
    wasOpen.current = open;
  }, [open]);
  return (
    <section ref={section} aria-label={name} className="border-t first:border-t-0">
      <h2 className="font-sans text-[0.9375rem] tracking-normal">
        <button
          type="button"
          aria-expanded={open}
          aria-controls={id}
          onClick={onToggle}
          className="hover:bg-muted/60 focus-visible:ring-ring/50 flex w-full cursor-pointer items-center gap-3 px-3.5 py-2.5 text-left outline-none focus-visible:ring-3 focus-visible:ring-inset"
        >
          <SectionIcon weight="fill" className="text-ring size-5 shrink-0" aria-hidden />
          <span className="min-w-0 flex-1">
            <span className="block font-medium">{name}</span>
            <span className="text-muted-foreground block truncate text-[0.8125rem] font-normal" title={summary}>
              {summary}
            </span>
          </span>
          <CaretDownIcon className={cn("text-muted-foreground size-4 shrink-0 transition-transform duration-200", open && "rotate-180")} aria-hidden />
        </button>
      </h2>
      <div id={id} hidden={!open} className="px-3.5 pt-1 pb-4">
        <div className="grid grid-cols-1 gap-4">{children}</div>
      </div>
    </section>
  );
}
