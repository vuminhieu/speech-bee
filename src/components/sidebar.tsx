import { type Icon, MoonIcon, SunIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import type { Theme } from "@/hooks/use-theme";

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
  current: Id;
  onNavigate: (id: Id) => void;
  theme: Theme;
  onToggleTheme: () => void;
}

export function Sidebar<Id extends string>({ items, current, onNavigate, theme, onToggleTheme }: Props<Id>) {
  const ThemeIcon = theme === "dark" ? SunIcon : MoonIcon;
  return (
    <aside className="flex w-60 shrink-0 flex-col px-3 py-5">
      <div className="mb-7 flex items-center gap-2.5 px-2">
        <Logo />
        <span className="font-heading text-lg font-semibold tracking-tight">Speech Bee</span>
      </div>
      <nav className="flex flex-col gap-1">
        {items.map(({ id, label, icon: ItemIcon, notice, percent = null }) => (
          <button
            key={id}
            type="button"
            aria-current={current === id ? "page" : undefined}
            onClick={() => onNavigate(id)}
            className={cn(
              "focus-visible:ring-ring/50 flex h-10 items-center gap-3 rounded-lg px-3 text-left outline-none focus-visible:ring-3",
              current === id ? "bg-card font-medium shadow-xs" : "text-muted-foreground hover:text-foreground hover:bg-muted",
            )}
          >
            <ItemIcon weight={current === id ? "fill" : "regular"} className={cn("size-5 shrink-0", current === id && "text-ring")} />
            <span className="whitespace-nowrap">{label}</span>
            {notice && <span role="img" aria-label={notice} className="hexagon bg-ring ml-auto h-3 w-2.5" />}
            {percent !== null && <span className="text-ring -mr-1.5 ml-auto text-xs font-semibold tabular-nums">{percent}%</span>}
          </button>
        ))}
      </nav>
      <button
        type="button"
        onClick={onToggleTheme}
        className="text-muted-foreground hover:text-foreground hover:bg-muted focus-visible:ring-ring/50 mt-auto flex h-10 items-center gap-3 rounded-lg px-3 text-sm outline-none focus-visible:ring-3"
      >
        <ThemeIcon className="size-5" />
        {theme === "dark" ? "Dùng nền sáng" : "Dùng nền tối"}
      </button>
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
