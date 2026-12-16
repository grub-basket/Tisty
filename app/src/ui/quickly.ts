import type { formatButtons, penLit } from "tisty-editor/edit";
import { platform } from "tisty-platform";
import { t } from "../locales";
import { EMBED } from "./embeds";
import { menuClick } from "./macKeys";
import { placeOf } from "./pagePlaces";
import { type WordAt, wordAt, wordIn } from "./pageWordAt";
import { shotAt } from "./paging";

export type Formatting = {
  readonly at: [number, number];
  readonly block: HTMLElement;
  readonly read: string;
  readonly said: string;
  readonly open: string;
  readonly close: string;
};

export type Menued = {
  readonly x: number;
  readonly y: number;
  readonly writing: boolean;
  readonly picked: Omit<Formatting, "open" | "close"> | null;
  readonly block: { readonly at: [number, number]; readonly element: HTMLElement } | null;
  readonly picture: number | null;
  readonly embed: Element | null;
  readonly word: WordAt | null;
};

export type Bar = {
  readonly buttons: typeof formatButtons;
  readonly css: string;
  readonly lit?: typeof penLit;
};

export type Quick = {
  readonly bar?: Bar;
  readonly onFormat?: (asked: Formatting) => void;
  readonly onMenu?: (asked: Menued) => void;
};

const blockOf = (node: Node | null): HTMLElement | null => {
  const element = node?.nodeType === 1 ? (node as Element) : (node?.parentElement ?? null);
  return element?.closest<HTMLElement>(".page > [data-at]") ?? null;
};

const choosesWord = (event: MouseEvent) => platform.keys.menuChoosesWord && menuClick(event);

const codeOf = (node: Node | null | undefined) => {
  const element = node?.nodeType === 1 ? (node as Element) : (node?.parentElement ?? null);
  return element?.closest("figure.code") ?? element?.closest("pre, code") ?? null;
};

// Code is written as it stands and a field writes its own words, so neither takes a format.
export const unformattable = (page: Document): boolean => {
  if (page.activeElement?.closest("input, textarea, select")) return true;
  const chosen = page.getSelection();
  const range = chosen?.rangeCount ? chosen.getRangeAt(0) : null;
  const start = codeOf(range?.startContainer);
  const end = codeOf(range?.endContainer);
  if (start === end) return start !== null;
  return [start, end].some((code) => code !== null && !code.matches("figure.code"));
};

export const picked = (page: Document): Omit<Formatting, "open" | "close"> | null => {
  const chosen = page.getSelection();
  if (!chosen || chosen.isCollapsed || chosen.rangeCount === 0) return null;
  const range = chosen.getRangeAt(0);
  const block = blockOf(range.startContainer);
  if (!block || !blockOf(range.endContainer)) return null;
  const at = placeOf(block);
  const said = chosen.toString();
  if (!at || !said.trim()) return null;
  const before = page.createRange();
  before.setStart(block, 0);
  before.setEnd(range.startContainer, range.startOffset);
  return { at, block, read: before.toString(), said };
};

const barOf = (
  page: Document,
  { buttons, lit }: Bar,
  pick: (open: string, close: string) => void,
) => {
  const bar = page.createElement("div");
  bar.className = "cm-bar quick-bar";
  bar.setAttribute("role", "toolbar");
  bar.setAttribute("aria-label", t("formatting"));
  bar.hidden = true;
  const { formats, pens, unpen } = buttons(page, t, pick);
  bar.append(...formats, ...pens, unpen);
  page.body.append(bar);
  return { bar, lit: (range: Range) => lit?.(pens, unpen, huesIn(range)) };
};

const huesIn = (range: Range): string[] => {
  const marks = new Set<Element>();
  for (const node of [range.startContainer, range.endContainer]) {
    const own = (node.nodeType === 1 ? (node as Element) : node.parentElement)?.closest("mark");
    if (own) marks.add(own);
  }
  const around = range.commonAncestorContainer;
  const root = around.nodeType === 1 ? (around as Element) : around.parentElement;
  for (const one of root?.querySelectorAll("mark") ?? [])
    if (range.intersectsNode(one)) marks.add(one);
  return [...new Set([...marks].map((one) => one.getAttribute("data-pen") ?? "yellow"))];
};

