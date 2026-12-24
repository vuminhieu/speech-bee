import { cn } from "cn";
import { useId } from "react";

interface Props<Id extends string> {
  label: string;
  /** Leaves the label to screen readers. */
  labelHidden?: boolean;
  options: { id: Id; name: string }[];
  value: Id;
  onChange: (value: Id) => void;
  className?: string;
}

/** A choice between a few options that are all in sight. */
export function SegmentedChoice<Id extends string>({ label, labelHidden = false, options, value, onChange, className }: Props<Id>) {
  const name = useId();
  return (
    <fieldset className={className}>
      <legend className={labelHidden ? "sr-only" : "mb-1.5 text-sm font-medium"}>{label}</legend>
      <div className="bg-background grid auto-cols-fr grid-flow-col gap-0.5 rounded-lg border p-0.5">
        {options.map((option) => (
          <label
            key={option.id}
            className={cn(
              "has-focus-visible:ring-ring/50 cursor-pointer rounded-[calc(var(--radius)-3px)] px-3 py-1.5 text-center text-sm whitespace-nowrap transition-colors has-focus-visible:ring-3",
              option.id === value ? "bg-accent text-accent-foreground font-medium" : "text-muted-foreground hover:text-foreground",
            )}
          >
            <input type="radio" name={name} className="sr-only" checked={option.id === value} onChange={() => onChange(option.id)} />
            {option.name}
          </label>
        ))}
      </div>
    </fieldset>
  );
}
