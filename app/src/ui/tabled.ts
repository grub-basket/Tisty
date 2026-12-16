import { asking, BOXES, type TableAct, TYPES, tablesIn } from "tisty-editor/read";
import { fill, t } from "../locales";
import { carrying } from "./carrying";
import { letterOf, modKey, moveKey } from "./macKeys";
import { placeOf, samePlace } from "./pagePlaces";

export type Sorting = { readonly column: number; readonly down: boolean; readonly order: number[] };

export type Filtering = {
  readonly column: number;
  readonly kind: "has" | "is" | "yes" | "no" | "soon" | "past";
  readonly said: string;
  readonly label: string;
};

/** How a table is shown on screen only: its order and what it hides, never written unless asked. */
export type Viewing = { readonly sort?: Sorting; readonly filters: Filtering[] };

const headsOf = (box: Element): HTMLTableCellElement[] =>
  Array.from(box.querySelectorAll<HTMLTableCellElement>(":scope > table > thead th"));

const rowsOf = (box: Element): HTMLTableRowElement[] =>
  Array.from(box.querySelectorAll<HTMLTableRowElement>(":scope > table > tbody > tr"));

export const rowsCount = (page: Document, nth: number): number => {
  const box = tablesIn(page)[nth];
  return box ? rowsOf(box).length : 0;
};

// The type's words live in a mark of their own, which is no part of the column's name.
const headed = (head: Element): string =>
  Array.from(head.childNodes)
    .filter((one) => !(one.nodeType === Node.ELEMENT_NODE && (one as Element).matches(".col-type")))
    .map((one) => one.textContent ?? "")
    .join("")
    .replace("⋯", "")
    .trim();

export const typeSaid = (head: HTMLElement): string => {
  const label = TYPES.find(([word]) => word === head.dataset.type)?.[1];
  if (!label) return "";
  const currency = head.dataset.type === "money" ? head.dataset.currency : "";
  return currency ? `${t(label)} · ${currency}` : t(label);
};

// The page arrives inert; the window adds what lets each table be written in place.
// A page only read keeps the heads that sort and filter; the grips and the new row write, so they stay away.
export const tabled = (page: Document, writable = true) => {
  for (const box of tablesIn(page)) dressedTable(page, box, writable);
};

const writtenIn = (page: Document, box: Element) => {
  rowsOf(box).forEach((row, at) => {
    const first = row.cells[0];
    if (!first) return;
    const grip = asking(page, "row", fill("tableRowMenu", String(at + 1)), "", { row: at });
    grip.classList.add("row-grip");
    first.prepend(grip);
  });
  const adding = asking(page, "rowAdd", t("tableRowAdd"), `+ ${t("tableRowAdd")}`);
  adding.classList.add("row-add");
  box.append(adding);
};

// A page drawn again keeps the table it already dressed, so turning to reading or back changes only its grips.
const rewritten = (page: Document, box: Element, writable: boolean) => {
  if (box.hasAttribute("data-read") !== writable) return;
  if (writable) {
    box.removeAttribute("data-read");
    return writtenIn(page, box);
  }
  box.setAttribute("data-read", "");
  for (const one of box.querySelectorAll(".row-grip, :scope > .row-add")) one.remove();
};

export const dressedTable = (page: Document, box: Element, writable = true) => {
  if (box.classList.contains("dressed")) return rewritten(page, box, writable);
  box.classList.add("dressed");
  if (!writable) box.setAttribute("data-read", "");
  const bar = page.createElement("div");
  bar.className = "table-bar";
  bar.hidden = true;
  box.prepend(bar);
  headsOf(box).forEach((head, column) => {
    head.setAttribute("aria-sort", "none");
    const name = headed(head) || String(column + 1);
    const type = typeSaid(head);
    if (type) {
      const shown = page.createElement("span");
      shown.className = "col-type";
      shown.setAttribute("aria-hidden", "true");
      shown.textContent = type;
      head.append(shown);
    }
    const label = type ? fill("tableColumnMenuTyped", name, type) : fill("tableColumnMenu", name);
    head.append(asking(page, "column", label, "⋯", { column }));
  });
  rowsOf(box).forEach((row, at) => {
    row.dataset.row = String(at);
  });
  if (writable) writtenIn(page, box);
};

