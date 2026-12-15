import { stored } from "./stored";

const MOST_DOCS = 200;

const opened = stored<Record<string, string[]>>("tisty.folds", (said) =>
  Object.fromEntries(
    Object.entries(said).filter(
      (pair): pair is [string, string[]] =>
        Array.isArray(pair[1]) && pair[1].every((one) => typeof one === "string"),
    ),
  ),
);

export const foldKeys = (page: ParentNode): Map<string, HTMLDetailsElement> => {
  const seen = new Map<string, number>();
  const keys = new Map<string, HTMLDetailsElement>();
  for (const fold of page.querySelectorAll<HTMLDetailsElement>("details")) {
    const said = (fold.querySelector(":scope > summary")?.textContent ?? "").trim().slice(0, 120);
    const nth = seen.get(said) ?? 0;
    seen.set(said, nth + 1);
    keys.set(`${said}#${nth}`, fold);
  }
  return keys;
};

export const foldsOf = (doc: string): readonly string[] => opened.current()[doc] ?? [];

export const foldsPut = (doc: string, keys: readonly string[]) => {
  const { [doc]: _was, ...others } = opened.current();
  const next = keys.length ? { ...others, [doc]: [...keys] } : others;
  for (const old of Object.keys(next).slice(0, Math.max(0, Object.keys(next).length - MOST_DOCS)))
    delete next[old];
  opened.put(next);
};

export const foldsRestored = (page: ParentNode, doc: string | undefined) => {
  if (!doc) return;
  const kept = foldsOf(doc);
  if (!kept.length) return;
  const folds = foldKeys(page);
  for (const key of kept) {
    const fold = folds.get(key);
    if (fold) fold.open = true;
  }
  const alive = kept.filter((key) => folds.has(key));
  if (alive.length !== kept.length) foldsPut(doc, alive);
};

export const foldsWatched = (page: Document, doc: () => string | undefined): (() => void) => {
  const toggled = (event: Event) => {
    const id = doc();
    const key = [...foldKeys(page)].find(([, fold]) => fold === event.target)?.[0];
    if (!id || !key) return;
    const was = foldsOf(id);
    const open = (event.target as HTMLDetailsElement).open;
    if (was.includes(key) === open) return;
    foldsPut(id, open ? [...was, key] : was.filter((one) => one !== key));
  };
  page.addEventListener("toggle", toggled, true);
  return () => page.removeEventListener("toggle", toggled, true);
};
