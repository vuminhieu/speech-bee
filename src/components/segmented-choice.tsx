import { cn } from "cn";
import { m } from "motion/react";
import { useId } from "react";
import { SPRING_SNAPPY } from "@/components/motion-primitives";

interface Props<Id extends string> {
  label: string;
  /** Leaves the label to screen readers. */
  labelHidden?: boolean;
  options: { id: Id; name: string }[];
  /** Null while nothing is chosen. */
  value: Id | null;
  onChange: (value: Id) => void;
  className?: string;
}

/** A choice between a few options with a spring-animated sliding active pill. */
export function SegmentedChoice<Id extends string>({ label, labelHidden = false, options, value, onChange, className }: Props<Id>) {
  const name = useId();
  const pillId = `seg-${name}`;
  return (
    <fieldset className={className}>
      <legend className={labelHidden ? "sr-only" : "mb-1.5 text-sm font-medium"}>{label}</legend>
      <div className="bg-background/90 grid auto-cols-fr grid-flow-col gap-0.5 rounded-lg border p-0.5 shadow-[inset_0_1px_2px_rgb(0_0_0/0.04)]">
        {options.map((option) => {
          const selected = option.id === value;
          return (
            <label
              key={option.id}
              className={cn(
                "has-focus-visible:ring-ring/50 relative cursor-pointer rounded-[calc(var(--radius)-4px)] px-1.5 py-1.5 text-center text-sm whitespace-nowrap transition-colors duration-150 has-focus-visible:ring-3",
                selected ? "text-accent-foreground font-medium" : "text-muted-foreground hover:text-foreground",
              )}
            >
              <input type="radio" name={name} className="sr-only" checked={selected} onChange={() => onChange(option.id)} />
              {selected && (
                <m.span
                  layoutId={pillId}
                  transition={SPRING_SNAPPY}
                  className="bg-accent border-ring/20 absolute inset-0 rounded-[calc(var(--radius)-4px)] border shadow-2xs"
                  aria-hidden
                />
              )}
              <span className="relative z-10">{option.name}</span>
            </label>
          );
        })}
      </div>
    </fieldset>
  );
}