// A click inside a dressed table: a cell to write, a head to sort by, or nothing of the table's.
export const tableClicked = (
  target: Element,
): { act: TableAct; row: number; column: number } | null => {
  if (!target.closest(`${BOXES}.dressed`) || target.closest(".table-input, .col-grip")) return null;
  const cell = target.closest<HTMLTableCellElement>("td, th");
  if (!cell) return null;
  if (cell.tagName === "TH")
    return { act: headed(cell) ? "sort" : "cell", row: -1, column: cell.cellIndex };
  const row = cell.closest<HTMLTableRowElement>("tbody > tr")?.dataset.row;
  if (row === undefined) return null;
  return { act: "cell", row: Number(row), column: cell.cellIndex };
};

export const nthOf = (page: Document, at: [number, number]): number =>
  tablesIn(page).findIndex((one) => samePlace(one, at));

export const tablePlace = (page: Document, nth: number): [number, number] | null =>
  placeOf(tablesIn(page)[nth]);

export const cellOf = (
  page: Document,
  nth: number,
  row: number,
  column: number,
): HTMLTableCellElement | null => {
  const box = tablesIn(page)[nth];
  if (!box) return null;
  if (row < 0) return headsOf(box)[column] ?? null;
  const line = rowsOf(box).find((one) => one.dataset.row === String(row));
  return line?.cells[column] ?? null;
};

export const headsNamed = (page: Document, nth: number): string[] =>
  headsOf(tablesIn(page)[nth] ?? page.createElement("div")).map(headed);

/** The rows shown, top to bottom, by their place in the file. */
export const rowsShown = (page: Document, nth: number): number[] =>
  rowsOf(tablesIn(page)[nth] ?? page.createElement("div"))
    .filter((one) => !one.hidden)
    .map((one) => Number(one.dataset.row));

const keyOf = (cell: HTMLTableCellElement | undefined): string =>
  cell?.dataset.key ?? cell?.textContent?.trim().toLowerCase() ?? "";

// A date or a yes is known only by the key the core gave it; a value written amiss has none and is kept out.
const passes = (cell: HTMLTableCellElement | undefined, one: Filtering, today: string): boolean => {
  const read = cell?.dataset.key;
  if (one.kind === "has")
    return (cell?.textContent ?? "").toLowerCase().includes(one.said.toLowerCase());
  if (one.kind === "is")
    return keyOf(cell)
      .split(",")
      .some((part) => part.trim() === one.said);
  if (one.kind === "yes") return read === "1";
  if (one.kind === "no") return read === "0" || (read === undefined && !cell?.textContent?.trim());
  if (one.kind === "soon") return read !== undefined && read >= today;
  return read !== undefined && read < today;
};

// The order and the hiding are laid on the drawn rows; the file and the totals stay as they are.
export const viewed = (page: Document, nth: number, view: Viewing | undefined, today: string) => {
  const box = tablesIn(page)[nth];
  const body = box?.querySelector<HTMLElement>(":scope > table > tbody");
  if (!box || !body) return;
  const rows = rowsOf(box);
  const byPlace = new Map(rows.map((one) => [Number(one.dataset.row), one]));
  const order =
    view?.sort?.order ?? rows.map((one) => Number(one.dataset.row)).sort((a, b) => a - b);
  for (const at of order) {
    const row = byPlace.get(at);
    if (row) body.append(row);
  }
  const filters = view?.filters ?? [];
  for (const row of rows) {
    row.hidden = !filters.every((one) => passes(row.cells[one.column], one, today));
  }
  headsOf(box).forEach((head, column) => {
    const sorted = view?.sort?.column === column;
    head.setAttribute(
      "aria-sort",
      sorted ? (view?.sort?.down ? "descending" : "ascending") : "none",
    );
  });
  barred(page, box, view);
};

