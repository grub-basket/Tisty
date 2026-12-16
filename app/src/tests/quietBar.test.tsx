import { act, cleanup, fireEvent, render, renderHook, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { actions } from "../commanding";
import type { Hands } from "../docMenus";
import { focusTo } from "../focusing";
import { t } from "../locales";
import { useFocusMode } from "../ui/Focusing";
import HelpKey from "../ui/HelpKey";
import type { Choice } from "../ui/Menu";
import { barPinned, pinBar, QuietBar } from "../ui/QuietBar";

const fake = vi.hoisted(() => ({ reach: null as unknown, picks: [] as string[] }));

vi.mock("../ui/editorReach", async (original) => ({
  ...(await original<typeof import("../ui/editorReach")>()),
  pageReach: () => fake.reach,
}));

vi.mock("../guide/asked", () => ({ askedHere: () => Promise.resolve(undefined) }));

const choice = (key: string, extra: Partial<Choice> = {}): Choice => ({
  key,
  label: `L-${key}`,
  onPick: () => fake.picks.push(key),
  ...extra,
});

const makeReach = () => ({
  formattable: true,
  limited: false,
  format: vi.fn(),
  undo: vi.fn(() => fake.picks.push("undo")),
  redo: vi.fn(() => fake.picks.push("redo")),
  formats: () => [
    choice("format-bold", { keys: "Ctrl+B" }),
    choice("format-struck", { keys: "Ctrl Shift X" }),
    choice("format-italic", { keys: "Ctrl+I" }),
    choice("format-underlined"),
    choice("format-codeSpan"),
    choice("format-linkIt"),
    choice("pen-yellow"),
    choice("format-other"),
  ],
  inserts: () => [
    choice("h1"),
    choice("bullets"),
    choice("numbers"),
    choice("todo"),
    choice("table"),
    choice("quote"),
  ],
});

let frame: HTMLIFrameElement;
let holder: HTMLElement;
let spot: HTMLDivElement;
let doc: Document;

const rect = (left: number, top: number, width: number, height: number) =>
  ({
    left,
    top,
    width,
    height,
    right: left + width,
    bottom: top + height,
    x: left,
    y: top,
  }) as DOMRect;

const mount = (still = false) => render(<QuietBar page={doc} still={still} />, { container: spot });

const press = (key: string, init: KeyboardEventInit = {}, on: EventTarget = window) => {
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...init });
  act(() => {
    on.dispatchEvent(event);
  });
  return event;
};

const bar = () => screen.queryByRole("toolbar");
const frames = async () => {
  await act(async () => {
    await vi.advanceTimersByTimeAsync(20);
  });
};
const move = (x: number, y: number) =>
  act(() => {
    window.dispatchEvent(new MouseEvent("mousemove", { clientX: x, clientY: y, bubbles: true }));
  });
const wait = (ms: number) =>
  act(() => {
    vi.advanceTimersByTime(ms);
  });
const summon = async () => {
  press("F1", { ctrlKey: true });
  await frames();
};

beforeEach(() => {
  vi.useFakeTimers();
  pinBar(false);
  focusTo(false);
  fake.picks = [];
  fake.reach = makeReach();
  Object.defineProperty(HTMLElement.prototype, "offsetParent", {
    configurable: true,
    get() {
      return this.closest("main");
    },
  });
  holder = document.createElement("main");
  document.body.append(holder);
  holder.getBoundingClientRect = () => rect(0, 100, 600, 400);
  frame = document.createElement("iframe");
  holder.append(frame);
  spot = document.createElement("div");
  holder.append(spot);
  frame.getBoundingClientRect = () => rect(50, 140, 400, 300);
  doc = frame.contentDocument as Document;
  vi.spyOn(window, "requestAnimationFrame").mockImplementation((run) =>
    window.setTimeout(() => run(0), 0),
  );
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.useRealTimers();
  delete (HTMLElement.prototype as { offsetParent?: unknown }).offsetParent;
  document.body.innerHTML = "";
});

