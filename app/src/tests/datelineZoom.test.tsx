import { act, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import Dateline from "../ui/Dateline";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

const frames: HTMLIFrameElement[] = [];

const framed = () => {
  const frame = document.createElement("iframe");
  document.body.append(frame);
  frames.push(frame);
  const page = frame.contentDocument as Document;
  page.body.innerHTML = `<article class="page"><h1>Title</h1></article>`;
  return { frame, page };
};

afterEach(() => {
  for (const one of frames.splice(0)) one.remove();
  vi.restoreAllMocks();
});

const dated = { day: "2026-05-17", made: 1_700_000_000, wrote: null };

describe("the date line under a title on a page with a larger text size", () => {
  it("is placed in the page's own lengths: what is measured is divided by the zoom", () => {
    const { frame, page } = framed();
    page.documentElement.style.zoom = "1.25";
    const title = page.querySelector("h1") as HTMLElement;
    vi.spyOn(title, "getBoundingClientRect").mockReturnValue({
      top: 0,
      left: 125,
      right: 625,
      bottom: 250,
      width: 500,
      height: 250,
      x: 125,
      y: 0,
      toJSON: () => ({}),
    });
    render(<Dateline frame={() => frame.contentWindow} turned={0} dated={dated} />);

    const row = page.querySelector<HTMLElement>(".page-dateline") as HTMLElement;
    expect(row.hidden).toBe(false);
    // The title has no padding here: 250 / 1.25 + 4, 125 / 1.25 and 500 / 1.25.
    expect(row.style.top).toBe("204px");
    expect(row.style.left).toBe("100px");
    expect(row.style.width).toBe("400px");
    expect(page.documentElement.style.getPropertyValue("--dateline-tall")).toMatch(/^\d+px$/);
  });

  it("keeps the measures as they come at no zoom, and gives the room back when it goes", () => {
    const { frame, page } = framed();
    const title = page.querySelector("h1") as HTMLElement;
    vi.spyOn(title, "getBoundingClientRect").mockReturnValue({
      top: 0,
      left: 100,
      right: 500,
      bottom: 200,
      width: 400,
      height: 200,
      x: 100,
      y: 0,
      toJSON: () => ({}),
    });
    const view = render(<Dateline frame={() => frame.contentWindow} turned={0} dated={dated} />);
    const row = page.querySelector<HTMLElement>(".page-dateline") as HTMLElement;
    expect([row.style.top, row.style.left, row.style.width]).toEqual(["204px", "100px", "400px"]);
    expect(page.documentElement.style.getPropertyValue("--dateline-tall")).not.toBe("");

    act(() => view.unmount());
    expect(page.documentElement.style.getPropertyValue("--dateline-tall")).toBe("");
  });
});
