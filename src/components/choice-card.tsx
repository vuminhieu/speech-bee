import { CheckCircleIcon, type Icon } from "@phosphor-icons/react";
import { cn } from "cn";
import type { ReactNode } from "react";

interface Props {
  /** The same for all cards of one choice. */
  group: string;
  name: string;
  hint: string;
  icon?: Icon;
  /** Shows what the choice looks like. */
  picture: ReactNode;
  selected: boolean;
  onSelect: () => void;
}

/** One option of a choice that is easier to see than to describe. */
export function ChoiceCard({ group, name, hint, icon: ChoiceIcon, picture, selected, onSelect }: Props) {
  return (
    <label
      className={cn(
        "has-focus-visible:ring-ring/50 group cursor-pointer rounded-2xl border p-3 transition-[border-color,background-color,box-shadow,transform] duration-150 has-focus-visible:ring-3 active:scale-[0.98]",
        selected ? "border-ring bg-accent/45 shadow-(--shadow-surface)" : "bg-background/50 hover:bg-background/90 border-border",
      )}
    >
      <input type="radio" name={group} className="sr-only" checked={selected} onChange={onSelect} />
      {picture}
      <span className="mt-3 flex items-center gap-1.5 font-medium">
        {ChoiceIcon && <ChoiceIcon weight={selected ? "fill" : "regular"} className={cn("size-4", selected && "text-ring")} />}
        <span>{name}</span>
        {selected && <CheckCircleIcon weight="fill" className="text-ring ml-auto size-4" />}
      </span>
      <span className="text-muted-foreground mt-0.5 block text-xs leading-relaxed">{hint}</span>
    </label>
  );
}
