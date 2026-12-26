import { cn } from "cn";

interface Props<Id extends string> {
  filters: readonly { id: Id; name: string }[];
  /** How many there are of each. */
  counts: Record<Id, number>;
  value: Id;
  onChange: (id: Id) => void;
}

/** Shows only one kind of what is in a list. */
export function FilterChips<Id extends string>({ filters, counts, value, onChange }: Props<Id>) {
  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {filters.map(({ id, name }) => (
        <button
          key={id}
          type="button"
          aria-pressed={value === id}
          onClick={() => onChange(id)}
          className={cn(
            "hover:bg-muted focus-visible:ring-ring/50 h-7 cursor-pointer rounded-full border px-2.5 text-[0.8125rem] whitespace-nowrap tabular-nums outline-none focus-visible:ring-3",
            value === id && "bg-accent text-accent-foreground hover:bg-accent border-transparent font-medium",
          )}
        >
          {name} {counts[id].toLocaleString("vi-VN")}
        </button>
      ))}
    </div>
  );
}
