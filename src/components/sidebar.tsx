import type { Icon } from "@phosphor-icons/react";
import { cn } from "cn";
import { m } from "motion/react";
import { SPRING_SNAPPY } from "@/components/motion-primitives";

export interface NavItem<Id extends string> {
  id: Id;
  label: string;
  icon: Icon;
  /** Optional group label for section organization. */
  group?: "create" | "tools";
  /** Keyboard shortcut hint (1..7). */
  shortcut?: string;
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

function NavButton<Id extends string>({
  item,
  current,
  onNavigate,
}: {
  item: NavItem<Id>;
  current: boolean;
  onNavigate: (id: Id) => void;
}) {
  const { id, label, icon: ItemIcon, notice, percent = null, shortcut } = item;
  return (
    <button
      type="button"
      aria-current={current ? "page" : undefined}
      title={shortcut ? `${label} (Ctrl + ${shortcut})` : label}
      onClick={() => onNavigate(id)}
      className={cn(
        "group focus-visible:ring-ring/50 relative flex h-10 cursor-pointer items-center gap-3 overflow-hidden rounded-xl px-3 text-left transition-colors duration-150 outline-none focus-visible:ring-3",
        current ? "text-foreground font-medium" : "text-muted-foreground hover:text-foreground hover:bg-muted/70",
      )}
    >
      {current && (
        <m.span
          layoutId="sidebar-active-pill"
          transition={SPRING_SNAPPY}
          className="bg-card studio-surface border-border/80 absolute inset-0 rounded-xl border"
          aria-hidden
        >
          <span className="bg-primary absolute top-2 bottom-2 left-0 w-[3px] rounded-r-full" />
        </m.span>
      )}
      <ItemIcon
        weight={current ? "fill" : "regular"}
        className={cn(
          "relative z-10 size-5 shrink-0 transition-transform duration-150 group-hover:scale-105",
          current && "text-ring",
        )}
      />
      <span className="relative z-10 truncate whitespace-nowrap">{label}</span>
      {notice && (
        <span
          role="img"
          aria-label={notice}
          title={notice}
          className="hexagon bg-primary relative z-10 ml-auto h-3 w-2.5 shrink-0 animate-pulse"
        />
      )}
      {percent !== null && (
        <span className="bg-accent text-accent-foreground relative z-10 ml-auto rounded-full px-1.5 py-0.5 text-[0.7rem] font-semibold tabular-nums">
          {percent}%
        </span>
      )}
      {percent !== null && (
        <span className="bg-border/60 absolute inset-x-3 bottom-0.5 z-10 h-[2px] overflow-hidden rounded-full" aria-hidden>
          <span
            className="bg-primary block h-full origin-left transition-transform duration-300 ease-out"
            style={{ transform: `scaleX(${Math.max(0.04, percent / 100)})` }}
          />
        </span>
      )}
    </button>
  );
}

export function Sidebar<Id extends string>({ items, last, current, onNavigate }: Props<Id>) {
  const createItems = items.filter((item) => item.group !== "tools");
  const toolItems = items.filter((item) => item.group === "tools");
  const busy = items.some((item) => item.percent !== null && item.percent !== undefined);

  return (
    <aside className="flex w-62 shrink-0 flex-col px-3.5 py-5">
      <div className="mb-6 flex items-center gap-3 px-2">
        <Logo active={busy} />
        <div className="min-w-0">
          <span className="font-heading block text-[1.125rem] leading-tight font-semibold tracking-tight">Speech Bee</span>
          <span className="text-muted-foreground block text-[0.72rem] leading-tight">Phòng thu giọng Việt</span>
        </div>
      </div>

      <nav aria-label="Điều hướng chính" className="flex flex-1 flex-col gap-5">
        <div className="flex flex-col gap-1">
          <p className="text-muted-foreground/80 px-3 pb-1 text-[0.6875rem] font-semibold tracking-wider uppercase">Sáng tạo</p>
          {createItems.map((item) => (
            <NavButton key={item.id} item={item} current={current === item.id} onNavigate={onNavigate} />
          ))}
        </div>

        {toolItems.length > 0 && (
          <div className="flex flex-col gap-1">
            <p className="text-muted-foreground/80 px-3 pb-1 text-[0.6875rem] font-semibold tracking-wider uppercase">Công cụ</p>
            {toolItems.map((item) => (
              <NavButton key={item.id} item={item} current={current === item.id} onNavigate={onNavigate} />
            ))}
          </div>
        )}

        <div className="mt-auto border-t pt-3">
          <NavButton item={last} current={current === last.id} onNavigate={onNavigate} />
        </div>
      </nav>
    </aside>
  );
}

function Logo({ active }: { active: boolean }) {
  const heights = ["h-1.5", "h-3", "h-4.5", "h-3", "h-1.5"];
  const delays = ["0ms", "120ms", "240ms", "120ms", "0ms"];
  return (
    <span
      className="hexagon bg-primary group relative flex h-9.5 w-8.5 shrink-0 items-center justify-center gap-0.5 shadow-(--shadow-primary) transition-transform duration-200 hover:scale-105"
      aria-hidden
    >
      {heights.map((height, i) => (
        <span
          key={i}
          style={active ? { animationDelay: delays[i] } : undefined}
          className={cn("bg-primary-foreground w-0.5 rounded-full transition-transform duration-200", height, active && "animate-eq-bar")}
        />
      ))}
    </span>
  );
}
