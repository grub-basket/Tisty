import {
  act,
  cleanup,
  fireEvent,
  render,
  renderHook,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { actions } from "../commanding";
import { type Desk, DeskProvider } from "../desk";
import type { Hands } from "../docMenus";
import { fill, t } from "../locales";
import {
  READER_ASKED,
  readerHere,
  readerOffered,
  readerOn,
  readerTo,
  readingHere,
} from "../readerMode";
import Docs from "../ui/Docs";
import { READER_KEY, Reader, readerAsked, useReaderMode } from "../ui/ReaderMode";
import { findAsked } from "../ui/wholeKeys";

const store = vi.hoisted(() => ({
  bodies: {} as Record<string, string>,
  writes: [] as string[],
  write: null as null | ((text: string) => void),
  seen: null as null | {
    reading: boolean;
    more: boolean;
    markdown: boolean;
    whole: number;
  },
}));

vi.mock("../desk", async (real) => ({
  ...(await real<typeof import("../desk")>()),
  useDesk: () => ({ papersChanged: () => {} }),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  ask: () => Promise.resolve(true),
  save: () => Promise.resolve(null),
  open: () => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening((cmd: string, args?: Record<string, unknown>) => {
    switch (cmd) {
      case "doc_read":
        return Promise.resolve(store.bodies[String(args?.id)] ?? "");
      case "doc_write":
        store.writes.push(String(args?.body));
        return Promise.resolve({ id: String(args?.id), title: "Compras" });
      case "doc_lock":
        return Promise.resolve(null);
      case "doc_backable":
        return Promise.resolve(false);
      case "capture_known":
        return Promise.resolve({ lists: [], tags: [] });
      case "read":
        return Promise.resolve({ title: "", tags: [], spans: [], offers: [] });
      case "agent_doc":
        return Promise.resolve(null);
      case "agent_hook_look_wsl":
        return Promise.resolve([]);
      default:
        return Promise.resolve(null);
    }
  }),
}));

vi.mock("../ui/Sheet", () => ({
  default: ({
    value,
    reading,
    more,
    view,
    wholeAsked,
    onShaped,
    onWrite,
  }: {
    value: string;
    reading?: boolean;
    more?: React.ReactNode;
    view?: { markdown: boolean };
    wholeAsked?: number;
    onShaped?: (text: string) => void;
    onWrite?: (text: string) => void;
  }) => {
    store.write = onWrite ?? null;
    store.seen = {
      reading: Boolean(reading),
      more: Boolean(more),
      markdown: Boolean(view?.markdown),
      whole: wholeAsked ?? 0,
    };
    onShaped?.(value);
    return (
      <div data-testid="sheet" data-reading={reading ? "yes" : "no"}>
        {more}
      </div>
    );
  },
}));

const press = (key: string, init: KeyboardEventInit = {}, on: EventTarget = document.body) => {
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...init });
  act(() => {
    on.dispatchEvent(event);
  });
  return event;
};

const chord = (init: KeyboardEventInit = {}) =>
  press("R", { ctrlKey: true, shiftKey: true, ...init });

const ask = () =>
  act(() => {
    window.dispatchEvent(new CustomEvent(READER_ASKED));
  });

const modal = () => {
  const one = document.createElement("div");
  one.setAttribute("aria-modal", "true");
  document.body.append(one);
  return one;
};

const forgotten = () => {
  readerTo("one", false);
  readerTo("two", false);
  readerTo("a3f1-0001", false);
  readingHere(null);
};

beforeEach(() => {
  vi.useRealTimers();
  forgotten();
  store.writes = [];
  store.write = null;
  store.seen = null;
});

afterEach(() => {
  forgotten();
  document.body.innerHTML = "";
});

describe("the state of reader mode", () => {
  it("is per document, and flips only the one asked", () => {
    readerTo("one", true);
    expect(readerOn("one")).toBe(true);
    expect(readerOn("two")).toBe(false);
    readerTo("one", false);
    expect(readerOn("one")).toBe(false);
  });

  it("knows whether the document shown now is read", () => {
    readerTo("one", true);
    expect(readerHere()).toBe(false);
    readingHere("two");
    expect(readerHere()).toBe(false);
    readingHere("one");
    expect(readerHere()).toBe(true);
    readingHere(null);
    expect(readerHere()).toBe(false);
  });
});

