import { boxEnd, GHOST, indexOf } from "./pageSpots";

export const FIELDS = "input, textarea, select";

const LITERAL = "pre, code, kbd, figure.code > figcaption";

export const SOLID_PIECE = '[data-src][contenteditable="false"]';

const WRITTEN = "p, h1, h2, h3, h4, h5, h6, ul, ol, blockquote, figure.code, .footnote, details";

const DRAWN_WITHIN = `[data-at] > [data-at]:not(li, button, ${WRITTEN})`;

export const WHOLE = `.page > [data-at][contenteditable="false"]:not(h1, h2, h3, h4, h5, h6, .front), .page ${DRAWN_WITHIN}[contenteditable="false"]`;

const solidAfter = (box: Element) => {
  const next = box.nextSibling;
  return next?.nodeType === Node.ELEMENT_NODE && (next as Element).matches(SOLID_PIECE);
};

const roomBeside = (box: Element) => {
  if (solidAfter(box)) box.after(box.ownerDocument.createElement("wbr"));
};

const LINE_PIECE = `${SOLID_PIECE}:not(br)`;

export const DRAWN_BLOCK =
  "figure.diagram[data-at], figure.widget[data-at], figure.plugin-block[data-at], div[data-at]";

const BREAKS = `br, ul[data-at], ol[data-at], blockquote[data-at], figure.code[data-at], ${DRAWN_BLOCK}`;

const UNSEEN_LETTER = "\u200B";

export const unseenLetter = (node: Node | null | undefined) =>
  node?.nodeType === Node.TEXT_NODE && (node as Text).data === UNSEEN_LETTER;

export const shownWords = (said: string) => said.split(UNSEEN_LETTER).join("");

export const undressed = (page: Document) => {
  const sheet = page.querySelector(".page");
  if (!sheet) return;
  const walk = page.createTreeWalker(sheet, NodeFilter.SHOW_TEXT);
  const letters: Node[] = [];
  for (let one = walk.nextNode(); one; one = walk.nextNode())
    if (unseenLetter(one)) letters.push(one);
  for (const one of letters) one.parentNode?.removeChild(one);
};

const breaking = (node: Node | null | undefined) =>
  node?.nodeType === Node.ELEMENT_NODE && (node as Element).matches(BREAKS)
    ? (node as Element)
    : null;

export const pieceEnding = (line: Element): Element | null => {
  let one: Element | null = line;
  while (one && !one.matches(LINE_PIECE)) {
    const last: Node | null = one.lastChild;
    one = last?.nodeType === Node.ELEMENT_NODE ? (last as Element) : null;
  }
  return one;
};

export const letterAhead = (node: Node, offset: number): [Node, number] | null => {
  let holder = node;
  let at = offset;
  while (
    holder.nodeType === Node.ELEMENT_NODE &&
    at === holder.childNodes.length &&
    !(holder as Element).matches("[data-at]") &&
    holder.parentNode
  ) {
    at = indexOf(holder) + 1;
    holder = holder.parentNode;
  }
  return unseenLetter(holder.childNodes[at]) ? [holder, at] : null;
};

export const brokenBy = (piece: Element): Element | null => {
  const letter = piece.nextSibling;
  return unseenLetter(letter) ? breaking(letter?.nextSibling) : null;
};

const lineEndOf = (piece: Element): Element | null => {
  let one = piece;
  while (!one.nextSibling && one.parentElement && !one.parentElement.matches("[data-at]"))
    one = one.parentElement;
  return one.parentElement?.matches("[data-at]") ? one : null;
};

const roomAfter = (piece: Element) => {
  const page = piece.ownerDocument;
  if (unwritable(piece)) return;
  const outer = lineEndOf(piece);
  if (outer && breaking(outer.nextSibling)) return outer.after(page.createTextNode(UNSEEN_LETTER));
  // A section's name ends in its ✕, drawn after its words: between the two WebKit writes only in a letter, not in
  // an empty room.
  if (
    piece.parentElement?.matches("[data-at]") &&
    elementOf(piece.nextSibling)?.matches(".drop-section")
  )
    return piece.after(page.createTextNode(UNSEEN_LETTER));
  if (!piece.parentElement?.matches("[data-at]") || piece.nextSibling) return;
  piece.after(page.createTextNode(""));
  if (piece.querySelector("math") && !unseenLetter(piece.lastChild))
    piece.append(page.createTextNode(UNSEEN_LETTER));
};

