import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { t } from "../locales";
import { Alarm, Loss } from "../ui/Banners";

vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({}) }));

const alarm = (more: Partial<Parameters<typeof Alarm>[0]> = {}) => (
  <Alarm
    error="Something quiet"
    stuck={false}
    offer={null}
    underway={null}
    onTakeMe={() => {}}
    onInstall={() => {}}
    onClose={() => {}}
    {...more}
  />
);

describe("a quiet notice", () => {
  it("stands inside the foot lent by the open page", () => {
    const foot = document.createElement("div");
    document.body.append(foot);
    render(alarm({ foot }));
    const line = foot.querySelector("[data-notice]");
    expect(line?.textContent).toContain("Something quiet");
    expect(line?.className).not.toContain("fixed");
  });

  it("stands fixed at the window's foot with no page to lend one", () => {
    const { container } = render(alarm());
    const line = container.querySelector("[data-notice]");
    expect(line?.textContent).toContain("Something quiet");
    expect(line?.className).toContain("fixed");
  });

  it("is no alert, which the window says once in its own voice", () => {
    render(alarm());
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("offers to take the person to the stuck place only when it is stuck", () => {
    const onTakeMe = vi.fn();
    const { rerender } = render(alarm({ onTakeMe }));
    expect(screen.queryByRole("button", { name: t("stuckTakeMe") })).toBeNull();
    rerender(alarm({ onTakeMe, stuck: true }));
    fireEvent.click(screen.getByRole("button", { name: t("stuckTakeMe") }));
    expect(onTakeMe).toHaveBeenCalledTimes(1);
  });

  it("closes", () => {
    const onClose = vi.fn();
    render(alarm({ onClose }));
    fireEvent.click(screen.getByRole("button", { name: t("close") }));
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("keeps the caret in the page when a button on it is pressed", () => {
    render(alarm());
    const notPrevented = fireEvent.mouseDown(screen.getByRole("button", { name: t("close") }));
    expect(notPrevented).toBe(false);
  });
});

describe("a notice of lost work", () => {
  it("is an alert and closes", () => {
    const onClose = vi.fn();
    render(<Loss said="Not saved" onClose={onClose} />);
    expect(screen.getByRole("alert").textContent).toContain("Not saved");
    fireEvent.click(screen.getByRole("button", { name: t("close") }));
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("keeps clear of the sidebar and the window's buttons", () => {
    render(<Loss said="Not saved" onClose={() => {}} />);
    const band = screen.getByRole("alert").parentElement as HTMLElement;
    expect(band.style.left).toContain("--tisty-side");
    expect(band.style.right).toBe("132px");
  });
});
