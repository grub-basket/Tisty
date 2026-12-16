import type { Head, Say } from "tisty-sheet";
import type { Field } from "./front";
import type { Paper } from "./paper";
import { besideAbout } from "./sideAbout";
import { besideMore } from "./sideRows";

// Every UTF-16 unit that parts two words: the marks the count leaves out and what `\s` matches.
const PARTS = (() => {
  const parts = new Uint8Array(0x10000);
  for (const one of "#>*_`~[]()!|-") parts[one.charCodeAt(0)] = 1;
  const spaces = [
    0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x20, 0xa0, 0x1680, 0x2028, 0x2029, 0x202f, 0x205f, 0x3000,
    0xfeff,
  ];
  for (const code of spaces) parts[code] = 1;
  for (let code = 0x2000; code <= 0x200a; code++) parts[code] = 1;
  return parts;
})();

const wordsBetween = (body: string, from: number, to: number): number => {
  let words = 0;
  let inside = false;
  for (let at = from; at < to; at++) {
    const parts = PARTS[body.charCodeAt(at)] === 1;
    if (!parts && !inside) words++;
    inside = !parts;
  }
  return words;
};

// The words a body holds, its code and its marks left out, as the details count them, in one pass over the text.
export const wordsIn = (body: string): number => {
  let words = 0;
  for (let from = 0; ; ) {
    const open = body.indexOf("```", from);
    const shut = open < 0 ? -1 : body.indexOf("```", open + 3);
    if (shut < 0) return words + wordsBetween(body, from, body.length);
    words += wordsBetween(body, from, open);
    from = shut + 3;
  }
};

export type Turn = { readonly on: boolean; readonly onTurn: (on: boolean) => void };

export type Step = { readonly key: string; readonly label: string; readonly onPick: () => void };

/** One language a document is told in, named in its own words, and the one shown now. */
export type Tongue = Step & {
  readonly lang: string;
  readonly on: boolean;
  readonly away?: boolean;
};

export type Leaf = {
  readonly key: string;
  readonly title: string;
  readonly current?: boolean;
  readonly away?: boolean;
  readonly archived?: boolean;
  readonly flagged?: boolean;
  readonly onPick: () => void;
};

export type Book = {
  readonly up?: { readonly title: string; readonly onPick: () => void };
  readonly said: string;
  readonly pages: readonly Leaf[];
};

export type Facts = {
  readonly body?: string;
  readonly author?: string;
  readonly born?: string;
  readonly editor?: string;
  /** Already in the reader's words, as the host tells dates. */
  readonly made?: string;
  readonly wrote?: string;
  readonly weighs?: string;
  readonly holds?: string;
  readonly fields?: readonly Field[];
  readonly overgrown?: boolean;
  readonly onFront?: () => void;
  readonly tags?: readonly { readonly name: string; readonly times: number }[];
  /** Who edited it under Folio, as whoever handed the parcel over tells it. */
  readonly edited?: Prints;
};

/** Each person beside the fingerprint their own Settings › Security shows, to compare elsewhere. */
export type Prints = {
  readonly label: string;
  readonly note: string;
  readonly rows: readonly (readonly [string, string])[];
};

export type Act = {
  readonly key: string;
  readonly label: string;
  readonly main?: boolean;
  readonly danger?: boolean;
  readonly off?: boolean;
  readonly onPick?: (at: HTMLElement) => void;
};

export type Citer = {
  readonly key: string;
  readonly title: string;
  readonly glyph: "page" | "alignleft" | "archive" | "todo" | "done";
  readonly under?: string;
  readonly away?: boolean;
  readonly onPick: () => void;
};

export type Held = {
  readonly key: string;
  readonly label: string;
  readonly url: string;
  readonly note?: string;
  readonly copy: string;
  readonly onCopy: () => void;
};

export type Pick = {
  readonly key: string;
  readonly label: string;
  readonly on: boolean;
};

export type Tone = Pick & { readonly light: string; readonly dark: string };

export type Letter = Pick & { readonly face: string };

export type Choosing = {
  readonly label: string;
  readonly all: readonly Tone[];
  /** What a design of its own is made of, shown only while one is worn. */
  readonly own?: {
    readonly colors: readonly { readonly label: string; readonly all: readonly Tone[] }[];
    readonly font: { readonly label: string; readonly all: readonly Letter[] };
  };
  readonly onPick: (key: string) => void;
};

/** How wide the text reads, the reader's own: one of a row of widths, the current one on. */
export type Measuring = {
  readonly label: string;
  readonly all: readonly Pick[];
  /** Why the widths wait, when the text follows something else, such as the paper. */
  readonly waiting?: string;
  readonly onPick: (key: string) => void;
};