export const besideBox = (node: Node, offset: number): "before" | "after" | null => {
  const step = node.nodeType === Node.ELEMENT_NODE ? (node as Element) : null;
  const after = step?.matches("li.task") ? boxEnd(step) : 0;
  if (!after) return null;
  if (offset === after - 1) return "before";
  return offset === after ? "after" : null;
};

export const WRITABLE = `.page > :is(${WRITTEN})`;

export const elementOf = (node: Node | null | undefined) =>
  node?.nodeType === Node.ELEMENT_NODE ? (node as Element) : node?.parentElement;

export const caretLaidOn = (page: Document, node: Node, offset: number) => {
  elementOf(node)?.getBoundingClientRect();
  page.getSelection()?.collapse(node, offset);
};

export const ghostly = (node: Node) => Boolean(elementOf(node)?.closest(GHOST));

const isGhost = (node: Node | null | undefined) =>
  node?.nodeType === Node.ELEMENT_NODE && (node as Element).matches(GHOST);

export const atGhost = (node: Node, offset: number) => {
  if (ghostly(node)) return true;
  if (node.nodeType === Node.ELEMENT_NODE && (node as Element).matches(".page"))
    return isGhost(node.childNodes[offset - 1]) || isGhost(node.childNodes[offset]);
  if (!node.parentElement?.matches(".page")) return false;
  return isGhost(node.previousSibling) || isGhost(node.nextSibling);
};

export const wholeBehind = (node: Node, offset: number): Element | null => {
  const one = node.childNodes[offset - 1];
  return one?.nodeType === Node.ELEMENT_NODE && (one as Element).matches(WHOLE)
    ? (one as Element)
    : null;
};

export const unwritable = (node: Node) =>
  Boolean(elementOf(node)?.closest(`.page > [contenteditable="false"], ${WHOLE}`));

// Code written in a line is drawn whole, apart from a code block's own <code>.
const inlineCode = (node: Node | null | undefined): HTMLElement | null => {
  const one = node?.nodeType === Node.ELEMENT_NODE ? (node as HTMLElement) : null;
  return one?.matches(".page code[data-src]") && !one.closest("pre") ? one : null;
};

export const codeAt = (target: EventTarget | null) =>
  inlineCode((target as Element | null)?.closest?.("code") ?? null);

// The code a caret stands right before or after, past the empty letters laid beside a piece.
export const codeBeside = (node: Node, offset: number): HTMLElement | null => {
  const sides = (one: Node, at: number): [Node | null, Node | null] =>
    one.nodeType === Node.TEXT_NODE
      ? [
          at === 0 ? one.previousSibling : null,
          at === (one as Text).length ? one.nextSibling : null,
        ]
      : [one.childNodes[at - 1] ?? null, one.childNodes[at] ?? null];
  let [before, after] = sides(node, offset);
  let holder: Node | null = node.nodeType === Node.TEXT_NODE ? node : null;
  // Words drawn in a span of their own stand beside the code through their span.
  while (holder && !before && !after && holder.parentElement?.matches("span[data-src]")) {
    const span: Element = holder.parentElement;
    const first = holder === span.firstChild && offset === 0;
    const last = holder === span.lastChild && offset === (holder as Text).length;
    before = first ? span.previousSibling : null;
    after = last ? span.nextSibling : null;
    holder = null;
  }
  const blank = (one: Node | null) =>
    one?.nodeType === Node.TEXT_NODE && !shownWords((one as Text).data);
  while (blank(before)) before = before?.previousSibling ?? null;
  while (blank(after)) after = after?.nextSibling ?? null;
  return inlineCode(before) ?? inlineCode(after);
};

// The browser leaves a caret in an empty code block on its <pre> or figure, outside the <code>.
export const inCode = (node: Node) => {
  const element = elementOf(node);
  return Boolean(element?.closest("code, figure.code > pre") || element?.matches("figure.code"));
};

export const PIECES = "[contenteditable='false'], img";
export const ATOMS = `${PIECES}, button`;
const DRESSING = "button, [contenteditable='false']:not([data-src])";

export const withoutDressing = (range: Range) => {
  const between = range.cloneContents();
  for (const one of between.querySelectorAll(DRESSING)) one.remove();
  return between;
};

export const sideOf = (holder: Element, node: Node, offset: number, back: boolean) => {
  const side = holder.ownerDocument.createRange();
  side.selectNodeContents(holder);
  if (back) side.setEnd(node, offset);
  else side.setStart(node, offset);
  return side;
};

export const emptyOfWords = (range: Range) => {
  const between = withoutDressing(range);
  return shownWords(between.textContent ?? "") === "" && !between.querySelector(ATOMS);
};

