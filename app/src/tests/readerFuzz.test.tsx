import { render, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import Sheet from "../ui/Sheet";
import { findAsked } from "../ui/wholeKeys";

const ipc = vi.hoisted(() => ({ cmds: [] as string[], drawn: "" }));
const core = vi.hoisted(() => ({ edits: 0 }));

vi.mock("../tables", () => ({
  tableEdit: () => {
    core.edits += 1;
    return Promise.resolve("changed");
  },
  tableOrder: () => Promise.resolve([0, 1]),
  tableWritten: () => Promise.resolve({ heads: [], rows: [] }),
  tableCanon: (_: string, typed: string) => Promise.resolve(typed),
  refused: (why: unknown) => new Error(String(why)),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.cmds.push(cmd);
    if (cmd === "doc_drawn" || cmd === "doc_placed")
      return Promise.resolve(new TextEncoder().encode(ipc.drawn).buffer);
    if (cmd === "mends_in") return Promise.resolve([]);
    return Promise.resolve(null);
  },
  convertFileSrc: (path: string) => path,
}));

const BODY =
  "# Plan\n\nUno dos tres\n\n- [ ] primero\n- [x] segundo\n\n| Servicio | Precio |\n| --- | --- |\n| Spotify | 6490 |\n| Netflix | 9990 |\n";

const DRAWN =
  '<h1 data-at="0-7"><span data-src="2-6">Plan</span></h1>' +
  '<p data-at="8-21"><span data-src="8-21">Uno dos tres</span></p>' +
  '<ul data-at="22-52"><li class="task" data-at="22-36"><span class="check" data-done="false"></span><span data-src="28-36">primero</span></li>' +
  '<li class="task" data-at="37-52"><span class="check" data-done="true"></span><span data-src="43-50">segundo</span></li></ul>' +
  '<div class="table" data-at="54-130"><table><thead><tr><th scope="col">Servicio</th><th scope="col">Precio</th></tr></thead><tbody>' +
  '<tr><td>Spotify</td><td data-key="6490">6490</td></tr><tr><td>Netflix</td><td data-key="9990">9990</td></tr></tbody></table></div>';

const loaded = async (frame: HTMLIFrameElement) => {
  await waitFor(() => expect(frame.srcdoc).toContain("<article"));
  const page = frame.contentDocument as Document;
  page.open();
  page.write(frame.srcdoc);
  page.close();
  frame.dispatchEvent(new Event("load"));
  return page;
};

const mulberry32 = (seed: number) => {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let mixed = Math.imul(state ^ (state >>> 15), state | 1);
    mixed ^= mixed + Math.imul(mixed ^ (mixed >>> 7), mixed | 61);
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 4294967296;
  };
};

const pick = <T,>(random: () => number, from: readonly T[]): T =>
  from[Math.floor(random() * from.length)] as T;

const LETTERS = [..."abcdefgh xyz0129é"];
const KEYS = ["Enter", "Backspace", "Delete", "Tab", "ArrowLeft", "ArrowDown", "Escape", "a", " "];
const CTRL = ["z", "y", "b", "i", "u", "x", "c", "v", "a", "Z", "e", "s", "Enter"];
const INPUTS = [
  "insertText",
  "insertParagraph",
  "insertLineBreak",
  "deleteContentBackward",
  "deleteContentForward",
  "historyUndo",
  "historyRedo",
  "insertFromPaste",
  "deleteByCut",
  "insertFromDrop",
];
const ACTS = ["key", "ctrl", "input", "paste", "cut", "drop", "check", "cell", "head", "text"];

const act = (page: Document, random: () => number, kind: string) => {
  const targets = Array.from(page.querySelectorAll("p, h1, li, td, .page, span[data-src]"));
  const on = pick(random, targets) as Element;
  const fire = (event: Event) => on.dispatchEvent(event);
  const board = { getData: () => "pegado **x**", files: [], items: [], types: ["text/plain"] };
  switch (kind) {
    case "key":
      return fire(
        new KeyboardEvent("keydown", {
          key: pick(random, KEYS),
          shiftKey: random() < 0.2,
          bubbles: true,
          cancelable: true,
        }),
      );
    case "ctrl":
      return fire(
        new KeyboardEvent("keydown", {
          key: pick(random, CTRL),
          ctrlKey: true,
          bubbles: true,
          cancelable: true,
        }),
      );
    case "input": {
      const inputType = pick(random, INPUTS);
      const data = inputType === "insertText" ? pick(random, LETTERS) : null;
      fire(new InputEvent("beforeinput", { inputType, data, bubbles: true, cancelable: true }));
      return fire(new InputEvent("input", { inputType, data, bubbles: true }));
    }
    case "paste":
    case "cut":
    case "drop": {
      const event = new Event(kind, { bubbles: true, cancelable: true });
      Object.defineProperty(event, kind === "drop" ? "dataTransfer" : "clipboardData", {
        value: board,
      });
      return fire(event);
    }
    case "check":
      return page
        .querySelector<HTMLElement>(".check")
        ?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    case "cell":
      return page
        .querySelectorAll("td")
        [Math.floor(random() * 4)]?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    case "head":
      return page
        .querySelector('th button[data-act="column"]')
        ?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    default:
      return fire(new MouseEvent("dblclick", { bubbles: true }));
  }
};

