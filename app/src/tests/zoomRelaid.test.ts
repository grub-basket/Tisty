import { EditorState } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { docked } from "tisty-editor/edit";
import { afterEach, describe, expect, it, vi } from "vitest";
import { movable } from "../../../packages/tisty-editor/src/edit/barMoving";
import { gripping } from "../../../packages/tisty-editor/src/edit/handle";
import { besideOn } from "../ui/pageBeside";
import { calloutChipped } from "../ui/pageCallouts";

const rect = (left: number, top: number, right: number, bottom: number): DOMRect => ({
  left,
  top,
  right,
  bottom,
  width: right - left,
  height: bottom - top,
  x: left,
  y: top,
  toJSON: () => ({}),
});

const resized = () => window.dispatchEvent(new Event("resize"));
const zoomTo = (to: string) => {
  document.documentElement.style.zoom = to;
  resized();
};

const stops: (() => void)[] = [];
afterEach(() => {
  for (const stop of stops.splice(0)) stop();
  document.documentElement.style.zoom = "";
  document.body.innerHTML = "";
  vi.restoreAllMocks();
});

describe("what floats over the page when its text size changes", () => {
  it("lays the callout chip again, keeping its own width out of the zoomed window", () => {
    document.body.innerHTML =
      '<article class="page"><blockquote id="note" data-callout="note"><p>Hola</p></blockquote></article>';
    const made = calloutChipped(document, vi.fn());
    stops.push(made.stop);
    const chip = document.querySelector<HTMLButtonElement>(".page-callout") as HTMLButtonElement;
    const note = document.getElementById("note") as Element;
    Object.defineProperty(chip, "offsetWidth", { value: 20 });
    Object.defineProperty(window, "innerWidth", { value: 400, configurable: true });
    vi.spyOn(note, "getBoundingClientRect").mockReturnValue(rect(10, 40, 395, 90));
    note.dispatchEvent(new MouseEvent("mousemove", { bubbles: true }));
    expect(chip.style.left).toBe("376px");
    document.documentElement.style.zoom = "1.5";
    vi.spyOn(note, "getBoundingClientRect").mockReturnValue(rect(15, 60, 590, 135));
    resized();
    // widest = 400 - 20 * 1.5 - 4 = 366, then unzoomed: 244
    expect(chip.style.left).toBe("244px");
    expect(chip.style.top).toBe("46px");
  });

  it("lays the + again on the page's resize, beside the block it already stood by", async () => {
    document.body.innerHTML =
      '<article class="page" style="padding-left:60px"><p id="one" data-at="0">Hola</p></article>';
    const sheet = document.querySelector(".page") as HTMLElement;
    const one = document.getElementById("one") as Element;
    vi.spyOn(sheet, "getBoundingClientRect").mockReturnValue(rect(100, 0, 500, 300));
    vi.spyOn(one, "getBoundingClientRect").mockReturnValue(rect(160, 40, 500, 60));
    const writer = { page: document, hands: {} } as unknown as Parameters<typeof besideOn>[0];
    const stub = {} as never;
    const made = besideOn(writer, stub, { put: vi.fn(), late: vi.fn() } as never, stub, stub);
    stops.push(() => made.stop());
    const plus = document.querySelector<HTMLElement>(".page-plus") as HTMLElement;
    Object.defineProperty(plus, "offsetHeight", { value: 20 });
    document.dispatchEvent(
      new MouseEvent("mousemove", { clientX: 200, clientY: 50, bubbles: true }),
    );
    await new Promise((done) => requestAnimationFrame(() => done(null)));
    expect(plus.hidden).toBe(false);
    expect(plus.style.left).toBe("118px");
    document.documentElement.style.zoom = "2";
    vi.spyOn(sheet, "getBoundingClientRect").mockReturnValue(rect(200, 0, 1000, 600));
    vi.spyOn(one, "getBoundingClientRect").mockReturnValue(rect(320, 80, 1000, 120));
    resized();
    expect(plus.style.left).toBe("118px");
    expect(plus.style.top).toBe("45px");
  });

  it("hides the grip when the page resizes, until the pointer asks for it again", () => {
    const view = new EditorView({
      parent: document.body,
      state: EditorState.create({ doc: "uno", extensions: [gripping] }),
    });
    const grip = view.dom.querySelector<HTMLElement>(".cm-grip") as HTMLElement;
    grip.hidden = false;
    zoomTo("1.5");
    expect(grip.hidden).toBe(true);
    view.destroy();
    // A destroyed editor leaves no listener behind.
    const again = new EditorView({
      parent: document.body,
      state: EditorState.create({ doc: "dos", extensions: [gripping] }),
    });
    again.destroy();
    expect(() => resized()).not.toThrow();
  });

  it("sends a bar moved by hand back to its dock, and stops listening once released", () => {
    const bar = document.createElement("div");
    document.body.append(bar);
    const release = movable(bar);
    const moved = () => {
      bar.dataset.moved = "";
      bar.style.position = "fixed";
      bar.style.left = "100px";
      bar.style.top = "50px";
    };
    moved();
    zoomTo("1.5");
    expect(bar.dataset.moved).toBeUndefined();
    expect(bar.style.position).toBe("");
    expect(bar.style.left).toBe("");
    expect(bar.style.top).toBe("");
    release();
    moved();
    resized();
    expect(bar.dataset.moved).toBe("");
    expect(bar.style.left).toBe("100px");
  });

  it("lays the dock again on the page's own resize, and a moved bar returns to it", () => {
    document.body.innerHTML = '<article class="page" style="padding-left:0"></article>';
    const sheet = document.querySelector(".page") as HTMLElement;
    vi.spyOn(sheet, "getBoundingClientRect").mockReturnValue(rect(100, 20, 500, 600));
    const bar = document.createElement("div");
    const hint = document.createElement("div");
    const release = movable(bar);
    const dock = docked(bar, hint);
    stops.push(release, dock.stop);
    const first = bar.style.left;
    expect(first).toBe("94px");
    document.documentElement.style.zoom = "1.5";
    vi.spyOn(sheet, "getBoundingClientRect").mockReturnValue(rect(150, 30, 750, 900));
    resized();
    // 150 / 1.5 - 6
    expect(bar.style.left).toBe("94px");
    expect(bar.style.top).not.toBe("");
    // Moved by hand, the bar leaves the dock; the resize gives it back before the dock lays it.
    bar.dataset.moved = "";
    bar.style.left = "7px";
    document.documentElement.style.zoom = "2";
    vi.spyOn(sheet, "getBoundingClientRect").mockReturnValue(rect(400, 30, 900, 900));
    resized();
    expect(bar.dataset.moved).toBeUndefined();
    expect(bar.style.left).toBe("194px");
  });
});