export const quickly = (page: Document, reach: () => Quick) => {
  let chosen: Omit<Formatting, "open" | "close"> | null = null;
  // Where the words stood when Alt+F10 took the keyboard to the bar.
  let stood: Range | null = null;
  const brought = reach().bar;
  const made =
    brought &&
    barOf(page, brought, (open, close) => {
      const asked = chosen;
      const fromKeys = Boolean(bar?.contains(page.activeElement));
      hide();
      page.getSelection()?.removeAllRanges();
      if (asked) reach().onFormat?.({ ...asked, open, close });
      if (!fromKeys) return;
      stood = null;
      backToWords(null);
    });
  const bar = made ? made.bar : undefined;
  const hide = () => {
    if (bar) bar.hidden = true;
    chosen = null;
  };
  const show = () => {
    const writing = page.querySelector(".editing") !== null;
    chosen = reach().onFormat && !writing && !unformattable(page) ? picked(page) : null;
    if (!chosen || !bar) return hide();
    const box = page.getSelection()?.getRangeAt(0).getBoundingClientRect();
    const view = page.defaultView;
    if (!box || !view) return hide();
    const range = page.getSelection()?.getRangeAt(0);
    if (made && range) made.lit(range);
    bar.hidden = false;
    // The page is zoomed as a whole, so what the selection measures is scaled once already.
    const zoom = Number.parseFloat(page.documentElement.style.zoom || "1") || 1;
    const above = (box.top + view.scrollY) / zoom - bar.offsetHeight - 8;
    const below = (box.bottom + view.scrollY) / zoom + 8;
    // Words at the top of the view leave no room above them, so the bar goes under them instead of over them.
    bar.style.top = `${above < view.scrollY / zoom + 4 ? below : above}px`;
    const widest = (view.innerWidth + view.scrollX) / zoom - bar.offsetWidth - 4;
    bar.style.left = `${Math.max(4, Math.min((box.left + view.scrollX) / zoom, widest))}px`;
  };
  const pressable = () =>
    Array.from(bar?.querySelectorAll<HTMLButtonElement>("button") ?? []).filter(
      (one) => !one.hidden,
    );
  // A button pressed from the keyboard holds the focus, so the words take it back, with the place they show.
  const backToWords = (range: Range | null) => {
    const selection = page.getSelection();
    const held = range ?? (selection?.rangeCount ? selection.getRangeAt(0).cloneRange() : null);
    page.querySelector<HTMLElement>(".page")?.focus({ preventScroll: true });
    if (!held) return;
    selection?.removeAllRanges();
    selection?.addRange(held);
  };
  // Alt+F10 takes the keyboard to the bar, as in other editors: the arrows walk it and Escape goes back to the words.
  page.addEventListener("keydown", (event) => {
    if (event.key !== "F10" || !event.altKey || event.ctrlKey || event.metaKey || event.shiftKey)
      return;
    const selection = page.getSelection();
    if (!bar || !selection?.rangeCount || selection.isCollapsed) return;
    show();
    if (bar.hidden) return;
    event.preventDefault();
    stood = selection.getRangeAt(0).cloneRange();
    pressable()[0]?.focus();
  });
  bar?.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      const range = stood;
      stood = null;
      hide();
      return backToWords(range);
    }
    const buttons = pressable();
    const at = buttons.indexOf(page.activeElement as HTMLButtonElement);
    const step = event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
    const edge = event.key === "Home" ? 0 : event.key === "End" ? buttons.length - 1 : null;
    if (at < 0 || (step === 0 && edge === null)) return;
    event.preventDefault();
    buttons[edge ?? (at + step + buttons.length) % buttons.length]?.focus();
  });
  page.addEventListener("mouseup", (event) => {
    if (event.button !== 0 || bar?.contains(event.target as Node)) return;
    setTimeout(show);
  });
  page.addEventListener("keyup", () => {
    if (!page.getSelection()?.isCollapsed) show();
  });
  page.addEventListener("selectionchange", () => {
    if (page.getSelection()?.isCollapsed) hide();
    else if (bar && !bar.hidden) show();
  });
  let caretStood: Range | null | undefined;
  let keyed = false;
  page.addEventListener(
    "mousedown",
    (event) => {
      caretStood = undefined;
      keyed = false;
      if (!choosesWord(event)) return;
      const selection = page.getSelection();
      const range = selection?.rangeCount ? selection.getRangeAt(0) : null;
      if (!range || range.collapsed) caretStood = range?.cloneRange() ?? null;
    },
    true,
  );
  const caretBack = () => {
    const stood = caretStood;
    caretStood = undefined;
    if (stood === undefined) return;
    const selection = page.getSelection();
    selection?.removeAllRanges();
    if (stood) selection?.addRange(stood);
  };
  page.addEventListener(
    "keydown",
    (event) => {
      keyed = event.key === "ContextMenu" || (event.shiftKey && event.key === "F10");
    },
    true,
  );
  // A menu asked from the keyboard comes with no place of its own, so it opens on the caret or the choice.
  const keyedOn = (): { x: number; y: number; range: Range } | null => {
    const asked = keyed;
    keyed = false;
    const selection = page.getSelection();
    const range = asked && selection?.rangeCount ? selection.getRangeAt(0) : null;
    const box = range?.getBoundingClientRect();
    return range && box && (box.width > 0 || box.height > 0)
      ? { x: box.left, y: box.bottom, range }
      : null;
  };
  page.addEventListener("contextmenu", (event) => {
    const pointed = event.target as Element | null;
    // A field the page holds, as the diary's box, keeps the system's menu with its own speller.
    if (pointed?.closest?.("input, textarea, select")) return;
    event.preventDefault();
    caretBack();
    const keyedAt = keyedOn();
    const caretNode = keyedAt?.range.startContainer;
    const target = caretNode
      ? caretNode.nodeType === 1
        ? (caretNode as Element)
        : caretNode.parentElement
      : pointed;
    const onMenu = reach().onMenu;
    if (!onMenu) return;
    const writing = Boolean(target?.closest?.(".editing"));
    const element = writing ? null : blockOf(target);
    const place = placeOf(element);
    const selection = page.getSelection();
    const range = selection && selection.rangeCount > 0 ? selection.getRangeAt(0) : null;
    const under = Boolean(target && range?.intersectsNode(target));
    hide();
    onMenu({
      x: keyedAt?.x ?? event.clientX,
      y: keyedAt?.y ?? event.clientY,
      writing,
      picked: writing || !under ? null : picked(page),
      block: element && place ? { at: place, element } : null,
      picture: writing ? null : shotAt(page, target),
      embed: writing ? null : (target?.closest?.(EMBED) ?? null),
      word: writing
        ? null
        : keyedAt
          ? wordIn(keyedAt.range.startContainer, keyedAt.range.startOffset)
          : wordAt(page, event.clientX, event.clientY),
    });
  });
};