describe("showing the bar", () => {
  it("is hidden until it is asked for", () => {
    mount();
    expect(bar()).toBeNull();
  });

  it("opens on Ctrl+F1 and focuses its first button, and Ctrl+F1 inside closes it", async () => {
    mount();
    await summon();
    const toolbar = screen.getByRole("toolbar");
    expect(toolbar.getAttribute("aria-label")).toBe(t("quietBar"));
    expect(document.activeElement).toBe(toolbar.querySelector("button"));
    const closed = press("F1", { ctrlKey: true });
    expect(closed.defaultPrevented).toBe(true);
    expect(bar()).toBeNull();
  });

  it("ignores F1 without Ctrl, with Shift or Alt, and repeats", async () => {
    mount();
    press("F1");
    press("F1", { ctrlKey: true, shiftKey: true });
    press("F1", { ctrlKey: true, altKey: true });
    press("F1", { ctrlKey: true, repeat: true });
    await frames();
    expect(bar()).toBeNull();
  });

  it("opens on Ctrl+F1 inside an editing block of the page", async () => {
    mount();
    const block = doc.createElement("div");
    block.className = "editing";
    doc.body.append(block);
    press("F1", { ctrlKey: true }, block);
    await frames();
    expect(bar()).not.toBeNull();
  });

  it("does not open on Ctrl+F1 inside the page outside an editing block", async () => {
    mount();
    press("F1", { ctrlKey: true }, doc.body);
    await frames();
    expect(bar()).toBeNull();
  });

  it("opens when the mouse rests in the strip and closes after it leaves", async () => {
    mount();
    move(200, 110);
    wait(399);
    expect(bar()).toBeNull();
    wait(1);
    expect(bar()).not.toBeNull();
    move(200, 300);
    wait(699);
    expect(bar()).not.toBeNull();
    wait(1);
    expect(bar()).toBeNull();
  });

  it("does not open when the mouse rests outside the strip or the frame", () => {
    mount();
    move(200, 300);
    move(500, 110);
    wait(1000);
    expect(bar()).toBeNull();
  });

  it("closes on typing in the page unless it is pinned", async () => {
    mount();
    await summon();
    act(() => {
      doc.dispatchEvent(new Event("beforeinput", { bubbles: true }));
    });
    expect(bar()).toBeNull();
    pinBar(true);
    await summon();
    expect(bar()).not.toBeNull();
    act(() => {
      doc.dispatchEvent(new Event("beforeinput", { bubbles: true }));
    });
    expect(bar()).not.toBeNull();
  });
});

describe("when it must stay hidden", () => {
  it("stays hidden while still, in focus mode, or without a page", async () => {
    pinBar(true);
    const { rerender } = mount(true);
    expect(bar()).toBeNull();
    focusTo(true);
    rerender(<QuietBar page={doc} still={false} />);
    expect(bar()).toBeNull();
    focusTo(false);
    rerender(<QuietBar page={null} still={false} />);
    await summon();
    expect(bar()).toBeNull();
  });

  it("leaves when focus mode starts", async () => {
    mount();
    await summon();
    act(() => focusTo(true));
    expect(bar()).toBeNull();
  });

  it("does not open when there is no reach", async () => {
    fake.reach = null;
    mount();
    await summon();
    expect(bar()).toBeNull();
  });

  it("goes away when a pinned bar loses its reach", async () => {
    pinBar(true);
    mount();
    await frames();
    expect(bar()).not.toBeNull();
    fake.reach = null;
    wait(750);
    expect(bar()).toBeNull();
  });
});

describe("pinning", () => {
  it("renders on mount without being called when pinned", async () => {
    pinBar(true);
    mount();
    await frames();
    expect(bar()).not.toBeNull();
  });

  it("toggles aria-pressed and is kept", async () => {
    mount();
    await summon();
    const pin = screen.getByRole("button", { name: t("quietBarPin") });
    expect(pin.getAttribute("aria-pressed")).toBe("false");
    fireEvent.click(pin);
    expect(barPinned()).toBe(true);
    expect(JSON.parse(localStorage.getItem("tisty.quietBar") ?? "{}")).toEqual({ pinned: true });
    expect(pin.getAttribute("aria-pressed")).toBe("true");
    expect(pin.getAttribute("aria-label")).toBe(t("quietBarPin"));
    fireEvent.click(pin);
    expect(JSON.parse(localStorage.getItem("tisty.quietBar") ?? "{}")).toEqual({ pinned: false });
  });
});

