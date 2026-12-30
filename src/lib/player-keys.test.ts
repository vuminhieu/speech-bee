import assert from "node:assert/strict";
import { test } from "node:test";
import { type FocusKind, focusKindOfDescriptor, isBlockingModal, playerAction, type Press } from "./player-keys.ts";

const press = (code: string, more: Partial<Press> = {}): Press => ({
  code,
  keyCode: 0,
  ctrl: false,
  shift: false,
  alt: false,
  meta: false,
  repeat: false,
  isComposing: false,
  ...more,
});

const ALL_FOCUS: FocusKind[] = ["none", "text", "seek", "plays", "button", "arrows", "widget"];

test("Space follows the focus matrix and swallows key repeat", () => {
  const toggles: FocusKind[] = ["none", "seek", "plays", "arrows"];
  const passes: FocusKind[] = ["text", "button", "widget"];

  for (const focus of toggles) {
    assert.deepEqual(playerAction(press("Space"), focus, false), { kind: "toggle" }, focus);
    assert.deepEqual(playerAction(press("Space", { repeat: true }), focus, false), { kind: "swallow" }, `${focus} repeat`);
  }
  for (const focus of passes) {
    assert.equal(playerAction(press("Space"), focus, false), null, focus);
    assert.equal(playerAction(press("Space", { repeat: true }), focus, false), null, `${focus} repeat`);
  }
  // Shift+Space is left alone.
  assert.equal(playerAction(press("Space", { shift: true }), "none", false), null);
});

test("Ctrl+Space and F8 toggle from every focus kind including text inputs, swallowing repeats", () => {
  for (const focus of ALL_FOCUS) {
    assert.deepEqual(playerAction(press("Space", { ctrl: true }), focus, false), { kind: "toggle" }, `Ctrl+Space on ${focus}`);
    assert.deepEqual(playerAction(press("Space", { ctrl: true, repeat: true }), focus, false), { kind: "swallow" }, `Ctrl+Space repeat on ${focus}`);
    assert.deepEqual(playerAction(press("F8"), focus, false), { kind: "toggle" }, `F8 on ${focus}`);
    assert.deepEqual(playerAction(press("F8", { repeat: true }), focus, false), { kind: "swallow" }, `F8 repeat on ${focus}`);
  }
  // Modified F8 or Ctrl+Alt+Space are ignored.
  assert.equal(playerAction(press("Space", { ctrl: true, alt: true }), "text", false), null);
  assert.equal(playerAction(press("F8", { ctrl: true }), "text", false), null);
});

test("ArrowLeft/ArrowRight seek 1s and Shift+Arrow seek 0.1s, yielding to text/arrows/widget controls", () => {
  const seeks: FocusKind[] = ["none", "seek", "plays", "button"];
  const passes: FocusKind[] = ["text", "arrows", "widget"];

  for (const focus of seeks) {
    assert.deepEqual(playerAction(press("ArrowLeft"), focus, false), { kind: "step", by: -1 }, focus);
    assert.deepEqual(playerAction(press("ArrowRight"), focus, false), { kind: "step", by: 1 }, focus);
    assert.deepEqual(playerAction(press("ArrowLeft", { shift: true }), focus, false), { kind: "step", by: -0.1 }, `${focus} shift left`);
    assert.deepEqual(playerAction(press("ArrowRight", { shift: true }), focus, false), { kind: "step", by: 0.1 }, `${focus} shift right`);
    // Held arrows keep seeking continuously.
    assert.deepEqual(playerAction(press("ArrowRight", { repeat: true }), focus, false), { kind: "step", by: 1 }, `${focus} repeat`);
    assert.deepEqual(playerAction(press("ArrowLeft", { shift: true, repeat: true }), focus, false), { kind: "step", by: -0.1 }, `${focus} shift repeat`);
  }
  for (const focus of passes) {
    assert.equal(playerAction(press("ArrowLeft"), focus, false), null, focus);
    assert.equal(playerAction(press("ArrowRight"), focus, false), null, focus);
    assert.equal(playerAction(press("ArrowLeft", { shift: true }), focus, false), null, `${focus} shift`);
    assert.equal(playerAction(press("ArrowRight", { shift: true }), focus, false), null, `${focus} shift`);
  }
});

test("IME composition and keyCode 229 always return null", () => {
  for (const p of [press("Space"), press("Space", { ctrl: true }), press("F8"), press("ArrowRight")]) {
    assert.equal(playerAction({ ...p, isComposing: true }, "text", false), null);
    assert.equal(playerAction({ ...p, keyCode: 229 }, "text", false), null);
    assert.equal(playerAction({ ...p, isComposing: true }, "none", false), null);
  }
});

test("open dialog, menu, or listbox blocks all player shortcuts", () => {
  for (const focus of ALL_FOCUS) {
    assert.equal(playerAction(press("Space"), focus, true), null);
    assert.equal(playerAction(press("Space", { ctrl: true }), focus, true), null);
    assert.equal(playerAction(press("F8"), focus, true), null);
    assert.equal(playerAction(press("ArrowLeft"), focus, true), null);
    assert.equal(playerAction(press("ArrowRight", { shift: true }), focus, true), null);
  }
});

