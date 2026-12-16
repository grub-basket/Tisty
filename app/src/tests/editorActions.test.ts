import { renderHook } from "@testing-library/react";
import { FORMATS, PENS, pressed } from "tisty-editor/edit";
import { DESIGNS } from "tisty-editor/read";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { MEASURES } from "../breadth";
import { docActions, pageActions } from "../editorActions";
import { adopt, t } from "../locales";
import { sifted } from "../paletteSearch";
import { type DocReach, type PageReach, useDocReach } from "../ui/editorReach";
import { formatChoices } from "../ui/formatChoices";
import { insertChoices } from "../ui/InsertMenu";
import type { Choice } from "../ui/Menu";
import { shortcut } from "../ui/macKeys";

const ALL = [
  "newPage",
  "page",
  "newDoc",
  "doc",
  "newTask",
  "task",
  "icon",
  "file",
  "diagram",
  "diagramFrom",
] as const;

const leavesOf = (all: Choice[]): Choice[] =>
  all.flatMap((one) => (one.into ? leavesOf(one.into.choices) : one.onPick ? [one] : []));

const pageOf = (more: Partial<PageReach> = {}) => {
  const format = vi.fn();
  const pick = vi.fn();
  const reach: PageReach = {
    formattable: true,
    limited: false,
    format,
    undo: vi.fn(),
    redo: vi.fn(),
    formats: () => formatChoices(format),
    inserts: () =>
      insertChoices({ kinds: [...ALL], steps: ["Pan"], sections: false, pick }).choices,
    ...more,
  };
  return { reach, format, pick };
};

const keysOf = (rows: { key: string }[]) => rows.map((one) => one.key);

beforeEach(() => adopt("en"));
afterEach(() => adopt("en"));

describe("the page's actions in the palette", () => {
  it("have a Format row for each format and each pen, and one to take the highlight off", () => {
    const rows = pageActions(pageOf().reach).filter((one) => one.group === t("paletteFormat"));

    expect(keysOf(rows)).toEqual([
      ...FORMATS.map(([word]) => `format-${word}`),
      ...PENS.map(([hue]) => `pen-${hue}`),
      "pen-off",
    ]);
  });

  it("say the shortcut of each format", () => {
    const rows = pageActions(pageOf().reach);

    for (const [word, keys] of FORMATS)
      expect(rows.find((one) => one.key === `format-${word}`)?.keys, word).toBe(pressed(keys));
  });

  it("wrap the chosen words with the marks of the format picked", () => {
    const { reach, format } = pageOf();
    const rows = pageActions(reach);

    for (const [word, , open, close] of FORMATS) {
      rows.find((one) => one.key === `format-${word}`)?.onPick();
      expect(format).toHaveBeenLastCalledWith(open, close);
    }
    for (const [hue, , close] of PENS) {
      rows.find((one) => one.key === `pen-${hue}`)?.onPick();
      expect(format).toHaveBeenLastCalledWith("==", close);
    }
    rows.find((one) => one.key === "pen-off")?.onPick();
    expect(format).toHaveBeenLastCalledWith("==", "");
  });

  it("run on the page, after the palette closes", () => {
    const rows = pageActions(pageOf().reach);

    expect(rows.every((one) => one.onPage)).toBe(true);
  });

  it("have no Format rows where the page cannot be formatted", () => {
    const rows = pageActions(pageOf({ formattable: false }).reach);

    expect(rows.some((one) => one.group === t("paletteFormat"))).toBe(false);
    expect(rows.length).toBeGreaterThan(0);
  });

  it("have no Insert rows on a page that is limited", () => {
    const rows = pageActions(pageOf({ limited: true, formattable: false }).reach);

    expect(rows).toEqual([]);
  });

  it("have none without a page", () => {
    expect(pageActions(null)).toEqual([]);
  });

  it("have an Insert row for every block the / menu allows, and run its pick", () => {
    const { reach, pick } = pageOf();
    const rows = pageActions(reach).filter((one) => one.group === t("insertOf"));
    const leaves = leavesOf(reach.inserts());

    expect(rows).toHaveLength(leaves.length);
    expect(new Set(keysOf(rows)).size).toBe(rows.length);
    for (const row of rows) row.onPick();
    expect(pick).toHaveBeenCalledTimes(leaves.length);
  });

  it("name what is inside a list as the list, a colon and the block", () => {
    const rows = pageActions(pageOf().reach);

    expect(rows.some((one) => one.label.startsWith("Callout: "))).toBe(true);
  });
});

