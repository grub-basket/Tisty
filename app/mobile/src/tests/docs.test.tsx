import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "../App";
import { type Paper, use } from "../bridge";
import { chosen, editedSaid } from "../screens/Docs";
import { simulate } from "../simulated";
import { t } from "../words";

const open = async () => {
  use(simulate({ pace: 0 }).bridge);
  const user = userEvent.setup();
  render(<App />);
  await user.click(await screen.findByRole("button", { name: t("docs") }));
  await screen.findByText("Reforma del baño");
  return user;
};

describe("Docs", () => {
  it("lists the folders and the recent documents", async () => {
    await open();

    expect(screen.getByRole("heading", { name: t("paletteFolders") })).toBeTruthy();
    expect(screen.getByRole("heading", { name: t("mobileRecent") })).toBeTruthy();
    expect(screen.getByRole("button", { name: /^Trámites/ })).toBeTruthy();
    expect(screen.getByText("Recetas de la abuela")).toBeTruthy();
  });

  it("filters by folder and releases the filter on a second tap", async () => {
    const user = await open();
    const folder = screen.getByRole("button", { name: /^Casa/ });

    await user.click(folder);
    expect(folder.getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByText("Reforma del baño")).toBeTruthy();
    expect(screen.queryByText("Recetas de la abuela")).toBeNull();

    await user.click(folder);
    expect(screen.getByText("Recetas de la abuela")).toBeTruthy();
  });

  it("searches without accents", async () => {
    const user = await open();

    await user.type(screen.getByRole("searchbox"), "bano");

    expect(screen.getByText("Reforma del baño")).toBeTruthy();
    expect(screen.queryByText("Recetas de la abuela")).toBeNull();
    expect(screen.getByRole("heading", { name: t("mobileResults") })).toBeTruthy();
  });

  it("says when nothing matches", async () => {
    const user = await open();

    await user.type(screen.getByRole("searchbox"), "zzz");

    expect(screen.getByText(t("mobileNoMatch", "zzz"))).toBeTruthy();
  });
});

const paper = (
  id: string,
  title: string,
  edited: string | null,
  folder: string | null = null,
): Paper => ({
  id,
  title,
  edited,
  folder,
  attachments: 0,
});

describe("chosen", () => {
  const docs = [
    paper("a", "Reforma del baño", "2026-06-10T10:00:00Z", "f1"),
    paper("b", "Recetas", "2026-06-12T10:00:00Z", "f2"),
    paper("c", "Sin fecha", null, "f1"),
  ];

  it("lists the newest first, those without a date last", () => {
    expect(chosen(docs, "", null).map((one) => one.id)).toEqual(["b", "a", "c"]);
  });

  it("orders by the real instant when the offsets differ", () => {
    // 12:00 at -03:00 is 15:00Z, later than 14:00Z although it sorts first as text.
    const mixed = [
      paper("z", "En Z", "2026-06-10T14:00:00Z"),
      paper("l", "Con offset", "2026-06-10T12:00:00-03:00"),
    ];
    expect(chosen(mixed, "", null).map((one) => one.id)).toEqual(["l", "z"]);
  });

  it("filters by folder", () => {
    expect(chosen(docs, "", "f1").map((one) => one.id)).toEqual(["a", "c"]);
  });

  it("searches without accents or case and ignores the folder", () => {
    expect(chosen(docs, " BANO ", "f2").map((one) => one.id)).toEqual(["a"]);
  });

  it("shows only twenty recent", () => {
    const many = Array.from({ length: 30 }, (_, at) => paper(`p${at}`, `Doc ${at}`, null));
    expect(chosen(many, "", null)).toHaveLength(20);
  });
});

describe("editedSaid", () => {
  const now = new Date(2026, 5, 15, 12, 0);
  const ago = (days: number) => new Date(2026, 5, 15 - days, 11, 20).toISOString();

  it("says the hour today and nothing without a date", () => {
    expect(editedSaid(ago(0), now)).toBe("11:20");
    expect(editedSaid(null, now)).toBe("");
    expect(editedSaid(undefined, now)).toBe("");
  });

  it("says days, weeks, months and years back", () => {
    expect(editedSaid(ago(1), now)).toBe("ayer");
    expect(editedSaid(ago(3), now)).toBe("hace 3 días");
    expect(editedSaid(ago(14), now)).toBe("hace 2 semanas");
    expect(editedSaid(ago(60), now)).toBe("hace 2 meses");
    expect(editedSaid(ago(800), now)).toBe("hace 2 años");
  });
});
