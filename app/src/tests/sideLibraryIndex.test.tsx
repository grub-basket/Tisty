import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Filed, Papers } from "../core";
import { showAll } from "../hiding";
import { t } from "../locales";
import SideLibrary from "../ui/SideLibrary";
import { treeIndex } from "../ui/treeIndex";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => Promise.resolve(cmd === "icons" ? [] : null),
}));

vi.mock("../ui/treeIndex", async (real) => {
  const actual = await real<typeof import("../ui/treeIndex")>();
  return { ...actual, treeIndex: vi.fn(actual.treeIndex) };
});

const paper = (id: string, title: string): Filed => ({
  id,
  file: `f-${id}`,
  title,
  folder: null,
  archived: false,
  away: false,
});

const papers: Papers = { folders: [], docs: [paper("d1", "Uno"), paper("d2", "Dos")] };

const hands = () => ({
  onLean: vi.fn(),
  onChoose: vi.fn(),
  onHere: vi.fn(),
  onMove: vi.fn(),
  onFile: vi.fn(),
  onFolderMenu: vi.fn(),
  onDocMenu: vi.fn(),
  onDocsMenu: vi.fn(),
  onHereMenu: vi.fn(),
});

const side = (shown: Papers) => (
  <SideLibrary papers={shown} chosen={{ named: "docs" }} leaning="docs" {...hands()} />
);

beforeEach(() => {
  showAll();
  vi.mocked(treeIndex).mockClear();
});

describe("the library's tree index", () => {
  it("is not built again when the sidebar draws again with the same documents", () => {
    const { rerender } = render(side(papers));
    const built = vi.mocked(treeIndex).mock.calls.length;
    expect(built).toBeGreaterThan(0);

    rerender(side(papers));
    rerender(side(papers));

    expect(vi.mocked(treeIndex).mock.calls.length).toBe(built);
  });

  it("is not built again when only the sidebar's own state changes", () => {
    render(side(papers));
    const built = vi.mocked(treeIndex).mock.calls.length;

    fireEvent.click(screen.getAllByRole("button", { name: t("siftDocs") })[0]);

    expect(vi.mocked(treeIndex).mock.calls.length).toBe(built);
  });

  it("is built again once the documents change", () => {
    const { rerender } = render(side(papers));
    const built = vi.mocked(treeIndex).mock.calls.length;

    rerender(side({ folders: [], docs: [...papers.docs, paper("d3", "Tres")] }));

    expect(vi.mocked(treeIndex).mock.calls.length).toBeGreaterThan(built);
  });
});