const barred = (page: Document, box: HTMLElement, view: Viewing | undefined) => {
  const bar = box.querySelector<HTMLElement>(":scope > .table-bar");
  if (!bar) return;
  bar.replaceChildren();
  const sort = view?.sort;
  if (sort) {
    const said = page.createElement("span");
    said.textContent = fill(
      "tableSortedBy",
      headsNamed(page, tablesIn(page).indexOf(box))[sort.column] ?? "",
    );
    const kept = box.hasAttribute("data-read")
      ? []
      : [asking(page, "keep", t("tableKeepOrder"), t("tableKeepOrder"))];
    bar.append(said, ...kept, asking(page, "unsort", t("tableUnsort"), t("tableUnsort")));
  }
  (view?.filters ?? []).forEach((one, at) => {
    const chip = page.createElement("span");
    chip.className = "table-chip";
    chip.textContent = one.label;
    chip.append(asking(page, "unfilter", fill("tableFilterOff", one.label), "×", { column: at }));
    bar.append(chip);
  });
  bar.hidden = bar.childElementCount === 0;
};

/** How the writing in a cell ended: where the caret goes next, or nowhere. */
export type Leaving =
  | "enter"
  | "below"
  | "out"
  | "tab"
  | "back"
  | "up"
  | "down"
  | "blur"
  | "cancel";

// A plain field over the cell: what it holds is the cell's Markdown, and the core writes it back.
export const typing = (
  holder: HTMLElement,
  said: string,
  label: string,
  done: (said: string, how: Leaving) => void,
  inRows = false,
  menu?: () => void,
): HTMLInputElement => {
  const input = holder.ownerDocument.createElement("input");
  input.className = "table-input";
  input.value = said;
  input.setAttribute("aria-label", label);
  let ended = false;
  const end = (how: Leaving) => {
    if (ended) return;
    ended = true;
    input.remove();
    done(input.value, how);
  };
  // What is typed here is the cell's, never a shortcut of the page around it.
  input.addEventListener("keydown", (event) => {
    // The view's own switch closes the cell and goes on to the page, which turns once its words are saved.
    if (modKey(event) && letterOf(event) === "e") return end("blur");
    event.stopPropagation();
    if (menu && event.key === "Enter" && event.altKey && !event.ctrlKey && !event.metaKey) {
      event.preventDefault();
      end("blur");
      menu();
      return;
    }
    // In a row, ↓ goes to the cell under it and Ctrl+Enter leaves the table for the line under it.
    const plain = !event.shiftKey && !event.ctrlKey && !event.metaKey && !event.altKey;
    const ways: Record<string, Leaving | undefined> = {
      Enter: inRows && modKey(event) ? "out" : "enter",
      Escape: "cancel",
      Tab: event.shiftKey ? "back" : "tab",
      ArrowUp: moveKey(event) ? "up" : undefined,
      ArrowDown: moveKey(event) ? "down" : inRows && plain ? "below" : undefined,
    };
    const how = ways[event.key];
    if (!how) return;
    event.preventDefault();
    end(how);
  });
  input.addEventListener("blur", (event) => {
    if ((event.relatedTarget as Element | null)?.closest?.(".cell-bar")) return;
    end("blur");
  });
  holder.append(input);
  input.focus();
  input.select();
  return input;
};

/** Where the caret goes after a cell, among the rows shown: a cell, a new row past the last, or nowhere. */
export const beside = (
  shown: number[],
  heads: number,
  row: number,
  column: number,
  how: Leaving,
): { row: number; column: number } | "new" | null => {
  const at = shown.indexOf(row);
  if (how === "tab") {
    if (column + 1 < heads) return { row, column: column + 1 };
    return at + 1 < shown.length ? { row: shown[at + 1], column: 0 } : "new";
  }
  if (how === "back") {
    if (column > 0) return { row, column: column - 1 };
    return at > 0 ? { row: shown[at - 1], column: heads - 1 } : null;
  }
  if (how === "enter" || how === "below") {
    if (row < 0) return shown.length ? { row: shown[0], column } : null;
    return at >= 0 && at + 1 < shown.length ? { row: shown[at + 1], column } : null;
  }
  return null;
};

