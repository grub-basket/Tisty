import type agents from "@locales/en/app/agents.json";
import type app from "@locales/en/app/app.json";
import type connected from "@locales/en/app/connected.json";
import type editing from "@locales/en/app/editing.json";
import type help from "@locales/en/app/help.json";
import type layers from "@locales/en/app/layers.json";
import type plugins from "@locales/en/app/plugins.json";
import type relay from "@locales/en/app/relay.json";
import type relayRecord from "@locales/en/app/relayRecord.json";
import type tips from "@locales/en/app/tips.json";
import i18next from "i18next";
import { cloudOf } from "./clouds";

type Group = Record<string, string>;
type Meta = { name?: string };
export type Word = keyof (typeof app &
  typeof agents &
  typeof connected &
  typeof editing &
  typeof help &
  typeof layers &
  typeof plugins &
  typeof relay &
  typeof relayRecord &
  typeof tips) &
  string;

export interface Tongue {
  code: string;
  name: string;
  texts: Group;
}

const FALLBACK = "en";

const codeOf = (path: string): string => /locales\/([^/]+)\//.exec(path)?.[1] ?? path;

/// A language is a folder with a `meta.json`; its `app/*.json` groups join in one dictionary.
export const gathered = (metas: Record<string, Meta>, groups: Record<string, Group>): Tongue[] =>
  Object.entries(metas).map(([path, meta]) => {
    const code = codeOf(path);
    const texts = Object.entries(groups)
      .filter(([one]) => codeOf(one) === code)
      .map(([, group]) => group);
    return { code, name: meta.name ?? code, texts: Object.assign({}, ...texts) };
  });

const tongues = gathered(
  import.meta.glob<Meta>("@locales/*/meta.json", { eager: true, import: "default" }),
  import.meta.glob<Group>("@locales/*/app/*.json", { eager: true, import: "default" }),
);

const words = i18next.createInstance();
words.init({
  resources: Object.fromEntries(tongues.map((one) => [one.code, { translation: one.texts }])),
  lng: FALLBACK,
  fallbackLng: FALLBACK,
  initAsync: false,
  keySeparator: false,
  nsSeparator: false,
  returnNull: false,
  interpolation: { escapeValue: false },
});

export const spokenTongues = (): { code: string; name: string }[] =>
  tongues
    .map(({ code, name }) => ({ code, name }))
    .sort((a, b) => a.name.localeCompare(b.name, FALLBACK));

/// The folder a tag is spoken in: the whole tag first, then its language alone.
export const matched = (tag: string, codes: readonly string[]): string | undefined => {
  const wanted = tag.replace(/_/g, "-").split(".")[0].toLowerCase();
  const base = wanted.split("-")[0];
  return (
    codes.find((one) => one.toLowerCase() === wanted) ??
    codes.find((one) => one.toLowerCase() === base)
  );
};

let code = navigator.language;
let spoken = FALLBACK;

const hearers = new Set<() => void>();
let heardAs = "";

export const tongueNow = (): string => `${spoken}|${code}`;

export const onTongue = (hear: () => void): (() => void) => {
  hearers.add(hear);
  return () => {
    hearers.delete(hear);
  };
};

export function adopt(configured?: string) {
  code = configured ?? navigator.language;
  spoken =
    matched(
      code,
      tongues.map((one) => one.code),
    ) ?? FALLBACK;
  if (tongueNow() === heardAs) return;
  heardAs = tongueNow();
  for (const one of [...hearers]) one();
}

adopt();

export const locale = (): string => code;

/// The tags a choice is looked up by: the whole tag, then its language alone, then English.
export const chainOf = (): string[] => {
  const wanted = code.replace(/_/g, "-").split(".")[0].toLowerCase();
  return [...new Set([wanted, wanted.split("-")[0], FALLBACK])];
};

/// Which published help the language reads: its words say it, so a language without help reads English's.
export const docsInSpanish = (): boolean => t("helpDocsIn") === "es";

/// What a language-keyed table holds for the spoken language, falling back through the chain.
export const inTongue = <T>(options: Record<string, T>): T | undefined => {
  const keyed = new Map(Object.entries(options).map(([tag, one]) => [tag.toLowerCase(), one]));
  for (const tag of chainOf()) if (keyed.has(tag)) return keyed.get(tag);
  return undefined;
};

let spokenOf = "google";

export function speakOf(provider?: string | null) {
  spokenOf = provider ?? "google";
}

export const hole = (name: string): string => `{{${name}}}`;

const variantOf = (key: Word, variant?: string): string => {
  if (!variant) return key;
  const word = `${key}_${variant}`;
  return words.exists(word, { lng: spoken }) ? word : key;
};

const say = (key: Word, provider: string, holes?: Group): string => {
  const cloud = cloudOf(provider);
  return String(
    words.t(variantOf(key, cloud?.variant), {
      lng: spoken,
      replace: { cloud: cloud?.shown ?? provider, maker: cloud?.maker ?? provider, ...holes },
    }),
  );
};

export const said = (key: Word, provider: string): string => say(key, provider);

/// The words that come in one form per amount: `key_one`, `key_other` and the rest the language has.
export type Counted = Word extends infer K ? (K extends `${infer Base}_one` ? Base : never) : never;

/// A text said for an amount, in the form the spoken language gives that amount; `{{count}}` carries it.
export const perCount = (key: Counted, count: number, holes?: Group): string =>
  String(words.t(key, { lng: spoken, count, replace: { count, ...holes } }));

export const t = (key: Word): string => said(key, spokenOf);

const SOUGHT_IN = ["es", "en"] as const;

/** A text as it is said here and in the languages every search also understands. */
export const saidInEach = (key: Word): string[] => [
  ...new Set([t(key), ...SOUGHT_IN.map((lng) => String(words.t(key, { lng })))]),
];

export const soughtBy = (key: Word): string => saidInEach(key).join(" ");

export const told = (key: Word, holes: Group): string => say(key, spokenOf, holes);

export const cloudNamed = (provider?: string | null): string =>
  said("cloudChosen", provider ?? "google");

export const filled = (text: string, name: string, other?: string): string =>
  text
    .split(hole("name"))
    .join(name)
    .split(hole("other"))
    .join(other ?? "");

export const fill = (key: Word, name: string, other?: string): string =>
  told(key, { name, other: other ?? "" });
