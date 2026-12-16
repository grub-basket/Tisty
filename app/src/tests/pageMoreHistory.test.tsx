import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { t } from "../locales";
import { PageMore } from "../ui/liveSheet";

const reached = vi.hoisted(() => ({ doc: null as null | { history?: () => void } }));

vi.mock("../ui/editorReach", async (original) => ({
  ...(await original<typeof import("../ui/editorReach")>()),
  docReach: () => reached.doc,
}));

const opened = async () => {
  render(<PageMore markdown={false} onTurn={vi.fn()} />);
  await userEvent.click(screen.getByRole("button", { name: t("pageMore") }));
};

describe("the history in the page's own choices", () => {
  it("is offered with its keys when the document keeps one, and opens it", async () => {
    const history = vi.fn();
    reached.doc = { history };
    await opened();
    const row = screen.getByRole("menuitem", { name: new RegExp(t("paletteHistory")) });
    expect(row.textContent).toMatch(/(Alt|⌥) Shift H/);
    await userEvent.click(row);
    expect(history).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("menu")).toBeNull();
  });

  it("is left out when the document keeps none", async () => {
    reached.doc = {};
    await opened();
    expect(screen.queryByRole("menuitem", { name: new RegExp(t("paletteHistory")) })).toBeNull();
  });

  it("is left out when no document is open", async () => {
    reached.doc = null;
    await opened();
    expect(screen.queryByRole("menuitem", { name: new RegExp(t("paletteHistory")) })).toBeNull();
  });
});