describe("turning reader mode on and off", () => {
  it("flips with Ctrl+Shift+R, and takes the key from the page", () => {
    const mode = renderHook(() => useReaderMode("one", true));
    expect(chord().defaultPrevented).toBe(true);
    expect(mode.result.current).toBe(true);
    chord();
    expect(mode.result.current).toBe(false);
  });

  it("answers Cmd+Shift+R too, and nothing that only looks like it", () => {
    const mode = renderHook(() => useReaderMode("one", true));
    press("R", { metaKey: true, shiftKey: true });
    expect(mode.result.current).toBe(true);
    readerTo("one", false);
    press("R", { ctrlKey: true });
    press("R", { ctrlKey: true, shiftKey: true, altKey: true });
    press("R", { ctrlKey: true, shiftKey: true, repeat: true });
    press("R", { shiftKey: true });
    press("F", { ctrlKey: true, shiftKey: true });
    expect(readerOn("one")).toBe(false);
    expect(readerAsked(new KeyboardEvent("keydown", { key: "r", ctrlKey: true }))).toBe(false);
  });

  it("flips when the palette asks for it", () => {
    const mode = renderHook(() => useReaderMode("one", true));
    ask();
    expect(mode.result.current).toBe(true);
    ask();
    expect(mode.result.current).toBe(false);
  });

  it("does not flip, by key or by ask, while a modal is open", () => {
    const mode = renderHook(() => useReaderMode("one", true));
    modal();
    chord();
    expect(mode.result.current).toBe(false);
  });

  it("is never on when the document cannot be read this way", () => {
    readerTo("one", true);
    const mode = renderHook(() => useReaderMode("one", false));
    expect(mode.result.current).toBe(false);
    chord();
    ask();
    expect(readerOn("one")).toBe(true);
    expect(readerHere()).toBe(false);
  });

  it("is offered only while a document that can be read this way is shown", () => {
    expect(readerOffered()).toBe(false);
    const mode = renderHook(({ able }) => useReaderMode("one", able), {
      initialProps: { able: true },
    });
    expect(readerOffered()).toBe(true);
    mode.rerender({ able: false });
    expect(readerOffered()).toBe(false);
    mode.rerender({ able: true });
    expect(readerOffered()).toBe(true);
    mode.unmount();
    expect(readerOffered()).toBe(false);
  });

  it("hears nothing without a document", () => {
    renderHook(() => useReaderMode(undefined, true));
    chord();
    ask();
    expect(readerOn("one")).toBe(false);
  });

  it("never leaves with Esc", () => {
    const mode = renderHook(() => useReaderMode("one", true));
    chord();
    for (const on of [document.body, window, document]) press("Escape", {}, on);
    press("Escape", { shiftKey: true });
    expect(mode.result.current).toBe(true);
  });

  it("keeps each document as it was left", () => {
    const mode = renderHook(({ doc }) => useReaderMode(doc, true), {
      initialProps: { doc: "one" },
    });
    chord();
    mode.rerender({ doc: "two" });
    expect(mode.result.current).toBe(false);
    chord();
    expect(mode.result.current).toBe(true);
    mode.rerender({ doc: "one" });
    expect(mode.result.current).toBe(true);
    expect(readerOn("two")).toBe(true);
  });

  it("stops hearing once the window goes", () => {
    const mode = renderHook(() => useReaderMode("one", true));
    mode.unmount();
    chord();
    ask();
    expect(readerOn("one")).toBe(false);
    expect(readerHere()).toBe(false);
  });

  it("leaves Ctrl+F to the window's finder", () => {
    renderHook(() => useReaderMode("one", true));
    chord();
    const finder = vi.fn((event: KeyboardEvent) => {
      if (findAsked(event) && !event.defaultPrevented) event.preventDefault();
    });
    window.addEventListener("keydown", finder);
    const event = press("f", { ctrlKey: true });
    window.removeEventListener("keydown", finder);
    expect(finder).toHaveBeenCalledTimes(1);
    expect(findAsked(event)).toBe(true);
    expect(event.defaultPrevented).toBe(true);
    expect(readerOn("one")).toBe(true);
  });
});

