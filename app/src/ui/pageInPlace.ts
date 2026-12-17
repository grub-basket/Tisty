import { drawnAgain } from "tisty-editor/read";
import { t, type Word } from "../locales";
import {
  formulaDrawn,
  type InPlace,
  type PiecePlace,
  pieceInPlace,
  piecePutBack,
} from "../pieceWindow";
import { DOUBLE_MS } from "./dressing";
import { modKey } from "./macKeys";
import type { Caret } from "./pageCaret";
import type { Choosing } from "./pageChoosing";
import { topsOf } from "./pageMoving";
import { onSheet, WRITABLE } from "./pageNodes";
import { placeOf } from "./pagePlaces";
import { endIn, startIn } from "./pageSpots";
import { composingKey, type Writer } from "./pageWriter";

const SELECTOR: Record<InPlace, string> = {
  formula: "div.math[data-at]",
  diagram: "figure.diagram[data-at]",
  widget: ".page > figure.widget[data-at]",
};
const HELD = `${SELECTOR.formula}, ${SELECTOR.diagram}`;
const TYPED = `${HELD}, ${SELECTOR.widget}`;
const LABEL: Record<InPlace, Word> = {
  formula: "inPlaceFormula",
  diagram: "inPlaceDiagram",
  widget: "inPlaceWidget",
};
const DRAWN_MS = 200;

type Ready = { readonly text: string; readonly now: string; readonly next: string };

type Open = {
  block: Element;
  readonly box: HTMLElement;
  readonly area: HTMLTextAreaElement;
  readonly held: InPlace;
  readonly place: PiecePlace;
  was: string;
  ready: Ready | null;
};

// The core reads a fence a line at a time, each line ending in a break, so the same words compare alike.
const asRead = (said: string) => {
  const lines = said.replace(/\r/g, "").split("\n");
  return said ? lines.map((line) => `${line}\n`).join("") : "";
};

const heldOf = (block: Element): InPlace =>
  block.matches(SELECTOR.formula)
    ? "formula"
    : block.matches(SELECTOR.widget)
      ? "widget"
      : "diagram";

const placeIn = (page: Document, block: Element, held: InPlace): PiecePlace | null => {
  const at = placeOf(block)?.[0];
  const nth = Array.from(page.querySelectorAll(SELECTOR[held])).indexOf(block);
  return at === undefined || nth < 0 ? null : { at, nth };
};

export type InPlaceEditing = ReturnType<typeof inPlaceOn>;