const docOf = (more: Partial<DocReach> = {}): DocReach => ({
  id: "abcd-0001",
  history: vi.fn(),
  widens: true,
  design: { now: "tisty", set: vi.fn() },
  sheets: { on: false, set: vi.fn() },
  landscape: { on: true, set: vi.fn() },
  ...more,
});

describe("the document's actions in the palette", () => {
  it("offer the find, the history, the widths, the designs, the sheets and the landscape", () => {
    const rows = docActions(docOf(), vi.fn());

    expect(keysOf(rows)).toEqual([
      "find-page",
      "history",
      ...MEASURES.map((one) => `measure-${one}`),
      ...DESIGNS.map((one) => `design-${one}`),
      "sheets",
      "landscape",
    ]);
  });

  it("show the history's own keys, which are not the last pen's", () => {
    const row = docActions(docOf(), null).find((one) => one.key === "history");

    expect(row?.keys).toMatch(/^(Ctrl\+Alt\+Shift\+H|⌥⇧⌘H)$/);
  });

  it("offer only what the document reaches", () => {
    const rows = docActions({ id: "abcd-0001" }, null);

    expect(rows).toEqual([]);
  });

  it("have no width rows where the document does not widen", () => {
    const rows = docActions(docOf({ widens: false }), null);

    expect(keysOf(rows).some((one) => one.startsWith("measure-"))).toBe(false);
  });

  it("have no landscape or sheets rows where the document does not offer them", () => {
    const rows = docActions(docOf({ sheets: undefined, landscape: undefined }), null);

    expect(keysOf(rows)).not.toContain("sheets");
    expect(keysOf(rows)).not.toContain("landscape");
  });

  it("have no design rows without a design to set", () => {
    const rows = docActions(docOf({ design: undefined }), null);

    expect(keysOf(rows).some((one) => one.startsWith("design-"))).toBe(false);
  });

  it("mark the design in use and no other", () => {
    const rows = docActions(docOf({ design: { now: "coral", set: vi.fn() } }), null);

    expect(
      rows.filter((one) => one.on && one.key.startsWith("design-")).map((one) => one.key),
    ).toEqual(["design-coral"]);
  });

  it("mark exactly one width", () => {
    const rows = docActions(docOf(), null);

    expect(rows.filter((one) => one.key.startsWith("measure-") && one.on)).toHaveLength(1);
  });

  it("set the design, flip the sheets and the landscape, and open the history", () => {
    const opened = docOf();
    const doc = docOf();
    const find = vi.fn();
    const rows = docActions(opened, find);
    const pick = (key: string) => rows.find((one) => one.key === key)?.onPick();
    renderHook(() => useDocReach({ current: () => doc }));

    pick("design-violeta");
    pick("sheets");
    pick("landscape");
    pick("history");
    pick("find-page");

    expect(doc.design?.set).toHaveBeenCalledWith("violeta");
    expect(doc.sheets?.set).toHaveBeenCalledWith(true);
    expect(doc.landscape?.set).toHaveBeenCalledWith(false);
    expect(doc.history).toHaveBeenCalled();
    expect(find).toHaveBeenCalled();
    expect(opened.design?.set).not.toHaveBeenCalled();
  });

  it("say Ctrl F for the find", () => {
    const rows = docActions(null, vi.fn());

    expect(rows[0].keys).toBe(shortcut("F"));
  });

  it("are found by the Spanish and English words whatever the language of the window", () => {
    adopt("es");
    const rows = docActions(docOf(), vi.fn());

    expect(sifted(rows, "history").map((one) => one.key)).toContain("history");
    expect(sifted(rows, "historial").map((one) => one.key)).toContain("history");
  });
});