describe("the buttons", () => {
  it("run the matching choice from a fresh reach once the mouse called the bar", async () => {
    pinBar(true);
    mount();
    await frames();
    fake.reach = makeReach();
    fireEvent.click(screen.getByRole("button", { name: /^L-format-bold/ }));
    fireEvent.click(screen.getByRole("button", { name: /^L-pen-yellow/ }));
    fireEvent.click(screen.getByRole("button", { name: /^L-h1/ }));
    expect(fake.picks).toEqual(["format-bold", "pen-yellow", "h1"]);
  });

  it("run undo and redo on the reach held since Ctrl+F1", async () => {
    mount();
    await summon();
    const fresh = fake.reach as ReturnType<typeof makeReach>;
    fireEvent.click(screen.getByRole("button", { name: new RegExp(`^${t("undoIt")}`) }));
    fireEvent.click(screen.getByRole("button", { name: new RegExp(`^${t("redoIt")}`) }));
    expect(fresh.undo).toHaveBeenCalledTimes(1);
    expect(fresh.redo).toHaveBeenCalledTimes(1);
  });

  it("let go of the reach held since Ctrl+F1 once the page is clicked", async () => {
    mount();
    await summon();
    const old = fake.reach as ReturnType<typeof makeReach>;
    act(() => {
      doc.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
    });
    const fresh = makeReach();
    fake.reach = fresh;
    fireEvent.click(screen.getByRole("button", { name: new RegExp(`^${t("undoIt")}`) }));
    expect(old.undo).not.toHaveBeenCalled();
    expect(fresh.undo).toHaveBeenCalledTimes(1);
  });

  it("show only the known formats and blocks, keeping the rest for the menu", async () => {
    mount();
    await summon();
    expect(screen.queryByRole("button", { name: /L-format-other/ })).toBeNull();
    expect(screen.queryByRole("button", { name: /L-quote/ })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: t("quietBarMore") }));
    expect(screen.getByRole("menu")).toBeTruthy();
    expect(screen.getByText("L-quote")).toBeTruthy();
  });

  it("leave the page selection alone on mousedown", async () => {
    mount();
    await summon();
    for (const button of screen.getAllByRole("button")) {
      const event = new MouseEvent("mousedown", { bubbles: true, cancelable: true });
      act(() => {
        button.dispatchEvent(event);
      });
      expect(event.defaultPrevented).toBe(true);
    }
  });

  it("are all named, with the shortcut in the name, title and keyshortcuts", async () => {
    mount();
    await summon();
    const buttons = screen.getAllByRole("button");
    for (const button of buttons) {
      expect(button.getAttribute("aria-label")).toBeTruthy();
      expect(button.getAttribute("title")).toBe(button.getAttribute("aria-label"));
    }
    const bold = screen.getByRole("button", { name: "L-format-bold (Ctrl+B)" });
    expect(bold.getAttribute("title")).toBe("L-format-bold (Ctrl+B)");
    expect(bold.getAttribute("aria-keyshortcuts")).toBe("Ctrl+B");
    const plain = screen.getByRole("button", { name: "L-format-underlined" });
    expect(plain.hasAttribute("aria-keyshortcuts")).toBe(false);
    const struck = screen.getByRole("button", { name: "L-format-struck (Ctrl Shift X)" });
    expect(struck.getAttribute("aria-keyshortcuts")).toBe("Control+Shift+X");
    expect(screen.getByRole("toolbar").getAttribute("aria-keyshortcuts")).toMatch(/F1$/);
  });
});

