/** Pure keyboard shortcut decision table and element classifiers for `DubPlayer`. */

export type PlayerAction = { kind: "toggle" } | { kind: "step"; by: number } | { kind: "swallow" } | null;

/**
 * Category of the currently focused element:
 * - `none`: nothing interactive (`body`, headings, containers)
 * - `text`: `<textarea>`, text `<input>`, `[contenteditable]`
 * - `seek`: video seek bar (`[data-player-seek]`)
 * - `plays`: play/pause button, "Xem đoạn này", per-line timestamp buttons (`[data-player-plays]`)
 * - `button`: other buttons, checkboxes, `<summary>`, links
 * - `arrows`: radio buttons, non-seek sliders (volume, cover area), split-view separators
 * - `widget`: `<select>`, `[role="combobox"]`, `[role="tab"]`
 */
export type FocusKind = "none" | "text" | "seek" | "plays" | "button" | "arrows" | "widget";

/** Plain description of a focused DOM element so classification is testable without jsdom. */
export interface ElementDescriptor {
  tag: string;
  type?: string;
  role?: string | null;
  isContentEditable?: boolean;
  inPlayerSeek?: boolean;
  inPlayerPlays?: boolean;
}

/** Plain description of a candidate modal/popup element. */
export interface ModalCandidate {
  role?: string | null;
  visible: boolean;
  inPlayerPopover?: boolean;
}

export interface Press {
  code: string;
  keyCode: number;
  ctrl: boolean;
  shift: boolean;
  alt: boolean;
  meta: boolean;
  repeat: boolean;
  isComposing: boolean;
}

const MODAL_ROLES = new Set(["dialog", "alertdialog", "menu", "listbox"]);

/** True when a candidate element is a visible modal/menu/listbox that should block video shortcuts. */
export function isBlockingModal(candidate: ModalCandidate): boolean {
  if (!candidate.visible || candidate.inPlayerPopover) return false;
  return candidate.role != null && MODAL_ROLES.has(candidate.role);
}

/** Classifies a focused element from its tag, type, role, and `data-player-*` ancestry. */
export function focusKindOfDescriptor(desc: ElementDescriptor | null): FocusKind {
  if (!desc) return "none";
  const tag = desc.tag.toUpperCase();
  if (tag === "BODY" || tag === "HTML") return "none";

  if (tag === "TEXTAREA" || desc.isContentEditable) return "text";

  if (tag === "INPUT") {
    switch ((desc.type ?? "text").toLowerCase()) {
      case "radio":
        return "arrows";
      case "checkbox":
        return "button";
      case "range":
        return desc.inPlayerSeek ? "seek" : "arrows";
      case "button":
      case "submit":
      case "reset":
        return desc.inPlayerPlays ? "plays" : "button";
      default:
        return "text";
    }
  }

  if (desc.inPlayerSeek) return "seek";
  if (desc.inPlayerPlays) return "plays";

  if (tag === "SELECT") return "widget";
  const role = desc.role ?? null;
  if (role === "combobox" || role === "tab") return "widget";
  if (role === "radio" || role === "slider" || role === "separator" || role === "spinbutton") return "arrows";

  if (tag === "BUTTON" || tag === "A" || tag === "SUMMARY") return "button";
  if (role === "button" || role === "checkbox" || role === "switch" || role === "menuitem" || role === "option") return "button";

  return "none";
}

/** Decides what `DubPlayer` should do for a keydown event, or `null` to leave it to the browser/app. */
export function playerAction(press: Press, focus: FocusKind, modalOpen: boolean): PlayerAction {
  // 1. Never interrupt IME composition (Telex, Chinese, Japanese).
  if (press.isComposing || press.keyCode === 229) return null;

  // 2. Yield all shortcuts while a dialog, alertdialog, menu, or listbox is open.
  if (modalOpen) return null;

  // 3. Ctrl+Space or F8 toggles playback from anywhere, including inside text inputs.
  const isCtrlSpace = press.code === "Space" && press.ctrl && !press.shift && !press.alt && !press.meta;
  const isF8 = press.code === "F8" && !press.ctrl && !press.shift && !press.alt && !press.meta;
  if (isCtrlSpace || isF8) {
    return press.repeat ? { kind: "swallow" } : { kind: "toggle" };
  }

  // 4. Yield any remaining Ctrl/Alt/Meta combos (Ctrl+1..6, Ctrl+B, copy/paste, Alt+F4, etc.).
  if (press.ctrl || press.alt || press.meta) return null;

  // 5. Plain Space (without Shift).
  if (press.code === "Space") {
    if (press.shift) return null;
    if (focus === "none" || focus === "seek" || focus === "plays" || focus === "arrows") {
      return press.repeat ? { kind: "swallow" } : { kind: "toggle" };
    }
    return null;
  }

  // 6. ArrowLeft / ArrowRight (with optional Shift for 0.1s fine seeking).
  if (press.code === "ArrowLeft" || press.code === "ArrowRight") {
    if (focus === "none" || focus === "seek" || focus === "plays" || focus === "button") {
      const dir = press.code === "ArrowRight" ? 1 : -1;
      const step = press.shift ? 0.1 : 1;
      return { kind: "step", by: dir * step };
    }
    return null;
  }

  return null;
}
