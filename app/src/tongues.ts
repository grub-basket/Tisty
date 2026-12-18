import { laidIn } from "tisty-editor/read";
import { docDated, docDress } from "./api/documents";
import type { Filed } from "./core";
import { locale } from "./locales";

export { docDated, docDress, docTongue, docTranslate } from "./api/documents";

export const dressAll = (
  own: Filed | undefined,
  tongues: number,
  body: string,
  failed: (problem: unknown) => void,
  design?: string,
): void => {
  if (!own || own.pageOf || tongues < 2) return;
  const laid = laidIn(body);
  docDress(own.id, laid.paper ?? "a4", laid.sheets, laid.landscape, design).catch(failed);
};

export const datedAll = (
  own: Filed | undefined,
  tongues: number,
  day: string | null,
  failed: (problem: unknown) => void,
): void => {
  if (!own || own.pageOf || tongues < 2) return;
  docDated(own.id, day).catch(failed);
};

const CHOSEN = "tisty.tongue.";

// The reader's own choice, kept on this computer: which language a group opens in is nobody else's.
export const chosenTongue = (anchor: string): string | null => {
  try {
    return localStorage.getItem(CHOSEN + anchor);
  } catch {
    return null;
  }
};

export const chooseTongue = (anchor: string, lang: string) => {
  try {
    localStorage.setItem(CHOSEN + anchor, lang);
  } catch {
    // Without storage the choice lasts until the window closes, which is all it loses.
  }
};

/// A language by its own name, as a reader of it would look for it: «Español», «English».
export const tongueName = (tag: string): string => {
  try {
    const said = new Intl.DisplayNames([tag], { type: "language" }).of(tag);
    return said ? said.charAt(0).toLocaleUpperCase(tag) + said.slice(1) : tag;
  } catch {
    return tag;
  }
};

const base = (tag: string | null | undefined) => tag?.split("-")[0].toLowerCase();

/// The languages a document is one of, in the order they joined; empty when it stands alone.
export const tonguesOf = (docs: readonly Filed[], doc: Filed | undefined): Filed[] => {
  const anchor = doc?.tongue?.[0];
  if (!anchor) return [];
  return docs
    .filter((one) => one.tongue?.[0] === anchor)
    .sort((a, b) => (a.tongue?.[1] ?? 0) - (b.tongue?.[1] ?? 0));
};

export const droppedTogether = (docs: readonly Filed[], doc: Filed): Filed[] => {
  const kin = tonguesOf(docs, doc).filter((one) => one.folder === doc.folder);
  return kin.length > 1 ? kin : [doc];
};

export const tonguesNamed = (tongues: readonly Filed[]): string =>
  tongues.map((one) => tongueName(one.lang ?? "")).join(", ");

/// The one a group opens in: the one open now, the reader's choice, the app's language, the first.
export const preferred = (members: readonly Filed[], open?: string | null): Filed | undefined => {
  const here = members.find((one) => one.file === open);
  if (here) return here;
  const anchor = members[0]?.tongue?.[0];
  const picked = anchor ? chosenTongue(anchor) : null;
  const app = locale();
  return (
    members.find((one) => picked && one.lang === picked) ??
    members.find((one) => one.lang === app) ??
    members.find((one) => base(one.lang) === base(app)) ??
    members[0]
  );
};

/// One row for each group of languages that stand together; the others step aside behind it.
export const shown = (docs: readonly Filed[], open?: string | null): Filed[] => {
  // A page open stands for its document, so the tree keeps the language it belongs to.
  const page = docs.find((one) => one.file === open && one.pageOf);
  const cover = page ? docs.find((one) => one.id === page.pageOf)?.file : open;
  const groups = new Map<string, Filed[]>();
  for (const one of docs) {
    if (!one.tongue) continue;
    const key = `${one.tongue[0]}|${one.folder ?? ""}|${one.away}`;
    groups.set(key, [...(groups.get(key) ?? []), one]);
  }
  const standing = new Set<string>();
  for (const members of groups.values()) {
    members.sort((a, b) => (a.tongue?.[1] ?? 0) - (b.tongue?.[1] ?? 0));
    const one = preferred(members, cover);
    if (one) standing.add(one.id);
  }
  return docs.filter((one) => !one.tongue || standing.has(one.id));
};

/// The page at the same place in another language, or that document when it has fewer pages.
export const twinOf = (docs: readonly Filed[], here: Filed, tongue: Filed): Filed => {
  if (!here.pageOf) return tongue;
  const at = docs
    .filter((one) => one.pageOf === here.pageOf)
    .findIndex((one) => one.id === here.id);
  return docs.filter((one) => one.pageOf === tongue.id)[at] ?? tongue;
};