describe("walking the bar with the keys", () => {
  const stops = () =>
    screen.getAllByRole("button").filter((one) => one.getAttribute("tabindex") === "0");

  it("keeps exactly one tab stop and moves it with the arrows, Home and End", async () => {
    mount();
    await summon();
    const buttons = screen.getAllByRole("button");
    const toolbar = screen.getByRole("toolbar");
    expect(stops()).toEqual([buttons[0]]);
    fireEvent.keyDown(toolbar, { key: "ArrowRight" });
    expect(stops()).toEqual([buttons[1]]);
    fireEvent.keyDown(toolbar, { key: "ArrowLeft" });
    fireEvent.keyDown(toolbar, { key: "ArrowLeft" });
    expect(stops()).toEqual([buttons[buttons.length - 1]]);
    fireEvent.keyDown(toolbar, { key: "Home" });
    expect(stops()).toEqual([buttons[0]]);
    fireEvent.keyDown(toolbar, { key: "End" });
    expect(stops()).toEqual([buttons[buttons.length - 1]]);
    await frames();
    expect(document.activeElement).toBe(buttons[buttons.length - 1]);
  });

  it("keeps a tab stop when the bar loses buttons under it", async () => {
    pinBar(true);
    mount();
    await frames();
    fireEvent.keyDown(screen.getByRole("toolbar"), { key: "End" });
    fake.reach = { ...makeReach(), formattable: false, inserts: () => [] };
    wait(750);
    expect(stops()).toHaveLength(1);
    expect(screen.getAllByRole("button")).toHaveLength(4);
  });

  it("closes on Escape, stops it there and hands the keys back to the page's sheet", async () => {
    mount();
    await summon();
    const focus = vi.spyOn(frame, "focus");
    const sheet = doc.createElement("div");
    sheet.className = "page";
    sheet.tabIndex = 0;
    doc.body.append(sheet);
    const sheetFocus = vi.spyOn(sheet, "focus");
    const outer = vi.fn();
    window.addEventListener("keydown", outer);
    const event = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
    act(() => {
      screen.getByRole("button", { name: /L-format-bold/ }).dispatchEvent(event);
    });
    window.removeEventListener("keydown", outer);
    expect(bar()).toBeNull();
    expect(outer).not.toHaveBeenCalled();
    expect(focus).toHaveBeenCalled();
    expect(sheetFocus).toHaveBeenCalled();
  });

  it("stays on Escape when pinned", async () => {
    pinBar(true);
    mount();
    await frames();
    fireEvent.keyDown(screen.getByRole("toolbar"), { key: "Escape" });
    expect(bar()).not.toBeNull();
  });
});

describe("the F1 key for help", () => {
  it("opens help on a plain F1 but not with Ctrl held", async () => {
    const onHelp = vi.fn();
    render(<HelpKey onHelp={onHelp} />);
    press("F1", { ctrlKey: true });
    press("F1", { metaKey: true });
    await vi.advanceTimersByTimeAsync(10);
    expect(onHelp).not.toHaveBeenCalled();
    press("F1");
    await vi.advanceTimersByTimeAsync(10);
    expect(onHelp).toHaveBeenCalledTimes(1);
  });
});

describe("the palette's entry", () => {
  const hands = {
    papers: { folders: [], docs: [] },
    showing: "a3f1-0001",
    newDoc: vi.fn(),
    newDiagram: vi.fn(),
    bringIn: vi.fn(),
    makeFolder: vi.fn(),
    parcels: { takeParcel: vi.fn(), packUp: vi.fn() },
  } as unknown as Hands;
  const all = (doc: string | null = "a3f1-0001") =>
    actions({
      chosen: { named: "docs", doc },
      here: null,
      hands,
      board: "board-file",
      folded: false,
      choose: vi.fn(),
      library: vi.fn(),
      diary: vi.fn(),
      capture: vi.fn(),
      find: vi.fn(),
      fold: vi.fn(),
    } as never);
  const entry = () => all().find((one) => one.key === "quietBar") as Choice | undefined;

  beforeEach(() => {
    renderHook(() => useFocusMode(true));
  });

  it("is offered with a document open and not without one", () => {
    expect(entry()).toBeTruthy();
    expect(all(null).find((one) => one.key === "quietBar")).toBeUndefined();
  });

  it("toggles the pin and changes its label", () => {
    expect(entry()?.label).toBe(t("quietBarPin"));
    entry()?.onPick?.();
    expect(barPinned()).toBe(true);
    expect(entry()?.label).toBe(t("quietBarUnpin"));
    entry()?.onPick?.();
    expect(barPinned()).toBe(false);
  });
});