export const wordsStartAt = (holder: Element, node: Node, offset: number) =>
  emptyOfWords(sideOf(holder, node, offset, true));

export const wordsEndAt = (holder: Element, node: Node, offset: number) =>
  emptyOfWords(sideOf(holder, node, offset, false));

// A task's page keeps its sections in place, unless its shape itself is being changed.
export const sectioned = (page: Document) => {
  const look = page.documentElement.classList;
  return look.contains("untitled") && !look.contains("shaping");
};

// A field laid over the page or inside it, as a link's address or a table's cell, writes its own words.
export const onSheet = (page: Document, event: Event) => {
  const target = event.target as Element | null;
  if (target?.closest?.(FIELDS)) return false;
  return Boolean(page.querySelector(".page")?.contains(target));
};

// A caret on an empty line measures nothing, so the line's own element stands for it, never the whole sheet.
// A caret between letters often measures nothing, so a letter beside it tells which line it stands on.
export const caretBox = (range: Range): DOMRect | null => {
  const box =
    typeof range.getBoundingClientRect === "function" ? range.getBoundingClientRect() : null;
  if (box && (box.width || box.height)) return box;
  const node = range.startContainer;
  if (node.nodeType !== Node.TEXT_NODE || !node.ownerDocument) return null;
  const length = (node as Text).length;
  const at = range.startOffset;
  if (!length) return null;
  const probe = node.ownerDocument.createRange();
  probe.setStart(node, at < length ? at : at - 1);
  probe.setEnd(node, at < length ? at + 1 : at);
  const letter = probe.getClientRects?.()[0] ?? null;
  return letter?.height ? letter : null;
};

export const lineOfCaret = (range: Range | null | undefined): Element | null => {
  const node = range?.startContainer;
  if (!node) return null;
  const element = elementOf(node);
  const inside = element?.matches(".page") ? element.childNodes[range.startOffset] : null;
  const line = inside?.nodeType === Node.ELEMENT_NODE ? (inside as Element) : element;
  return line && !line.matches(".page") ? line : null;
};

// The sheet is written on whole, but a table, a drawing or a rule is changed by its own hands.
// A task's labels are filled under, not renamed, until its sections are asked for; then only they are written.
// Setting an attribute to the value it holds is still a change to the engine, so only real changes are written.
const said = (one: Element, name: string, value: string | null) => {
  if (one.getAttribute(name) === value) return;
  if (value === null) one.removeAttribute(name);
  else one.setAttribute(name, value);
};

export const opened = (page: Document, laid?: readonly Element[]) => {
  const sheet = page.querySelector<HTMLElement>(".page");
  if (!sheet) return;
  said(sheet, "contenteditable", "true");
  if (!sheet.spellcheck) sheet.spellcheck = true;
  const look = page.documentElement.classList;
  const task = look.contains("untitled");
  const shaping = task && look.contains("shaping");
  for (const one of laid ?? sheet.children) {
    const label = /^H[1-6]$/.test(one.tagName);
    const free = shaping ? label : one.matches(WRITABLE) && !(task && label);
    said(one, "contenteditable", free ? null : "false");
  }
  const within = (selector: string) =>
    laid
      ? laid.flatMap((one) => [
          ...(one.matches(selector) ? [one] : []),
          ...one.querySelectorAll(selector),
        ])
      : Array.from(sheet.querySelectorAll(selector));
  for (const one of within(DRAWN_WITHIN)) said(one, "contenteditable", "false");
  // A step's box and its ↗ are no place for the caret, so ↑ and ↓ go from step to step.
  for (const one of within(".drop-section, .doc-card, .check, .to-part"))
    said(one, "contenteditable", "false");
  for (const box of within("li.task > .check")) roomBeside(box);
  for (const piece of within(LINE_PIECE)) roomAfter(piece);
  // Code is spelled as the language wants it, so the system's speller has nothing to say there.
  for (const one of within(LITERAL)) said(one, "spellcheck", "false");
};

// A page laid at its full height, as a task's, scrolls in the window around its frame, not in itself.
export const scrolledAround = (page: Document): HTMLElement[] => {
  const frame = page.defaultView?.frameElement as HTMLElement | null;
  const outside = frame?.ownerDocument.defaultView;
  const found: HTMLElement[] = [];
  for (let at = frame?.parentElement; at && outside; at = at.parentElement) {
    if (at.scrollHeight <= at.clientHeight) continue;
    if (/(auto|scroll)/.test(outside.getComputedStyle(at).overflowY)) found.push(at);
  }
  return found;
};
