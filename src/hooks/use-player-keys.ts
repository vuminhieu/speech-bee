import { type RefObject, useEffect, useRef } from "react";
import { type FocusKind, focusKindOfDescriptor, isBlockingModal, playerAction } from "@/lib/player-keys";

const MODAL_SELECTOR = '[role="dialog"],[role="alertdialog"],[role="menu"],[role="listbox"]';

function isModalOpen(): boolean {
  for (const el of document.querySelectorAll(MODAL_SELECTOR)) {
    if (
      el instanceof HTMLElement &&
      isBlockingModal({
        role: el.getAttribute("role"),
        visible: el.checkVisibility(),
        inPlayerPopover: el.closest("[data-player-popover]") !== null,
      })
    ) {
      return true;
    }
  }
  return false;
}

function focusKindOf(el: Element | null): FocusKind {
  if (!el) return "none";
  return focusKindOfDescriptor({
    tag: el.tagName,
    type: el instanceof HTMLInputElement ? el.type : undefined,
    role: el.getAttribute("role"),
    isContentEditable: el instanceof HTMLElement && el.isContentEditable,
    inPlayerSeek: el.closest("[data-player-seek]") !== null,
    inPlayerPlays: el.closest("[data-player-plays]") !== null,
  });
}

interface Options {
  root: RefObject<HTMLElement | null>;
  onToggle: () => void;
  onStep: (by: number) => void;
}

/**
 * Registers one capture-phase keydown listener on `window` for `DubPlayer` shortcuts.
 * Active only while `root` is visible (other screens remain mounted while hidden).
 */
export function usePlayerKeys({ root, onToggle, onStep }: Options) {
  const callbacks = useRef({ onToggle, onStep });
  callbacks.current = { onToggle, onStep };

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!root.current?.checkVisibility()) return;
      const action = playerAction(
        {
          code: event.code,
          keyCode: event.keyCode,
          ctrl: event.ctrlKey,
          shift: event.shiftKey,
          alt: event.altKey,
          meta: event.metaKey,
          repeat: event.repeat,
          isComposing: event.isComposing,
        },
        focusKindOf(document.activeElement),
        isModalOpen(),
      );
      if (!action) return;
      event.preventDefault();
      event.stopPropagation();
      if (action.kind === "toggle") callbacks.current.onToggle();
      else if (action.kind === "step") callbacks.current.onStep(action.by);
    };
    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [root]);
}