// Every panel a sheet can have beside it; each place shows the ones it needs, in its order, and the rest are left out.
export type Panel =
  | {
      readonly kind: "title";
      readonly title: string;
      readonly under?: string;
      readonly trail?: readonly Step[];
      readonly tongues?: readonly Tongue[];
      readonly onApart?: () => void;
      readonly onShut?: () => void;
    }
  | {
      readonly kind: "paper";
      readonly leaf: Paper;
      readonly onLeaf: (leaf: Paper) => void;
      readonly sheets?: Turn;
      readonly landscape?: Turn;
      readonly raw?: Turn;
      readonly measure?: Measuring;
      readonly design?: Choosing;
      readonly onExport?: (at: HTMLElement) => void;
      readonly exporting?: boolean;
    }
  | { readonly kind: "index"; readonly heads: readonly Head[]; readonly book?: Book }
  | {
      readonly kind: "facts";
      readonly label: string;
      readonly rows: readonly (readonly [string, string])[];
      readonly acts?: readonly Act[];
    }
  | { readonly kind: "details"; readonly facts: Facts; readonly open?: boolean }
  | { readonly kind: "acts"; readonly acts: readonly Act[] }
  | {
      readonly kind: "cited";
      readonly label: string;
      readonly gist: string;
      readonly none: string;
      readonly citers: readonly Citer[];
      readonly open?: boolean;
    }
  | {
      readonly kind: "held";
      readonly key: string;
      readonly label: string;
      readonly mark?: string;
      readonly gist: string;
      readonly tone?: "warn" | "bad";
      readonly said?: readonly string[];
      readonly prints?: Prints;
      readonly links?: readonly Held[];
      readonly acts?: readonly Act[];
      readonly open?: boolean;
    };

export type About = Extract<Panel, { kind: "title" | "paper" | "index" | "facts" }>;
export type More = Exclude<Panel, About>;

const ABOUT = new Set<Panel["kind"]>(["title", "paper", "index", "facts"]);

const isAbout = (panel: Panel): panel is About => ABOUT.has(panel.kind);

// A row the reader opened or shut stays so while the panels are drawn again.
const folding = (host: HTMLElement) => {
  if (host.dataset.folding) return;
  host.dataset.folding = "on";
  host.addEventListener("click", (event) => {
    const summary = (event.target as Element | null)?.closest?.("summary");
    const row = summary?.parentElement;
    if (row instanceof HTMLDetailsElement) row.dataset.chosen = "";
  });
};

const PRESSABLE = "button, a, summary";

// A control is known again by what it is and says, not by its place, which moves when an outline grows.
const named = (one: Element): string =>
  `${one.tagName}.${one.className}|${one.getAttribute("aria-label") ?? one.textContent}`;

// What the reader was at before the panels are drawn again: where the outline was scrolled and what had the keys.
const heldOn = (host: HTMLElement) => {
  const active = host.ownerDocument.activeElement;
  return {
    scrolled: host.querySelector(".side-index")?.scrollTop ?? 0,
    focused: active && host.contains(active) ? named(active) : null,
  };
};

const heldAgain = (host: HTMLElement, { scrolled, focused }: ReturnType<typeof heldOn>) => {
  const index = host.querySelector(".side-index");
  if (index && scrolled) index.scrollTop = scrolled;
  if (focused === null) return;
  const again = Array.from(host.querySelectorAll<HTMLElement>(PRESSABLE));
  again.find((one) => named(one) === focused)?.focus();
};

// Drawn again whole on every change: it holds a few dozen nodes, and what the reader chose stays chosen.
export const sided = (host: HTMLElement, say: Say, panels: readonly Panel[]) => {
  const page = host.ownerDocument;
  const held = heldOn(host);
  const chosen = new Map(
    Array.from(host.querySelectorAll<HTMLDetailsElement>("details[data-chosen]"), (one) => [
      one.dataset.row,
      one.open,
    ]),
  );
  const top = page.createElement("section");
  top.className = "side-card side-top";
  const more = page.createElement("section");
  more.className = "side-card side-more";
  for (const panel of panels) {
    if (isAbout(panel)) top.append(besideAbout(page, say, panel));
    else more.append(besideMore(page, say, panel));
  }
  host.replaceChildren(...[top, more].filter((card) => card.childElementCount));
  folding(host);
  for (const one of host.querySelectorAll<HTMLDetailsElement>("details[data-row]")) {
    const was = chosen.get(one.dataset.row);
    if (was === undefined) continue;
    one.open = was;
    one.dataset.chosen = "";
  }
  heldAgain(host, held);
};