export const inPlaceOn = (
  writer: Writer,
  caret: Caret,
  choosing: Choosing,
  rewrite: (next: string) => void,
) => {
  const { page, hands } = writer;
  let open: Open | null = null;
  let looking: ReturnType<typeof setTimeout> | undefined;
  let drawing: ReturnType<typeof setTimeout> | undefined;
  let closing: Promise<void> = Promise.resolve();
  // The block a press fell on while another was open, found again by its place if that one's writing draws it anew.
  let pressedOn: { block: Element; held: InPlace; nth: number } | null = null;
  let walking: (() => void) | null = null;
  let live = true;

  const dark = () => page.documentElement.classList.contains("dark");

  const formulaShown = (one: Open, now: string, still: () => boolean) =>
    formulaDrawn(now)
      .then((mathml) => {
        if (mathml === null || !still()) return;
        const drawn = page.createRange().createContextualFragment(mathml);
        one.block.replaceChildren(drawn, ...one.block.querySelectorAll(":scope > .math-bar"));
      })
      .catch(() => {});

  const drawnNow = (one: Open) => {
    const now = one.area.value;
    const still = () => open === one && one.area.value === now && one.block.isConnected;
    if (one.held === "diagram") void drawnAgain(one.block, now, dark(), still);
    else if (one.held === "formula") void formulaShown(one, now, still);
    const text = hands.text();
    void piecePutBack(text, one.held, one.place, one.was, now)
      .then((next) => {
        if (open === one && next !== null) one.ready = { text, now, next };
      })
      .catch(() => {});
  };

  const written = () => {
    const one = open;
    if (!one) return;
    one.area.rows = Math.max(2, one.area.value.split("\n").length);
    clearTimeout(drawing);
    drawing = setTimeout(() => drawnNow(one), DRAWN_MS);
  };

  const putBack = async (one: Open): Promise<boolean> => {
    const now = one.area.value;
    if (asRead(now) === one.was) return true;
    for (let tries = 0; tries < 2; tries++) {
      const text = hands.text();
      const ready = one.ready;
      const next =
        ready && ready.text === text && ready.now === now
          ? ready.next
          : await piecePutBack(text, one.held, one.place, one.was, now).catch(() => null);
      if (next === null || !live) return false;
      if (hands.text() !== text) continue;
      rewrite(next);
      return true;
    }
    return false;
  };

  const closed = async (chosen: boolean) => {
    const one = open;
    if (!one) return;
    open = null;
    clearTimeout(drawing);
    one.box.remove();
    if (chosen) {
      page.querySelector<HTMLElement>(".page")?.focus({ preventScroll: true });
      choosing.pick(one.block);
    }
    if (await putBack(one)) return;
    hands.lost?.(t("inPlaceUnwritten"));
    if (open || !one.block.isConnected) return;
    open = one;
    one.area.setAttribute("aria-invalid", "true");
    one.block.after(one.box);
    one.area.focus({ preventScroll: true });
  };

  const close = (chosen: boolean) => {
    closing = closed(chosen);
    return closing;
  };

  const fresh = (one: Open, ready: Ready | null) =>
    Boolean(ready && ready.now === one.area.value && ready.text === hands.text());

  const kept = (one: Open) => {
    const keep = () => {
      if (open === one) open = { ...one, was: asRead(one.area.value), ready: null };
    };
    // The window keeps the document as the key arrives, so words already made for it are written first.
    if (one.ready && fresh(one, one.ready)) {
      rewrite(one.ready.next);
      return keep();
    }
    void putBack(one).then((done) => done && keep());
  };

  const keyed = (event: KeyboardEvent) => {
    const one = open;
    if (!one || composingKey(event)) return;
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      void close(true);
      return;
    }
    if (modKey(event) && event.key.toLowerCase() === "s") return kept(one);
    if (event.key === "Tab" && !event.shiftKey && !modKey(event)) {
      event.preventDefault();
      one.area.setRangeText("  ", one.area.selectionStart, one.area.selectionEnd, "end");
      written();
    }
    if (!modKey(event)) event.stopPropagation();
  };

  // The window losing focus keeps the words open; only focus taken elsewhere on the page writes them.
  const left = () => {
    setTimeout(() => {
      const one = open;
      if (!one?.box.isConnected || !page.hasFocus() || page.activeElement === one.area) return;
      void close(false);
    });
  };

  const nthOf = (held: InPlace, nth: number) => page.querySelectorAll(SELECTOR[held])[nth] ?? null;

  const opening = async (asked: Element) => {
    if (open?.block === asked) return open.area.focus({ preventScroll: true });
    const held = heldOf(asked);
    const nth = placeIn(page, asked, held)?.nth;
    if (nth === undefined) return;
    await (open ? close(false) : closing);
    // Writing the block left open draws the blocks near it anew, the one asked for among them.
    let block = asked.isConnected ? asked : nthOf(held, nth);
    const place = block && placeIn(page, block, held);
    if (!place) return;
    const source = await pieceInPlace(hands.text(), held, place).catch(() => null);
    if (!live) return;
    if (!block.isConnected) block = nthOf(held, nth);
    if (source === null || open || !block) return;
    shownOpen(block, held, place, source, source.length);
  };

  const shownOpen = (
    block: Element,
    held: InPlace,
    place: PiecePlace,
    source: string,
    caretAt: number,
  ) => {
    const box = page.createElement("div");
    box.className = "in-place";
    box.contentEditable = "false";
    const area = page.createElement("textarea");
    area.spellcheck = false;
    area.setAttribute("aria-label", t(LABEL[held]));
    area.value = source.replace(/\n$/, "");
    area.rows = Math.max(2, area.value.split("\n").length);
    box.append(area);
    area.addEventListener("input", written);
    area.addEventListener("keydown", keyed);
    area.addEventListener("blur", left);
    const one: Open = { block, box, area, held, place, was: source, ready: null };
    open = one;
    // A caret still waiting from a block just written would take the keys back to the page.
    writer.kept = null;
    choosing.letGo(false);
    block.after(box);
    area.focus({ preventScroll: true });
    const at = Math.min(caretAt, area.value.length);
    area.setSelectionRange(at, at);
    return one;
  };

  const typedInto = (block: Element, body: string, caretAt: number) => {
    if (open || !live || !block.matches(TYPED)) return false;
    const held = heldOf(block);
    const place = placeIn(page, block, held);
    if (!place) return false;
    const one = shownOpen(block, held, place, body, caretAt);
    void pieceInPlace(hands.text(), held, place)
      .then((source) => {
        if (open === one && source !== null) one.was = source;
      })
      .catch(() => {});
    return true;
  };

  // A press on the block being written would take the focus from its words before the click reaches it.
  const pressed = (event: MouseEvent) => {
    const target = event.target as Element | null;
    // Only a press that closes another block's words moves the blocks before its click.
    const block = open ? (target?.closest?.(HELD) ?? null) : null;
    const held = block ? heldOf(block) : null;
    const nth = block && held ? placeIn(page, block, held)?.nth : undefined;
    pressedOn = block && held && nth !== undefined ? { block, held, nth } : null;
    if (open && target?.closest && open.block.contains(target) && !target.closest(".diagram-bar"))
      event.preventDefault();
  };

  // Writing the block left open moves the blocks under it, or draws them anew, between the press and the click:
  // a click that then lands beside every block goes to the one pressed.
  const pressedAgain = (target: Element, pressing: boolean) => {
    const was = pressedOn;
    pressedOn = null;
    // A click made with keys comes with no press of its own.
    if (!was || !pressing || target.closest(HELD)) return target;
    return was.block.isConnected ? was.block : (nthOf(was.held, was.nth) ?? target);
  };

  const clicked = (event: MouseEvent) => {
    const hit = event.target as Element | null;
    if (event.button !== 0 || modKey(event) || !onSheet(page, event) || !hit?.closest) return;
    const target = pressedAgain(hit, event.detail > 0);
    const formula = target.closest(SELECTOR.formula);
    if (formula && (!target.closest(".math-bar") || target.closest('[data-asked="code"]'))) {
      event.stopPropagation();
      event.preventDefault();
      void opening(formula);
      return;
    }
    const figure = target.closest(SELECTOR.diagram);
    if (!figure || target.closest(".diagram-bar")) return;
    clearTimeout(looking);
    event.stopPropagation();
    if (!figure.querySelector('.diagram-bar [data-asked="diagram"]')) return void opening(figure);
    if (event.detail >= 2) return;
    // A second press opens the window that draws the diagram, so the first waits to see if one comes.
    looking = setTimeout(() => {
      if (figure.isConnected) void opening(figure);
    }, DOUBLE_MS);
  };

  const entered = (event: KeyboardEvent) => {
    caughtUp();
    const chosen = choosing.only();
    const plain = !event.shiftKey && !event.altKey && !modKey(event) && !composingKey(event);
    // A quote or an item chosen opens the drawing it holds, when it holds only one.
    const inside = chosen?.matches("blockquote, ul, ol, li") ? chosen.querySelectorAll(HELD) : [];
    const one = chosen?.matches(HELD) ? chosen : inside.length === 1 ? inside[0] : null;
    if (event.key !== "Enter" || !plain || !one) return false;
    event.preventDefault();
    void opening(one);
    return true;
  };

  const tops = () => {
    const sheet = page.querySelector(".page");
    return sheet ? topsOf(sheet) : [];
  };
  const topOfCaret = () => caret.blockOfCaret()?.closest(".page > [data-at]") ?? null;

  const stepped = (from: Element, way: -1 | 1) => {
    const all = tops();
    for (let at = all.indexOf(from) + way; all[at]; at += way) {
      const next = all[at];
      if (next.matches(HELD)) return choosing.pick(next);
      if (!next.matches(WRITABLE)) continue;
      choosing.letGo(false);
      return caret.laidAt(way < 0 ? endIn(next) : startIn(next));
    }
  };

  // The caret cannot stand in a drawing, so an arrow that would pass over one chooses it instead.
  const walked = (event: KeyboardEvent) => {
    const way = event.key === "ArrowUp" ? -1 : event.key === "ArrowDown" ? 1 : 0;
    const plain = !event.shiftKey && !event.altKey && !modKey(event) && !composingKey(event);
    if (!way || !plain || open) return false;
    const chosen = choosing.only();
    if (chosen?.matches(HELD)) {
      event.preventDefault();
      stepped(chosen, way);
      return true;
    }
    const from = choosing.choosing() ? null : topOfCaret();
    const all = tops();
    const at = from ? all.indexOf(from) : -1;
    const beside = all[at + way];
    if (at < 0 || !beside?.matches(HELD)) return false;
    const was = caret.caretSpan()?.from;
    const check = () => {
      if (walking !== check) return;
      walking = null;
      const now = topOfCaret();
      const there = now ? tops().indexOf(now) : -1;
      const stayed = there === at && caret.caretSpan()?.from === was;
      const passed = there < 0 || (way < 0 ? there < at : there > at);
      if ((stayed || passed) && beside.isConnected && !open) choosing.pick(beside);
    };
    walking = check;
    setTimeout(check);
    return false;
  };

  // A key can come before the arrow's moment has passed, so it finds the drawing already chosen.
  const caughtUp = () => walking?.();

  const relaid = () => {
    const one = open;
    if (!one) return;
    const lost = page.activeElement !== one.area && one.box.isConnected && page.hasFocus();
    if (lost) one.area.focus({ preventScroll: true });
    if (one.box.isConnected && one.block.isConnected) return;
    const block = one.block.isConnected ? one.block : nthOf(one.held, one.place.nth);
    if (!block) return;
    one.block = block;
    if (block.nextElementSibling === one.box) return;
    block.after(one.box);
    one.area.focus({ preventScroll: true });
  };

  const stop = () => {
    live = false;
    walking = null;
    clearTimeout(looking);
    clearTimeout(drawing);
    const one = open;
    open = null;
    if (!one) return;
    one.box.remove();
    if (one.ready && fresh(one, one.ready)) rewrite(one.ready.next);
  };

  return { pressed, clicked, entered, walked, relaid, stop, typedInto };
};