describe("the Edit button and the status line", () => {
  const edit = () => document.querySelector<HTMLElement>("[data-reader-edit]");
  const awake = () => edit()?.classList.contains("opacity-100") ?? false;
  const moved = (on: EventTarget) =>
    act(() => {
      on.dispatchEvent(new MouseEvent("mousemove", { bubbles: true }));
    });

  it("is not drawn while the document is written", () => {
    render(<Reader doc="one" on={false} page={null} />);
    expect(edit()).toBeNull();
  });

  it("stays hidden until the mouse moves over the window, and fades after 2 s", () => {
    vi.useFakeTimers();
    render(<Reader doc="one" on={true} page={null} />);
    expect(edit()).not.toBeNull();
    expect(awake()).toBe(false);
    expect(edit()?.className).toContain("pointer-events-none");
    moved(window);
    expect(awake()).toBe(true);
    act(() => {
      vi.advanceTimersByTime(1900);
    });
    expect(awake()).toBe(true);
    act(() => {
      vi.advanceTimersByTime(200);
    });
    expect(awake()).toBe(false);
  });

  it("wakes with the mouse over the page's own document too, and a new move rests the 2 s anew", () => {
    vi.useFakeTimers();
    const frame = document.createElement("iframe");
    document.body.append(frame);
    const page = frame.contentWindow as Window;
    render(<Reader doc="one" on={true} page={page.document} />);
    moved(page.document);
    expect(awake()).toBe(true);
    act(() => {
      vi.advanceTimersByTime(1500);
    });
    moved(page.document);
    act(() => {
      vi.advanceTimersByTime(1500);
    });
    expect(awake()).toBe(true);
    act(() => {
      vi.advanceTimersByTime(600);
    });
    expect(awake()).toBe(false);
  });

  it("leaves reader mode when clicked", () => {
    readerTo("one", true);
    render(<Reader doc="one" on={true} page={null} />);
    fireEvent.click(edit() as HTMLElement);
    expect(readerOn("one")).toBe(false);
  });

  it("names its key, and says the mode to the screen readers on entering and leaving", () => {
    const say = vi.fn();
    const held = (on: boolean) => (
      <DeskProvider value={{ say } as unknown as Desk}>
        <Reader doc="one" on={on} page={null} />
      </DeskProvider>
    );
    const view = render(held(false));
    expect(say).not.toHaveBeenCalled();
    expect(screen.queryByRole("status")).toBeNull();
    view.rerender(held(true));
    expect(say).toHaveBeenLastCalledWith(fill("readerEntered", READER_KEY));
    expect(edit()?.getAttribute("aria-keyshortcuts")).toBe(READER_KEY);
    expect(edit()?.textContent).toBe(t("readerEdit"));
    view.rerender(held(false));
    expect(say).toHaveBeenLastCalledWith(t("readerLeft"));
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
  const entry = () =>
    actions({
      chosen: { named: "docs", doc: "a3f1-0001" },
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
    } as never).find((one) => one.key === "reader") as
      | { label: string; keys?: string; onPick: () => void }
      | undefined;

  it("offers to enter, with the shortcut", () => {
    renderHook(() => useReaderMode("a3f1-0001", true));
    expect(entry()?.label).toBe(t("readerOn"));
    expect(entry()?.keys).toBe(READER_KEY);
  });

  it("offers to leave once the shown document is read", () => {
    readerTo("one", true);
    readingHere("one");
    expect(entry()?.label).toBe(t("readerOff"));
  });

  it("is left out while no document can be read this way, and back once there is", () => {
    cleanup();
    expect(entry()).toBeUndefined();
    renderHook(() => useReaderMode("a3f1-0001", true));
    expect(entry()).toBeDefined();
  });

  it("asks the window for the mode when picked", () => {
    renderHook(() => useReaderMode("a3f1-0001", true));
    const heard = vi.fn();
    window.addEventListener(READER_ASKED, heard);
    entry()?.onPick();
    window.removeEventListener(READER_ASKED, heard);
    expect(heard).toHaveBeenCalledTimes(1);
  });
});

describe("a document in reader mode", () => {
  const known = [
    { id: "01F", file: "a3f1-0001", title: "Compras", folder: null, archived: false, away: false },
  ];
  const locked = [{ ...known[0], locked: true }];

  beforeEach(() => {
    store.bodies = { "a3f1-0001": "# Compras\n\nleche" };
  });

  const shown = async (list = known) => {
    render(<Docs open="a3f1-0001" known={list} onKept={vi.fn()} onError={vi.fn()} />);
    await screen.findByTestId("sheet");
    await waitFor(() => expect(store.seen).not.toBeNull());
  };
  const edit = () => document.querySelector("[data-reader-edit]");
  const sheet = () => screen.getByTestId("sheet");

  it("reaches the sheet as reading, and shows the way back to editing", async () => {
    await shown();
    expect(sheet().dataset.reading).toBe("no");
    expect(edit()).toBeNull();
    chord();
    await waitFor(() => expect(sheet().dataset.reading).toBe("yes"));
    expect(edit()).not.toBeNull();
    expect(readerHere()).toBe(true);
    fireEvent.click(edit() as Element);
    await waitFor(() => expect(sheet().dataset.reading).toBe("no"));
    expect(edit()).toBeNull();
  });

  it("takes the page's menu away while it is read, and gives it back", async () => {
    await shown();
    expect(screen.queryByRole("button", { name: t("pageMore") })).not.toBeNull();
    chord();
    await waitFor(() => expect(screen.queryByRole("button", { name: t("pageMore") })).toBeNull());
    ask();
    await waitFor(() =>
      expect(screen.queryByRole("button", { name: t("pageMore") })).not.toBeNull(),
    );
  });

  it("turns the Markdown view off on entering", async () => {
    await shown();
    fireEvent.mouseDown(screen.getByRole("button", { name: t("pageMore") }));
    fireEvent.click(await screen.findByRole("menuitem", { name: new RegExp(t("viewMarkdown")) }));
    await waitFor(() => expect(store.seen?.markdown).toBe(true));
    chord();
    await waitFor(() => expect(store.seen?.markdown).toBe(false));
    expect(store.seen?.reading).toBe(true);
  });

  it("does nothing on Ctrl+E while read, and answers it once writing again", async () => {
    await shown();
    press("e", { ctrlKey: true });
    await waitFor(() => expect(store.seen?.whole).toBe(1));
    chord();
    await waitFor(() => expect(store.seen?.reading).toBe(true));
    press("e", { ctrlKey: true });
    ask();
    await waitFor(() => expect(store.seen?.reading).toBe(false));
    expect(store.seen?.whole).toBe(1);
    press("e", { ctrlKey: true });
    await waitFor(() => expect(store.seen?.whole).toBe(2));
  });

  it("writes nothing to the document", async () => {
    await shown();
    chord();
    await waitFor(() => expect(store.seen?.reading).toBe(true));
    for (const key of ["a", "Enter", "Backspace", "Delete"]) press(key);
    await new Promise((later) => setTimeout(later, 50));
    expect(store.writes).toEqual([]);
  });

  it("still writes the last words typed just before entering reader mode", async () => {
    await shown();
    const typed = "# Compras\n\nleche y pan";
    act(() => store.write?.(typed));
    chord();
    await waitFor(() => expect(store.seen?.reading).toBe(true));
    await waitFor(() => expect(store.writes).toContain(typed), { timeout: 4000 });
  });

  it("is not offered for a locked document, which keeps its Unlock line and no Edit button", async () => {
    await shown(locked);
    expect(screen.getByRole("button", { name: t("unlockIt") })).toBeTruthy();
    chord();
    ask();
    expect(sheet().dataset.reading).toBe("yes");
    expect(edit()).toBeNull();
    expect(readerOn("a3f1-0001")).toBe(false);
    expect(readerOffered()).toBe(false);
    expect(screen.getByRole("button", { name: t("unlockIt") })).toBeTruthy();
  });
});
