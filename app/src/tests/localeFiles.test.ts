import { afterEach, describe, expect, it } from "vitest";
import {
  adopt,
  fill,
  gathered,
  locale,
  matched,
  said,
  speakOf,
  spokenTongues,
  t,
} from "../locales";

type Group = Record<string, unknown>;
type Folder = { meta?: unknown; groups: Record<string, Group> };
type Folders = Record<string, Folder>;

const metaFiles = import.meta.glob<unknown>("@locales/*/meta.json", {
  eager: true,
  import: "default",
});
const groupFiles = import.meta.glob<Group>("@locales/*/app/*.json", {
  eager: true,
  import: "default",
});

const codeOf = (path: string): string => path.split("/locales/")[1].split("/")[0];
const groupOf = (path: string): string => (path.split("/").pop() ?? path).replace(/\.json$/, "");

const folders: Folders = {};
const folderOf = (code: string): Folder => {
  folders[code] ??= { groups: {} };
  return folders[code];
};
for (const [path, meta] of Object.entries(metaFiles)) folderOf(codeOf(path)).meta = meta;
for (const [path, group] of Object.entries(groupFiles))
  folderOf(codeOf(path)).groups[groupOf(path)] = group;

const holesOf = (text: string): string[] =>
  [...new Set([...text.matchAll(/\{\{\s*(\w+)\s*\}\}/g)].map((one) => one[1]))].sort();

const single = (text: string): boolean => /(?<!\{)\{\w+\}(?!\})/.test(text);

const canonical = (code: string): boolean => {
  try {
    return Intl.getCanonicalLocales(code)[0] === code;
  } catch {
    return false;
  }
};

/** Every rule of the translation standard, as a list of problems; missing keys are allowed. */
const problemsOf = (all: Folders): string[] => {
  const problems: string[] = [];
  const english = all.en;
  if (!english) return ["en: the English folder is missing"];
  const englishFiles = Object.keys(english.groups).sort();

  const owner = new Map<string, string>();
  for (const [file, group] of Object.entries(english.groups)) {
    for (const key of Object.keys(group)) {
      const before = owner.get(key);
      if (before && before !== file) problems.push(`en: key ${key} is in ${before} and ${file}`);
      else owner.set(key, file);
    }
  }

  for (const [code, folder] of Object.entries(all)) {
    if (!canonical(code)) problems.push(`${code}: the folder code is not canonical`);
    const name = (folder.meta as { name?: unknown } | undefined)?.name;
    if (typeof name !== "string" || name.trim() === "")
      problems.push(`${code}: meta.json needs a non-empty string name`);

    const files = Object.keys(folder.groups).sort();
    for (const file of englishFiles.filter((one) => !files.includes(one)))
      problems.push(`${code}: missing file ${file}.json`);
    for (const file of files.filter((one) => !englishFiles.includes(one)))
      problems.push(`${code}: extra file ${file}.json`);

    for (const [file, group] of Object.entries(folder.groups)) {
      for (const [key, text] of Object.entries(group)) {
        const where = `${code}/${file}.${key}`;
        if (typeof text !== "string") {
          problems.push(`${where}: not a string`);
          continue;
        }
        if (single(text)) problems.push(`${where}: single-brace placeholder`);
        if (text.includes("$t(")) problems.push(`${where}: nests with $t(`);
        if (code === "en") continue;
        const counted = /_(zero|one|two|few|many)$/.test(key);
        const reference = english.groups[file];
        const base =
          reference?.[key] ??
          (counted ? reference?.[key.replace(/_[a-z]+$/, "_other")] : undefined);
        if (typeof base !== "string") {
          problems.push(`${where}: key not in en/${file}.json`);
          continue;
        }
        const holes = (said: string): string[] =>
          holesOf(said).filter((hole) => !(counted && hole === "count"));
        if (holes(base).join() !== holes(text).join())
          problems.push(`${where}: {{${holes(text)}}} vs en {{${holes(base)}}}`);
      }
    }
  }
  return problems;
};

afterEach(() => {
  speakOf(null);
  adopt("en");
});

describe("the language folders", () => {
  it("are found at the path of the glob, with English and Spanish", () => {
    expect(Object.keys(metaFiles).length).toBeGreaterThanOrEqual(2);
    expect(Object.keys(folders)).toEqual(expect.arrayContaining(["en", "es"]));
    expect(Object.keys(folders.en.groups).sort()).toEqual([
      "agents",
      "app",
      "connected",
      "diagrams",
      "editing",
      "help",
      "layers",
      "mobile",
      "plugins",
      "relay",
      "relayRecord",
      "tips",
      "viewer",
    ]);
  });

  it("follow the standard", () => {
    expect(problemsOf(folders)).toEqual([]);
  });
});