// The row on its way stays faint, and a line says where it lands: above the row under it going up, below going down.
const marked = (box: HTMLElement, from: number, to: number) => {
  const rows = rowsOf(box);
  const placed = (row: number) => rows.findIndex((one) => Number(one.dataset.row) === row);
  const [whence, whither] = [placed(from), placed(to)];
  rows.forEach((one, at) => {
    one.classList.toggle("row-dragged", at === whence);
    one.classList.toggle("row-landing-above", at === whither && whither < whence);
    one.classList.toggle("row-landing-below", at === whither && whither > whence);
  });
};

// A row's grip is dragged up or down the rows shown; it lands on the row under the pointer.
export const dragging = (
  page: Document,
  moved: (box: HTMLElement, from: number, to: number) => void,
) => {
  page.addEventListener("pointerdown", (event) => {
    const grip = (event.target as Element | null)?.closest?.<HTMLElement>(".row-grip");
    const box = grip?.closest<HTMLElement>(BOXES);
    if (!grip || !box || event.button !== 0) return;
    const from = Number(grip.dataset.row);
    let to = from;
    carrying(page, grip, event, 4, {
      over: (next) => {
        const under = rowsOf(box).find((one) => {
          const edge = one.getBoundingClientRect();
          return !one.hidden && next.clientY >= edge.top && next.clientY < edge.bottom;
        });
        if (under) to = Number(under.dataset.row);
        box.classList.add("row-moving");
        marked(box, from, to);
      },
      ended: () => {
        box.classList.remove("row-moving");
        marked(box, -1, -1);
      },
      dropped: () => {
        if (to !== from) moved(box, from, to);
      },
    });
  });
};

const LETTER = /[\p{L}\p{M}'’]/u;

export const wordNear = (said: string, at: number): string => {
  let from = Math.min(at, said.length);
  let to = from;
  while (from > 0 && LETTER.test(said[from - 1])) from--;
  while (to < said.length && LETTER.test(said[to])) to++;
  const word = said.slice(from, to).replace(/^['’]+|['’]+$/g, "");
  return /\p{L}/u.test(word) ? word : "";
};

const wordPointed = (page: Document, x: number, y: number, cell: Element): string => {
  const range = page.caretRangeFromPoint?.(x, y);
  const node = range?.startContainer;
  if (!range || node?.nodeType !== Node.TEXT_NODE || !cell.contains(node)) return "";
  return wordNear((node as Text).data, range.startOffset);
};

export type CellAsked = {
  readonly box: HTMLElement;
  readonly row: number;
  readonly column: number;
  readonly x: number;
  readonly y: number;
  readonly word: string;
};

export const cellMenus = (page: Document, ask: () => ((asked: CellAsked) => void) | undefined) => {
  page.addEventListener(
    "contextmenu",
    (event) => {
      const asked = ask();
      const target = event.target as Element | null;
      const box = target?.closest?.<HTMLElement>(`${BOXES}.dressed`);
      const cell = target?.closest?.<HTMLTableCellElement>("td, th");
      if (!asked || !box || !cell || target?.closest(".table-bar")) return;
      const row = cell.tagName === "TH" ? -1 : cell.closest<HTMLElement>("tbody > tr")?.dataset.row;
      if (row === undefined) return;
      event.preventDefault();
      event.stopImmediatePropagation();
      const input = target?.closest<HTMLInputElement>(".table-input");
      const edge = cell.getBoundingClientRect();
      const word = input
        ? wordNear(input.value, input.selectionStart ?? 0)
        : wordPointed(page, event.clientX, event.clientY, cell);
      const keyed = Boolean(input) || (event.clientX === 0 && event.clientY === 0);
      asked({
        box,
        row: Number(row),
        column: cell.cellIndex,
        x: keyed ? edge.left : event.clientX,
        y: keyed ? edge.bottom : event.clientY,
        word,
      });
    },
    true,
  );
};