test("app shortcuts and editing keys are never intercepted", () => {
  for (const code of ["Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6", "KeyB"]) {
    assert.equal(playerAction(press(code, { ctrl: true }), "none", false), null, `Ctrl+${code}`);
    assert.equal(playerAction(press(code, { ctrl: true }), "text", false), null, `Ctrl+${code} in text`);
  }
  for (const code of ["Enter", "Escape", "KeyA", "ArrowUp", "ArrowDown"]) {
    assert.equal(playerAction(press(code), "text", false), null);
    assert.equal(playerAction(press(code, { shift: true }), "text", false), null);
    assert.equal(playerAction(press(code), "none", false), null);
  }
  assert.equal(playerAction(press("ArrowLeft", { alt: true }), "none", false), null);
  assert.equal(playerAction(press("ArrowRight", { meta: true }), "none", false), null);
});

test("focusKindOfDescriptor classifies real element tags, types, roles, and data-player markers", () => {
  // Neutral / container elements
  assert.equal(focusKindOfDescriptor(null), "none");
  assert.equal(focusKindOfDescriptor({ tag: "BODY" }), "none");
  assert.equal(focusKindOfDescriptor({ tag: "HTML" }), "none");
  assert.equal(focusKindOfDescriptor({ tag: "DIV" }), "none");
  assert.equal(focusKindOfDescriptor({ tag: "H1" }), "none");
  assert.equal(focusKindOfDescriptor({ tag: "VIDEO" }), "none");

  // Text inputs and contenteditable
  assert.equal(focusKindOfDescriptor({ tag: "TEXTAREA" }), "text");
  assert.equal(focusKindOfDescriptor({ tag: "INPUT", type: "text" }), "text");
  assert.equal(focusKindOfDescriptor({ tag: "INPUT", type: "search" }), "text");
  assert.equal(focusKindOfDescriptor({ tag: "INPUT", type: "number" }), "text");
  assert.equal(focusKindOfDescriptor({ tag: "DIV", isContentEditable: true }), "text");

  // Seek slider (native range or Radix slider thumb inside [data-player-seek])
  assert.equal(focusKindOfDescriptor({ tag: "INPUT", type: "range", inPlayerSeek: true }), "seek");
  assert.equal(focusKindOfDescriptor({ tag: "SPAN", role: "slider", inPlayerSeek: true }), "seek");

  // Play / timestamp / "Xem đoạn này" buttons inside [data-player-plays]
  assert.equal(focusKindOfDescriptor({ tag: "BUTTON", inPlayerPlays: true }), "plays");
  assert.equal(focusKindOfDescriptor({ tag: "INPUT", type: "button", inPlayerPlays: true }), "plays");

  // Regular buttons, links, checkboxes, summaries
  assert.equal(focusKindOfDescriptor({ tag: "BUTTON" }), "button");
  assert.equal(focusKindOfDescriptor({ tag: "A" }), "button");
  assert.equal(focusKindOfDescriptor({ tag: "SUMMARY" }), "button");
  assert.equal(focusKindOfDescriptor({ tag: "INPUT", type: "checkbox" }), "button");
  assert.equal(focusKindOfDescriptor({ tag: "BUTTON", role: "checkbox" }), "button");
  assert.equal(focusKindOfDescriptor({ tag: "BUTTON", role: "switch" }), "button");

  // Arrow-consuming controls (Space still toggles playback)
  assert.equal(focusKindOfDescriptor({ tag: "INPUT", type: "radio" }), "arrows");
  assert.equal(focusKindOfDescriptor({ tag: "SPAN", role: "slider", inPlayerSeek: false }), "arrows");
  assert.equal(focusKindOfDescriptor({ tag: "DIV", role: "separator" }), "arrows");
  assert.equal(focusKindOfDescriptor({ tag: "INPUT", type: "range", inPlayerSeek: false }), "arrows");

  // Widgets owning both Space and arrows
  assert.equal(focusKindOfDescriptor({ tag: "SELECT" }), "widget");
  assert.equal(focusKindOfDescriptor({ tag: "BUTTON", role: "combobox" }), "widget");
  assert.equal(focusKindOfDescriptor({ tag: "BUTTON", role: "tab" }), "widget");
});

test("isBlockingModal blocks real modals while allowing player volume/speed popovers", () => {
  for (const role of ["dialog", "alertdialog", "menu", "listbox"]) {
    assert.equal(isBlockingModal({ role, visible: true }), true, `visible ${role}`);
    assert.equal(isBlockingModal({ role, visible: false }), false, `hidden ${role}`);
  }
  // Volume & speed popovers are marked with data-player-popover so Space works on the volume slider.
  assert.equal(isBlockingModal({ role: "dialog", visible: true, inPlayerPopover: true }), false);
  assert.equal(isBlockingModal({ role: "status", visible: true }), false);
  assert.equal(isBlockingModal({ role: null, visible: true }), false);

  // Composed behavior: volume slider inside player popover -> Space toggles, arrows stay with volume slider.
  const modalOpen = isBlockingModal({ role: "dialog", visible: true, inPlayerPopover: true });
  const focus = focusKindOfDescriptor({ tag: "SPAN", role: "slider", inPlayerSeek: false });
  assert.deepEqual(playerAction(press("Space"), focus, modalOpen), { kind: "toggle" });
  assert.equal(playerAction(press("ArrowRight"), focus, modalOpen), null);
});
