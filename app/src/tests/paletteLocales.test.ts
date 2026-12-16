import { describe, expect, it } from "vitest";

const KEYS = [
  "paletteActions",
  "paletteFormat",
  "paletteFindPage",
  "paletteHistory",
  "paletteMeasure",
  "paletteDesign",
  "paletteSheets",
  "paletteLandscape",
  "palettePenWords",
  "paletteExportWords",
];

const files = import.meta.glob<Record<string, unknown>>("@locales/*/app/app.json", {
  eager: true,
  import: "default",
});

const tongue = (code: string) => {
  const found = Object.entries(files).find(([path]) => path.includes(`/locales/${code}/`));
  if (!found) throw new Error(`no app.json for ${code}`);
  return found[1];
};

describe("the palette's words", () => {
  for (const code of ["en", "es", "fr"])
    it(`are all written in ${code}, not left to the English fallback`, () => {
      const written = tongue(code);

      for (const key of KEYS) expect(String(written[key] ?? "").trim(), key).not.toBe("");
    });

  it("keep the same holes in every language", () => {
    const holes = (text: unknown) => (String(text).match(/\{\{\w+\}\}/g) ?? []).sort().join();

    for (const key of ["paletteMeasure", "paletteDesign"])
      for (const code of ["es", "fr"])
        expect(holes(tongue(code)[key]), `${key} in ${code}`).toBe(holes(tongue("en")[key]));
  });
});
