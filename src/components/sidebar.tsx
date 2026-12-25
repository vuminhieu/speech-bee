import type { Icon } from "@phosphor-icons/react";
import { cn } from "cn";

export interface NavItem<Id extends string> {
  id: Id;
  label: string;
  icon: Icon;
  /** Something on this screen waits for the user. */
  notice?: string;
  /** How far the work on this screen is, 0 to 100. */
  percent?: number | null;
}

interface Props<Id extends string> {
  items: NavItem<Id>[];
  /** Stands apart from the others, at the bottom. */
  last: NavItem<Id>;
  current: Id;
  onNavigate: (id: Id) => void;
}

function NavButton<Id extends string>({ item, current, onNavigate }: { item: NavItem<Id>; current: boolean; onNavigate: (id: Id) => void }) {
  const { id, label, icon: ItemIcon, notice, percent = null } = item;
  return (
    <button
      type="button"
      aria-current={current ? "page" : undefined}
      onClick={() => onNavigate(id)}
      className={cn(
        "focus-visible:ring-ring/50 flex h-10 items-center gap-3 rounded-lg px-3 text-left outline-none focus-visible:ring-3",
        current ? "bg-card font-medium shadow-xs" : "text-muted-foreground hover:text-foreground hover:bg-muted",
      )}
    >
      <ItemIcon weight={current ? "fill" : "regular"} className={cn("size-5 shrink-0", current && "text-ring")} />
      <span className="whitespace-nowrap">{label}</span>
      {notice && <span role="img" aria-label={notice} className="hexagon bg-ring ml-auto h-3 w-2.5" />}
      {percent !== null && <span className="text-ring -mr-1.5 ml-auto text-xs font-semibold tabular-nums">{percent}%</span>}
    </button>
  );
}

export function Sidebar<Id extends string>({ items, last, current, onNavigate }: Props<Id>) {
  return (
    <aside className="flex w-60 shrink-0 flex-col px-3 py-5">
      <div className="mb-7 flex items-center gap-2.5 px-2">
        <Logo />
        <span className="font-heading text-lg font-semibold tracking-tight">Speech Bee</span>
      </div>
      <nav className="flex flex-1 flex-col gap-1">
        {items.map((item) => (
          <NavButton key={item.id} item={item} current={current === item.id} onNavigate={onNavigate} />
        ))}
        <span className="mt-auto" />
        <NavButton item={last} current={current === last.id} onNavigate={onNavigate} />
      </nav>
    </aside>
  );
}

function Logo() {
  return (
    <span className="hexagon bg-primary flex h-9 w-8 items-center justify-center gap-0.5" aria-hidden>
      {["h-1.5", "h-3", "h-4.5", "h-3", "h-1.5"].map((height, i) => (
        <span key={i} className={cn("bg-primary-foreground w-0.5 rounded-full", height)} />
      ))}
    </span>
  );
}
