import { docFacts, pagePdf } from "../core";
import { wholeStamp } from "../format";
import { valuesIn } from "../front";
import { t } from "../locales";
import { placeSaid } from "./pagePlaces";
import { type PaperSheet, webPage } from "./webPage";

export interface Told {
  readonly label: string;
  readonly said: string;
}

export interface Stamp {
  readonly card?: readonly Told[];
  readonly credited?: boolean;
}

const dated = (when: number): string => wholeStamp(new Date(when * 1000));

const declared = (body: string, key: string): string | undefined =>
  valuesIn(body, key)?.join(", ").trim() || undefined;

// What the document says of itself goes before what Tisty saw happen to it.
export const factsCard = async (file: string, body: string): Promise<Told[] | undefined> => {
  const facts = await docFacts(file).catch(() => null);
  const author = declared(body, "author");
  const rows: [Parameters<typeof t>[0], string | null | undefined][] = [
    ["pdfAuthor", author ?? facts?.signedAs],
    // An author the document declares is not the one the log saw edit it.
    ["pdfEditor", author ? null : facts?.editedAs],
    ["pdfVersion", declared(body, "version")],
    ["pdfDate", declared(body, "date")],
    ["pdfMade", facts?.made ? dated(facts.made) : null],
    ["pdfWrote", facts?.wrote ? dated(facts.wrote) : null],
  ];
  const told = rows.flatMap(([label, said]) => (said ? [{ label: t(label), said }] : []));
  return told.length ? told : undefined;
};

export interface Stamping {
  readonly covered: boolean;
  readonly credited: boolean;
}

export const STAMPING: Stamping = { covered: false, credited: false };

// The card goes on a cover of its own, so the pages after it are the sheets seen on screen.
export const stampOf = async (
  file: string,
  body: string,
  { covered, credited }: Stamping,
): Promise<Stamp> => ({ card: covered ? await factsCard(file, body) : undefined, credited });

// The PDF is the web page on paper, laid out by the window's own engine.
export const pdfOf = async (bodies: string[], sheet: PaperSheet): Promise<Blob> => {
  const page = await webPage(bodies, "", sheet);
  const paper = sheet.landscape ? `${sheet.leaf}-landscape` : sheet.leaf;
  return new Blob([new Uint8Array(await pagePdf(page, paper))], { type: "application/pdf" });
};

export interface Seen {
  /** The blocks that open a sheet on screen, by where they sit in the text. */
  readonly turns: string[];
  /** The folded blocks left open on screen, which print open where they are. */
  readonly opened: string[];
  /** The tables that, with every word whole, are wider than the paper's text. */
  readonly wide: string[];
}

const placed = (all: Iterable<Element | null>): string[] =>
  Array.from(all).flatMap((one) => {
    const at = placeSaid(one);
    return at ? [at] : [];
  });

// A table stretches to its box, so the width it needs is only seen with it pressed to its narrowest.
const narrowest = (table: HTMLElement): number => {
  const was = table.style.width;
  table.style.width = "min-content";
  const needs = table.offsetWidth;
  table.style.width = was;
  return needs;
};

const onPaper = <T>(page: Document | Element | null | undefined, measure: () => T): T => {
  const shown = page && ("documentElement" in page ? page : page.ownerDocument);
  const root = shown?.documentElement;
  if (!shown || !root?.classList.contains("lively")) return measure();
  const sheet = shown.scrollingElement;
  const top = sheet?.scrollTop ?? 0;
  root.classList.remove("lively");
  try {
    return measure();
  } finally {
    root.classList.add("lively");
    if (sheet) sheet.scrollTop = top;
  }
};

const blocksOf = (page: Document | Element | null | undefined, kind: string): HTMLElement[] => {
  if (!page) return [];
  const scope = page.nodeType === 1 ? ":scope" : ".page";
  return Array.from(page.querySelectorAll<HTMLElement>(`${scope} > ${kind}`));
};

// The page as it is drawn on screen: where its sheets turn, which folds are open, which tables outgrow the paper.
export const seenIn = (
  page: Document | Element | null | undefined,
  across = Number.POSITIVE_INFINITY,
): Seen => ({
  turns: placed(blocksOf(page, ".sheet-turn").map((one) => one.nextElementSibling)),
  opened: placed(page?.querySelectorAll("details[open]") ?? []),
  wide: onPaper(page, () =>
    placed(
      blocksOf(page, ".table").filter((one) => {
        const table = one.querySelector<HTMLElement>(":scope > table");
        return table !== null && narrowest(table) > across;
      }),
    ),
  ),
});

// The whole-document editor hides the page drawn when it opened, so what the PDF needs is drawn again from the words now.
export const seenNow = async (
  page: Document | null | undefined,
  body: string,
  draw: (body: string) => Promise<string>,
  across = Number.POSITIVE_INFINITY,
): Promise<Seen> => {
  if (!page?.querySelector(".page.whole")) return seenIn(page, across);
  const apart = page.createElement("div");
  apart.className = "page";
  apart.style.cssText = "position:absolute;left:-100000px;top:0;visibility:hidden";
  apart.innerHTML = await draw(body);
  page.body.append(apart);
  try {
    return seenIn(apart, across);
  } finally {
    apart.remove();
  }
};
