import { type Icon, SidebarSimpleIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { m } from "motion/react";
import { SPRING_SNAPPY } from "@/components/motion-primitives";

export interface NavItem<Id extends string> {
  id: Id;
  label: string;
  icon: Icon;
  /** Optional group label for section organization. */
  group?: "create" | "tools";
  /** Keyboard shortcut hint (1..6). */
  shortcut?: string;
  /** Something on this screen waits for the user. */
  notice?: string;
  /** How far the work on this screen is, 0 to 100. */
  percent?: number | null;
  disabled?: boolean;
}

interface Props<Id extends string> {
  items: NavItem<Id>[];
  /** Stands apart from the others, at the bottom. */
  last: NavItem<Id>;
  /** Not a screen: looks for a new version, or shows the one found. */
  update: NavItem<"update">;
  onUpdate: () => void;
  current: Id;
  onNavigate: (id: Id) => void;
  /** Shows only the icons. */
  narrow: boolean;
  onNarrow: (narrow: boolean) => void;
}

const BUTTON =
  // Nothing is cut off here: the highlight slides in from the button before.
  "group focus-visible:ring-ring/50 relative flex h-10 cursor-pointer items-center gap-3 rounded-xl px-3 text-left transition-colors duration-250 outline-none focus-visible:ring-3";
const FOLDED = "text-clip opacity-0";
/** Text that makes room when only the icons are shown. It stays there for screen readers. */
const FOLDING = "min-w-0 truncate whitespace-nowrap transition-opacity duration-250";
const QUIET = "text-muted-foreground hover:text-foreground hover:bg-muted/70";

function NavButton<Id extends string>({
  item,
  current,
  narrow,
  onNavigate,
}: {
  item: NavItem<Id>;
  current: boolean;
  narrow: boolean;
  onNavigate: (id: Id) => void;
}) {
  const { id, label, icon: ItemIcon, notice, percent = null, shortcut, disabled } = item;
  return (
    <button
      type="button"
      aria-current={current ? "page" : undefined}
      title={shortcut ? `${label} (Ctrl + ${shortcut})` : label}
      disabled={disabled}
      onClick={() => onNavigate(id)}
      className={cn(
        BUTTON,
        current ? "text-foreground font-medium" : QUIET,
        "disabled:pointer-events-none disabled:opacity-60",
      )}
    >
      {current && (
        <m.span
          layoutId="sidebar-active-pill"
          transition={SPRING_SNAPPY}
          className="bg-card studio-surface border-border/80 absolute inset-0 -z-10 rounded-xl border"
          aria-hidden
        >
          <span className="bg-primary absolute top-2 bottom-2 left-0 w-[3px] rounded-r-full" />
        </m.span>
      )}
      <ItemIcon
        weight={current ? "fill" : "regular"}
        className={cn(
          "relative z-10 size-5 shrink-0 transition-[transform,color] duration-250 ease-glide group-hover:scale-110 group-active:scale-95",
          current && "text-ring",
        )}
      />
      <span className={cn(FOLDING, "relative z-10", narrow && FOLDED)}>{label}</span>
      {notice && (
        <span
          role="img"
          aria-label={notice}
          title={notice}
          className={cn("hexagon bg-primary z-10 h-3 w-2.5 shrink-0 animate-pulse", narrow ? "absolute top-1 right-1" : "relative ml-auto")}
        />
      )}
      {percent !== null && (
        <span className={cn(
            "bg-accent text-accent-foreground z-10 rounded-full font-semibold tabular-nums",
            narrow ? "absolute top-0.5 right-0.5 px-1 text-[0.625rem]" : "relative ml-auto px-1.5 py-0.5 text-[0.7rem]",
          )}>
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

export function Sidebar<Id extends string>({ items, last, update, onUpdate, current, onNavigate, narrow, onNarrow }: Props<Id>) {
  const createItems = items.filter((item) => item.group !== "tools");
  const toolItems = items.filter((item) => item.group === "tools");
  const busy = items.some((item) => item.percent !== null && item.percent !== undefined);

  return (
    <aside className={cn("flex shrink-0 flex-col overflow-x-hidden overflow-y-auto px-3.5 py-5 transition-[width] duration-350 ease-glide", narrow ? "w-18" : "w-70")}>
      <div className="mb-6 flex items-center gap-3 pl-1.25">
        <Logo active={busy} />
        <div className={cn(FOLDING, narrow && FOLDED)}>
          <span className="font-heading block text-[1.125rem] leading-tight font-semibold tracking-tight">Speech Bee</span>
          <span className="text-muted-foreground block text-[0.72rem] leading-tight">Phòng thu giọng Việt</span>
        </div>
      </div>

      <nav aria-label="Điều hướng chính" className="isolate flex flex-1 flex-col gap-5">
        <div className="flex flex-col gap-1">
          <GroupName name="Sáng tạo" narrow={narrow} />
          {createItems.map((item) => (
            <NavButton key={item.id} item={item} current={current === item.id} narrow={narrow} onNavigate={onNavigate} />
          ))}
        </div>

        {toolItems.length > 0 && (
          <div className={cn("flex flex-col gap-1 border-t transition-[padding,border-color] duration-350 ease-glide", narrow ? "pt-3" : "border-transparent")}>
            <GroupName name="Công cụ" narrow={narrow} />
            {toolItems.map((item) => (
              <NavButton key={item.id} item={item} current={current === item.id} narrow={narrow} onNavigate={onNavigate} />
            ))}
          </div>
        )}

        <div className="mt-auto flex flex-col gap-1 border-t pt-3">
          <button
            type="button"
            aria-expanded={!narrow}
            aria-label="Thanh bên đầy đủ"
            title={`${narrow ? "Mở rộng" : "Thu gọn"} thanh bên (Ctrl + B)`}
            onClick={() => onNarrow(!narrow)}
            className={cn(BUTTON, QUIET)}
          >
            <SidebarSimpleIcon className="size-5 shrink-0" />
            <span className={cn(FOLDING, narrow && FOLDED)}>Thu gọn</span>
          </button>
          <NavButton item={update} current={false} narrow={narrow} onNavigate={onUpdate} />
          <NavButton item={last} current={current === last.id} narrow={narrow} onNavigate={onNavigate} />
        </div>
      </nav>
    </aside>
  );
}

function GroupName({ name, narrow }: { name: string; narrow: boolean }) {
  return (
    <div className={cn("grid transition-[grid-template-rows,opacity] duration-350 ease-glide", narrow ? "grid-rows-[0fr] opacity-0" : "grid-rows-[1fr]")}>
      <p className="text-muted-foreground/80 overflow-hidden px-3 text-[0.6875rem] font-semibold tracking-wider whitespace-nowrap uppercase">
        <span className="block pb-1">{name}</span>
      </p>
    </div>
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
