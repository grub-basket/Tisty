import { DESIGNS, isOwn } from "tisty-editor/read";
import { MEASURES, measureFor, measureNow } from "./breadth";
import { fill, soughtBy, t, type Word } from "./locales";
import { MEASURE_WORDS } from "./measureMenu";
import { type DocReach, docReach, type PageReach } from "./ui/editorReach";
import type { Choice } from "./ui/Menu";
import { HISTORY_KEYS, shortcut } from "./ui/macKeys";
import type { Pickable } from "./ui/Picker";

const DESIGN_WORDS: Record<(typeof DESIGNS)[number], Word> = {
  tisty: "designTisty",
  bosque: "designBosque",
  coral: "designCoral",
  fiordo: "designFiordo",
  violeta: "designVioleta",
};

type Row = Omit<Pickable, "group">;

const grouped = (group: string, rows: Row[]): Pickable[] =>
  rows.map((one) => ({ ...one, group, onPage: true }));

const formatRows = (page: PageReach): Row[] =>
  page.formattable
    ? page.formats().map((one) => ({
        key: one.key,
        glyph: one.icon,
        label: one.label,
        words: one.words,
        keys: one.keys,
        onPick: one.onPick ?? (() => {}),
      }))
    : [];

const leaves = (all: Choice[], under?: Choice): Row[] =>
  all.flatMap((one): Row[] => {
    if (one.off) return [];
    if (one.into) return leaves(one.into.choices, one);
    if (!one.onPick) return [];
    const label = under?.label ? `${under.label}: ${one.label}` : one.label;
    return [
      {
        key: `insert-${one.key}`,
        figure: one.glyph ?? under?.glyph,
        label,
        words: [under?.words, one.words].filter(Boolean).join(" ") || undefined,
        mark: one.mark,
        keys: one.keys,
        onPick: one.onPick,
      },
    ];
  });

const switched = (
  key: string,
  label: Word,
  glyph: string,
  on: boolean,
  set: (on: boolean) => void,
): Row => ({
  key,
  glyph,
  label: t(label),
  words: soughtBy(label),
  on,
  onPick: () => set(!on),
});

const docRows = (doc: DocReach): Row[] => {
  const rows: Row[] = [];
  if (doc.history)
    rows.push({
      key: "history",
      glyph: "↺",
      label: t("paletteHistory"),
      words: soughtBy("paletteHistory"),
      keys: HISTORY_KEYS,
      onPick: () => docReach()?.history?.(),
    });
  const id = doc.id;
  if (doc.widens && id && !doc.sheets?.on) {
    const now = measureNow(id);
    for (const one of MEASURES)
      rows.push({
        key: `measure-${one}`,
        glyph: "↔",
        label: fill("paletteMeasure", t(MEASURE_WORDS[one])),
        words: `${soughtBy("measure")} ${soughtBy(MEASURE_WORDS[one])}`,
        on: one === now,
        onPick: () => measureFor(id, one),
      });
  }
  const design = doc.design;
  if (design) {
    for (const one of DESIGNS)
      rows.push({
        key: `design-${one}`,
        glyph: "◑",
        label: fill("paletteDesign", t(DESIGN_WORDS[one])),
        words: `${soughtBy("designIs")} ${soughtBy(DESIGN_WORDS[one])}`,
        on: one === design.now,
        onPick: () => docReach()?.design?.set(one),
      });
    if (isOwn(design.now))
      rows.push({
        key: "design-own",
        glyph: "◑",
        label: fill("paletteDesign", t("designOwn")),
        words: `${soughtBy("designIs")} ${soughtBy("designOwn")}`,
        on: true,
        onPick: () => docReach()?.design?.set(design.now),
      });
  }
  if (doc.sheets)
    rows.push(
      switched("sheets", "paletteSheets", "▤", doc.sheets.on, (on) => docReach()?.sheets?.set(on)),
    );
  // A row is drawn from the document as the palette opened, but acts on the one shown now, its words saved since.
  if (doc.landscape)
    rows.push(
      switched("landscape", "paletteLandscape", "⇔", doc.landscape.on, (on) =>
        docReach()?.landscape?.set(on),
      ),
    );
  return rows;
};

export const pageActions = (page: PageReach | null): Pickable[] =>
  page
    ? [
        ...grouped(t("paletteFormat"), formatRows(page)),
        ...(page.limited ? [] : grouped(t("insertOf"), leaves(page.inserts()))),
      ]
    : [];

export const docActions = (doc: DocReach | null, find: (() => void) | null): Pickable[] =>
  grouped(t("paletteDoc"), [
    ...(find
      ? [
          {
            key: "find-page",
            glyph: "⌕",
            label: t("paletteFindPage"),
            words: soughtBy("paletteFindPage"),
            keys: shortcut("F"),
            onPick: find,
          },
        ]
      : []),
    ...(doc ? docRows(doc) : []),
  ]);
