import { act, fireEvent, render, screen } from "@testing-library/react";
import { useRef } from "react";
import { describe, expect, it, vi } from "vitest";
import { dropLater, undo } from "../dropLater";
import { t } from "../locales";
import { lendFoot } from "../ui/noticeFoot";
import PastedNotice from "../ui/PastedNotice";
import { PASTED_SHAPED, type PastedShaped, tabledBy } from "../ui/pagePasting";

function Room({ footless }: { readonly footless?: boolean }) {
  const room = useRef<HTMLDivElement>(null);
  return (
    <div ref={room}>
      <article className="page" data-testid="page" />
      <PastedNotice room={room} footless={footless} />
    </div>
  );
}

const told = (offer: PastedShaped) =>
  act(() => {
    screen
      .getByTestId("page")
      .dispatchEvent(new CustomEvent(PASTED_SHAPED, { bubbles: true, detail: offer }));
  });

describe("the notice of a paste that became headings or lists", () => {
  it("pastes the letters as text when asked, and goes", () => {
    render(<Room />);
    const asText = vi.fn(() => true);
    told({ asText, gone: () => false });
    expect(screen.getByText(t("pastedShaped"))).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: t("pastedAsText") }));
    expect(asText).toHaveBeenCalledOnce();
    expect(screen.queryByText(t("pastedShaped"))).toBeNull();
  });

  it("stands above the undo of a delete still waiting, so neither hides the other", () => {
    render(<Room />);
    told({ asText: () => false, gone: () => false });
    const notice = () => screen.getByText(t("pastedShaped")).closest(".cheer") as HTMLElement;
    expect(notice().style.bottom).toBe("");
    let key = "";
    act(() => {
      key = dropLater({ hides: [], said: "gone", run: () => Promise.resolve() });
    });
    expect(notice().style.bottom).toBe("92px");
    act(() => undo(key));
    expect(notice().style.bottom).toBe("");
  });

  it("goes once anything else is written", () => {
    render(<Room />);
    let written = false;
    told({ asText: () => false, gone: () => written });
    written = true;
    act(() => {
      vi.advanceTimersByTime(500);
    });
    expect(screen.queryByText(t("pastedShaped"))).toBeNull();
  });

  it("goes by itself after a while", () => {
    render(<Room />);
    told({ asText: () => false, gone: () => false });
    act(() => {
      vi.advanceTimersByTime(10_500);
    });
    expect(screen.queryByText(t("pastedShaped"))).toBeNull();
  });

  it("stands as one more line at the page's foot when a page lends it, clear of the words", () => {
    const foot = document.createElement("div");
    document.body.append(foot);
    act(() => lendFoot(foot));
    render(<Room />);
    const asText = vi.fn(() => true);
    told({ asText, gone: () => false });
    const line = screen.getByText(t("pastedShaped")).closest("output") as HTMLElement;
    expect(foot.contains(line)).toBe(true);
    expect(line.closest(".cheer")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: t("pastedAsText") }));
    expect(asText).toHaveBeenCalledOnce();
    expect(foot.textContent).toBe("");
    act(() => lendFoot(null));
    foot.remove();
  });

  it("keeps a task's own sheet's offer beside it, though the open document lends its foot", () => {
    const foot = document.createElement("div");
    document.body.append(foot);
    act(() => lendFoot(foot));
    render(<Room footless />);
    told({ asText: () => true, gone: () => false });
    const line = screen.getByText(t("pastedShaped")).closest("output") as HTMLElement;
    expect(foot.contains(line)).toBe(false);
    expect(line.closest(".cheer")).not.toBeNull();
    act(() => lendFoot(null));
    foot.remove();
  });
});

describe("the notice of a paste that became a table", () => {
  it("names a table when the paste says it was one", () => {
    render(<Room />);
    told({ asText: () => false, gone: () => false, tabled: true });
    expect(screen.getByText(t("pastedTabled"))).toBeTruthy();
    expect(screen.queryByText(t("pastedShaped"))).toBeNull();
  });

  it("names headings or lists when it does not", () => {
    render(<Room />);
    told({ asText: () => false, gone: () => false, tabled: false });
    expect(screen.getByText(t("pastedShaped"))).toBeTruthy();
    expect(screen.queryByText(t("pastedTabled"))).toBeNull();
  });
});

describe("telling a table from other shaped letters", () => {
  it("is true when every line is a row", () => {
    expect(tabledBy("| a | b |\n|---|---|\n| 1 | 2 |")).toBe(true);
    expect(tabledBy("  | a | b |  \r\n| 1 | 2 |\r\n")).toBe(true);
  });

  it("skips blank lines", () => {
    expect(tabledBy("\n| a |\n   \n\t\n| b |\n\n")).toBe(true);
  });

  it("is false with a heading among the rows", () => {
    expect(tabledBy("# Title\n| a | b |\n| 1 | 2 |")).toBe(false);
  });

  it("is false for nothing, or only blanks", () => {
    expect(tabledBy("")).toBe(false);
    expect(tabledBy("  \n\n")).toBe(false);
  });

  it("is false for a line with only one bar", () => {
    expect(tabledBy("| a")).toBe(false);
  });
});