const WRITING = /write|put|save|attach|task_|capture|tick|edit|lock|merge/;

beforeEach(() => {
  ipc.cmds = [];
  ipc.drawn = DRAWN;
  core.edits = 0;
});

describe("a page drawn in reader mode", () => {
  it("is not editable, and shows its tables read-only", async () => {
    const view = render(<Sheet value={BODY} label="Plan" reading onWrite={() => {}} />);
    const frame = await waitFor(() => {
      const one = view.container.querySelector("iframe") as HTMLIFrameElement;
      expect(one).toBeTruthy();
      return one;
    });
    const page = await loaded(frame);
    await waitFor(() => expect(page.querySelector(".table.dressed")).toBeTruthy());
    expect(page.querySelector(".page")?.getAttribute("contenteditable")).not.toBe("true");
    expect(page.querySelectorAll(".row-grip, .row-add")).toHaveLength(0);
    expect(page.querySelectorAll('th button[data-act="column"]').length).toBeGreaterThan(0);
  });

  it("is not changed by any key, typing, paste, cut, drop or click, whatever the order", async () => {
    const writes: string[] = [];
    const settles: unknown[] = [];
    const view = render(
      <Sheet
        value={BODY}
        label="Plan"
        reading
        onWrite={(text) => writes.push(text)}
        onSettle={(...rest) => settles.push(rest)}
      />,
    );
    const frame = await waitFor(() => {
      const one = view.container.querySelector("iframe") as HTMLIFrameElement;
      expect(one).toBeTruthy();
      return one;
    });
    const page = await loaded(frame);
    await waitFor(() => expect(page.querySelector(".table.dressed")).toBeTruthy());
    const before = page.querySelector(".page")?.textContent;
    const asked = ipc.cmds.length;
    const errors: string[] = [];
    const noted = (event: ErrorEvent) => {
      errors.push(event.message);
      event.preventDefault();
    };
    window.addEventListener("error", noted);
    for (let seed = 1; seed <= 40; seed++) {
      const random = mulberry32(seed);
      for (let step = 0; step < 40; step++) {
        try {
          act(page, random, pick(random, ACTS));
        } catch (thrown) {
          errors.push(String(thrown));
        }
      }
      await new Promise((later) => setTimeout(later, 0));
    }
    window.removeEventListener("error", noted);
    expect(errors).toEqual([]);
    expect(writes.filter((one) => one !== BODY)).toEqual([]);
    expect(settles).toEqual([]);
    expect(core.edits).toBe(0);
    expect(ipc.cmds.slice(asked).filter((one) => WRITING.test(one))).toEqual([]);
    expect(page.querySelector(".page")?.textContent).toBe(before);
    expect(page.querySelector(".page")?.getAttribute("contenteditable")).not.toBe("true");
  }, 120_000);

  it("would write the same clicks and keys when not read, so the walk reaches the page", async () => {
    const writes: string[] = [];
    const view = render(<Sheet value={BODY} label="Plan" onWrite={(text) => writes.push(text)} />);
    const frame = await waitFor(() => {
      const one = view.container.querySelector("iframe") as HTMLIFrameElement;
      expect(one).toBeTruthy();
      return one;
    });
    const page = await loaded(frame);
    await waitFor(() => expect(page.querySelector(".table.dressed")).toBeTruthy());
    page.querySelector(".check")?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    expect(writes.length).toBeGreaterThan(0);
  });

  it("hands Ctrl+F on to the window, where the finder listens", async () => {
    const view = render(<Sheet value={BODY} label="Plan" reading onWrite={() => {}} />);
    const frame = await waitFor(() => {
      const one = view.container.querySelector("iframe") as HTMLIFrameElement;
      expect(one).toBeTruthy();
      return one;
    });
    const page = await loaded(frame);
    const event = new KeyboardEvent("keydown", {
      key: "f",
      ctrlKey: true,
      bubbles: true,
      cancelable: true,
    });
    const heard: boolean[] = [];
    const finder = (one: KeyboardEvent) => heard.push(findAsked(one));
    window.addEventListener("keydown", finder);
    page.querySelector("p")?.dispatchEvent(event);
    window.removeEventListener("keydown", finder);
    expect(heard).toEqual([true]);
  });
});