describe("the standard, rule by rule", () => {
  const en: Folder = {
    meta: { name: "English" },
    groups: {
      app: { a: "A {{name}}", b: "B", n_one: "1 item", n_other: "{{count}} items" },
      tips: { c: "C {{x}} {{y}}" },
    },
  };
  const named = (name: string): Folder => ({ meta: { name }, groups: { app: {}, tips: {} } });
  const ok = (over: Partial<Folder> = {}, extra: Folders = {}): Folders => ({
    en,
    es: { meta: { name: "Español" }, groups: { app: { a: "A {{name}}" }, tips: {} }, ...over },
    ...extra,
  });
  const withApp = (app: Group, tips: Group = {}): Partial<Folder> => ({ groups: { app, tips } });

  it("accepts a partial language and a regional variant with empty files", () => {
    expect(problemsOf(ok())).toEqual([]);
    expect(problemsOf(ok({}, { "es-CL": named("Español (Chile)") }))).toEqual([]);
  });

  it("1: fails a missing or an extra file", () => {
    expect(problemsOf(ok({ groups: { app: {} } }))).toEqual(["es: missing file tips.json"]);
    expect(problemsOf(ok({ groups: { app: {}, tips: {}, more: {} } }))).toEqual([
      "es: extra file more.json",
    ]);
  });

  it("2: fails a key English does not have in that file", () => {
    expect(problemsOf(ok(withApp({ zz: "x" })))).toEqual(["es/app.zz: key not in en/app.json"]);
    expect(problemsOf(ok(withApp({ c: "x" })))).toHaveLength(1);
  });

  it("3: fails a different set of {{variables}}", () => {
    expect(problemsOf(ok(withApp({ a: "sin" })))).toHaveLength(1);
    expect(problemsOf(ok(withApp({ a: "{{name}} {{more}}" })))).toHaveLength(1);
    expect(problemsOf(ok(withApp({ a: "{{name}} {{name}}" })))).toEqual([]);
    expect(problemsOf(ok(withApp({}, { c: "{{y}} {{x}}" })))).toEqual([]);
  });

  it("3: lets a plural form other than other say its {{count}} or leave it out", () => {
    expect(problemsOf(ok(withApp({ n_one: "{{count}} cosa" })))).toEqual([]);
    expect(problemsOf(ok(withApp({ n_one: "una cosa", n_many: "{{count}} cosas" })))).toEqual([]);
    expect(problemsOf(ok(withApp({ n_other: "cosas" })))).toHaveLength(1);
    expect(problemsOf(ok(withApp({ n_one: "{{count}} {{name}}" })))).toHaveLength(1);
  });

  it("4: fails a missing meta or a name that is empty or not a string", () => {
    expect(problemsOf(ok({ meta: undefined }))).toHaveLength(1);
    expect(problemsOf(ok({ meta: {} }))).toHaveLength(1);
    expect(problemsOf(ok({ meta: { name: "  " } }))).toHaveLength(1);
    expect(problemsOf(ok({ meta: { name: 3 } }))).toHaveLength(1);
  });

  it("5: fails a value that is not a string", () => {
    expect(problemsOf(ok(withApp({ a: 3 })))).toEqual(["es/app.a: not a string"]);
    expect(problemsOf(ok(withApp({ a: { n: "x" } })))).toHaveLength(1);
  });

  it("6: fails a key in two different English files", () => {
    const twice = ok();
    twice.en = { ...en, groups: { app: { a: "A {{name}}" }, tips: { a: "again" } } };
    expect(problemsOf(twice)).toEqual(["en: key a is in app and tips"]);
  });

  it("7: fails a single-brace placeholder, not a double one", () => {
    expect(problemsOf(ok(withApp({ a: "A {name}" })))).toContain(
      "es/app.a: single-brace placeholder",
    );
    expect(single("a {name} b")).toBe(true);
    expect(single("a {{name}} b")).toBe(false);
    expect(single("{ not a name }")).toBe(false);
  });

  it("8: fails a nested $t(", () => {
    expect(problemsOf(ok(withApp({ a: "A {{name}} $t(b)" })))).toEqual([
      "es/app.a: nests with $t(",
    ]);
  });

  it("9: fails a folder code that is not canonical", () => {
    for (const bad of ["ES", "es_CL", "pt-br", "zh-hant", "e", "not a code"]) {
      expect(problemsOf(ok({}, { [bad]: named("x") })), bad).toContain(
        `${bad}: the folder code is not canonical`,
      );
    }
    for (const good of ["es-CL", "pt-BR", "zh-Hant", "fil"]) {
      expect(problemsOf(ok({}, { [good]: named("x") })), good).toEqual([]);
    }
  });
});

