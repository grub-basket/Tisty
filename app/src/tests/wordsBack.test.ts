import { afterEach, describe, expect, it, vi } from "vitest";
import { brimmingWeight } from "../ui/footSaid";
import { frameBodyHeld, keepsWords, keysAdrift, WORDS_BACK, wordsBack } from "../ui/wordsBack";

vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({}) }));

afterEach(() => {
  document.body.innerHTML = "";
  vi.useRealTimers();
});

describe("words back", () => {
  it("tells the window on a timeout, not at once", () => {
    vi.useFakeTimers();
    const heard = vi.fn();
    window.addEventListener(WORDS_BACK, heard);
    wordsBack();
    expect(heard).not.toHaveBeenCalled();
    vi.runAllTimers();
    expect(heard).toHaveBeenCalledTimes(1);
    window.removeEventListener(WORDS_BACK, heard);
  });
});

describe("keys adrift", () => {
  it("are adrift when nothing holds focus", () => {
    (document.activeElement as HTMLElement | null)?.blur();
    expect(keysAdrift(null, null)).toBe(true);
  });

  it("are adrift when the room itself holds focus", () => {
    const room = document.createElement("div");
    room.tabIndex = -1;
    document.body.append(room);
    room.focus();
    expect(keysAdrift(room, null)).toBe(true);
  });

  it("are not adrift while something else holds them", () => {
    const room = document.createElement("div");
    const input = document.createElement("input");
    document.body.append(room, input);
    input.focus();
    expect(keysAdrift(room, null)).toBe(false);
  });

  it("are adrift when a window button kept the focus after hiding the window", () => {
    const chrome = document.createElement("div");
    chrome.dataset.chrome = "";
    const close = document.createElement("button");
    chrome.append(close);
    document.body.append(chrome);
    close.focus();
    expect(keysAdrift(null, null)).toBe(true);
    chrome.remove();
  });

  it("are adrift when the page's frame holds focus but its document does not", () => {
    const frame = document.createElement("iframe");
    document.body.append(frame);
    frame.focus();
    const page = { frameElement: frame, document: { hasFocus: () => false } } as unknown as Window;
    expect(keysAdrift(null, page)).toBe(true);
    const sheet = document.createElement("div");
    const held = {
      frameElement: frame,
      document: {
        hasFocus: () => true,
        activeElement: sheet,
        body: document.createElement("body"),
      },
    } as unknown as Window;
    expect(keysAdrift(null, held)).toBe(false);
  });

  it("are adrift when what held them inside the page was drawn away, leaving its body", () => {
    const frame = document.createElement("iframe");
    document.body.append(frame);
    const inner = frame.contentDocument as Document;
    const menu = inner.createElement("button");
    inner.body.append(menu);
    frame.focus();
    menu.focus();
    const page = frame.contentWindow as Window;
    expect(keysAdrift(null, page)).toBe(false);
    menu.remove();
    expect(inner.activeElement).toBe(inner.body);
    expect(frameBodyHeld(page)).toBe(true);
    expect(keysAdrift(null, page)).toBe(true);
    frame.remove();
  });
});

describe("pressing a notice's button", () => {
  const pressed = (target: Element) => {
    const event = new MouseEvent("mousedown", { bubbles: true, cancelable: true });
    Object.defineProperty(event, "target", { value: target });
    keepsWords(event as unknown as Parameters<typeof keepsWords>[0]);
    return event.defaultPrevented;
  };

  it("keeps the caret where it was", () => {
    const button = document.createElement("button");
    const inside = document.createElement("span");
    button.append(inside);
    expect(pressed(button)).toBe(true);
    expect(pressed(inside)).toBe(true);
  });

  it("leaves other presses alone, so the words of the line stay selectable", () => {
    expect(pressed(document.createElement("span"))).toBe(false);
  });
});

describe("a document's weight at the foot", () => {
  it("says nothing for words well under the ceiling", () => {
    expect(brimmingWeight("plain words", 512000)).toBeNull();
  });

  it("says nothing without a ceiling", () => {
    expect(brimmingWeight("x".repeat(100), 0)).toBeNull();
  });

  it("weighs bytes, not characters", () => {
    const body = "ñ".repeat(300000);
    expect(body.length).toBeLessThan(512000);
    expect(brimmingWeight(body, 512000)).toBe(600000);
  });

  it("says nothing for many characters that still weigh under the ceiling", () => {
    expect(brimmingWeight("a".repeat(200000), 512000)).toBeNull();
  });
});

describe("a notice drawn anywhere", () => {
  it("answers its buttons without taking the keys, and gives them back once pressed", async () => {
    const { renderHook } = await import("@testing-library/react");
    const { useNoticesKeepWords } = await import("../ui/wordsBack");
    vi.useFakeTimers();
    const told = vi.fn();
    window.addEventListener("tisty:words-back", told);
    const { unmount } = renderHook(() => useNoticesKeepWords());
    const notice = document.createElement("section");
    notice.setAttribute("role", "status");
    const button = document.createElement("button");
    notice.append(button);
    document.body.append(notice);
    const down = new MouseEvent("mousedown", { bubbles: true, cancelable: true });
    button.dispatchEvent(down);
    expect(down.defaultPrevented).toBe(true);
    button.click();
    vi.runAllTimers();
    expect(told).toHaveBeenCalledTimes(1);

    const dialog = document.createElement("div");
    dialog.setAttribute("role", "dialog");
    const inside = document.createElement("button");
    dialog.append(inside);
    notice.append(dialog);
    const kept = new MouseEvent("mousedown", { bubbles: true, cancelable: true });
    inside.dispatchEvent(kept);
    expect(kept.defaultPrevented).toBe(false);

    unmount();
    notice.remove();
    window.removeEventListener("tisty:words-back", told);
    vi.useRealTimers();
  });
});
