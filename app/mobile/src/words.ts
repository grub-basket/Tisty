import type app from "@locales/en/app/app.json";
import type mobile from "@locales/en/app/mobile.json";
import i18next from "i18next";
import type { Say } from "tisty-editor/read";

type Group = Record<string, string>;

export type Word = keyof (typeof app & typeof mobile) & string;

export type Counted = Word extends infer K ? (K extends `${infer Base}_one` ? Base : never) : never;

const FALLBACK = "en";

const codeOf = (path: string): string => /locales\/([^/]+)\//.exec(path)?.[1] ?? path;

// Only English and the spoken language are fetched, so the first paint carries no other dictionary.
const files = {
  ...import.meta.glob<Group>("@locales/*/app/app.json", { import: "default" }),
  ...import.meta.glob<Group>("@locales/*/app/mobile.json", { import: "default" }),
};

const words = i18next.createInstance();
words.init({
  resources: {},
  lng: FALLBACK,
  fallbackLng: FALLBACK,
  initAsync: false,
  keySeparator: false,
  nsSeparator: false,
  returnNull: false,
  interpolation: { escapeValue: false },
});

const codes = [...new Set(Object.keys(files).map(codeOf))];
const loaded = new Set<string>();

const load = async (code: string): Promise<void> => {
  if (loaded.has(code)) return;
  const groups = await Promise.all(
    Object.entries(files)
      .filter(([path]) => codeOf(path) === code)
      .map(([, file]) => file()),
  );
  words.addResourceBundle(code, "translation", Object.assign({}, ...groups), true, true);
  loaded.add(code);
};

export const matched = (tag: string): string => {
  const wanted = tag.replace(/_/g, "-").split(".")[0].toLowerCase();
  const base = wanted.split("-")[0];
  return (
    codes.find((one) => one.toLowerCase() === wanted) ??
    codes.find((one) => one.toLowerCase() === base) ??
    FALLBACK
  );
};

let tag = FALLBACK;
let spoken = FALLBACK;

export const prepare = async (asked?: string | null): Promise<void> => {
  tag = asked || (typeof navigator === "undefined" ? FALLBACK : navigator.language);
  const chosen = matched(tag);
  await Promise.all([load(FALLBACK), load(chosen)]);
  spoken = chosen;
  if (typeof document !== "undefined") document.documentElement.lang = spoken;
};

export const locale = (): string => tag;

export const t = (key: Word, name?: string | number, other?: string | number): string =>
  String(
    words.t(key, {
      lng: spoken,
      replace: { name: name === undefined ? "" : String(name), other: other ?? "" },
    }),
  );

const CODE = /^[a-z][A-Za-z0-9]*$/;

// A refusal speaks through its code, as on the desktop; the shell's own English never reaches the person.
export const plainly = (refusal: { code: string; name?: string }): string => {
  if (CODE.test(refusal.code) && words.exists(refusal.code, { lng: spoken })) {
    return t(refusal.code as Word, refusal.name);
  }
  console.warn("tisty: the shell said", refusal.name ?? refusal.code);
  return t("mobileFailed");
};

export const perCount = (key: Counted, count: number): string =>
  String(words.t(key, { lng: spoken, count, replace: { count } }));

export const say: Say = (word, ...filled) => t(word as Word, filled[0], filled[1]);