describe("matched", () => {
  const codes = ["en", "es", "es-CL", "pt-BR", "zh-Hant"];

  it("takes the full tag first, then its language alone, ignoring case", () => {
    expect(matched("es-CL", codes)).toBe("es-CL");
    expect(matched("es-AR", codes)).toBe("es");
    expect(matched("es-cl", codes)).toBe("es-CL");
    expect(matched("PT-br", codes)).toBe("pt-BR");
    expect(matched("EN", codes)).toBe("en");
    expect(matched("zh-Hant", codes)).toBe("zh-Hant");
  });

  it("reads underscores and a trailing encoding", () => {
    expect(matched("es_CL", codes)).toBe("es-CL");
    expect(matched("en_US.UTF-8", codes)).toBe("en");
  });

  it("finds nothing for another language, and no region for a bare language", () => {
    expect(matched("fr-FR", codes)).toBeUndefined();
    expect(matched("pt", codes)).toBeUndefined();
    expect(matched("pt-PT", codes)).toBeUndefined();
    expect(matched("xx", [])).toBeUndefined();
  });
});

describe("gathered", () => {
  it("joins the groups of each folder with a meta.json, and names it", () => {
    const got = gathered(
      {
        "@locales/en/meta.json": { name: "English" },
        "@locales/pt-BR/meta.json": { name: "Português" },
        "@locales/nameless/meta.json": {},
      },
      {
        "@locales/en/app/a.json": { one: "1" },
        "@locales/en/app/b.json": { two: "2" },
        "@locales/pt-BR/app/a.json": { one: "um" },
        "@locales/orphan/app/a.json": { lost: "x" },
      },
    );
    expect(got).toEqual([
      { code: "en", name: "English", texts: { one: "1", two: "2" } },
      { code: "pt-BR", name: "Português", texts: { one: "um" } },
      { code: "nameless", name: "nameless", texts: {} },
    ]);
  });
});

describe("spokenTongues", () => {
  it("lists the tongues by their own name, English before Español", () => {
    const tongues = spokenTongues();
    expect(tongues).toEqual(
      expect.arrayContaining([
        { code: "en", name: "English" },
        { code: "es", name: "Español" },
      ]),
    );
    const names = tongues.map((one) => one.name);
    expect(names).toEqual([...names].sort((a, b) => a.localeCompare(b, "en")));
    expect(names.indexOf("English")).toBeLessThan(names.indexOf("Español"));
  });
});

describe("provider variants", () => {
  const es = folders.es.groups.app as Record<string, string>;

  it("prefers the OneDrive variant, and the plain key for Google", () => {
    adopt("es");
    speakOf("onedrive");
    expect(t("cloudWhere")).toBe(es.cloudWhere_OneDrive);
    speakOf("google");
    expect(t("cloudWhere")).toBe(es.cloudWhere.replace(/\{\{cloud\}\}/g, "Google Drive"));
    expect(t("cloudWhere")).not.toBe(es.cloudWhere_OneDrive);
  });

  it("fills the cloud name of the provider asked for", () => {
    adopt("en");
    expect(said("cloudChosen", "webdav")).toBe("WebDAV");
  });
});

describe("fill", () => {
  it("keeps $& and $1 literally in the name", () => {
    adopt("en");
    expect(fill("brainstyCounted", "a$&b", "c$1d")).toBe("a$&b nodes · c$1d connections");
  });
});

describe("falling back", () => {
  const english = folders.en.groups.app as Record<string, string>;
  const spanish = folders.es.groups.app as Record<string, string>;

  it("speaks English for a tag with no folder, and the language of a regional tag", () => {
    adopt("xx");
    expect(locale()).toBe("xx");
    expect(t("tongue")).toBe(english.tongue);
    adopt("es-CL");
    expect(locale()).toBe("es-CL");
    expect(t("tongue")).toBe(spanish.tongue);
    adopt("EN_us");
    expect(t("tongue")).toBe(english.tongue);
  });
});
