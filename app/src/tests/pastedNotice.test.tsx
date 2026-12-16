import { act, fireEvent, render, screen } from "@testing-library/react";
import { useRef } from "react";
import { describe, expect, it, vi } from "vitest";
import { dropLater, undo } from "../dropLater";
import { t } from "../locales";
import { lendFoot } from "../ui/noticeFoot";
import PastedNotice from "../ui/PastedNotice";
import { PASTED_SHAPED, type PastedShaped } from "../ui/pagePasting";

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
