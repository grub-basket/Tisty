import { act, renderHook } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { t } from "../locales";
import { useKeeping } from "../ui/useKeeping";

const weaving = vi.hoisted(() => ({
  saved: vi.fn<() => Promise<{ fresh: null; woven: null }>>(),
}));

vi.mock("../weaving", async (original) => ({
  ...(await original<typeof import("../weaving")>()),
  savedOnce: weaving.saved,
}));

vi.mock("../core", async (original) => ({
  ...(await original<typeof import("../core")>()),
  noteTrouble: () => Promise.resolve(),
  docOpened: () => Promise.resolve(),
}));

type Told = { onUnsaved?: ReturnType<typeof vi.fn>; onSaved?: ReturnType<typeof vi.fn> };

const hands = (more: Told = {}): Told & Record<string, unknown> => ({
  shaped: { current: "words" },
  typed: { current: 0 },
  lastRead: { current: new Map() },
  onScreen: { current: "a.md" as string | null },
  held: { current: null },
  missed: { current: false },
  setClashed: vi.fn(),
  onKept: vi.fn(),
  onError: vi.fn(),
  onSent: vi.fn(),
  onWoven: vi.fn(),
  ...more,
});

beforeEach(() => {
  weaving.saved.mockReset();
});

describe("a save that fails with an ordinary error", () => {
  it("is told as unsaved for that document, not as a general error", async () => {
    weaving.saved.mockRejectedValue({ code: "cannotWrite" });
    const given = hands({ onUnsaved: vi.fn(), onSaved: vi.fn() });
    const { result } = renderHook(() => useKeeping(given as never));

    await act(async () => {
      await result.current.keep("a.md", "words");
    });

    expect(given.onUnsaved).toHaveBeenCalledTimes(1);
    expect(given.onUnsaved).toHaveBeenCalledWith("a.md", expect.any(String));
    expect(given.onUnsaved?.mock.calls[0][1]).not.toBe("");
    expect(given.onError).not.toHaveBeenCalled();
    expect(given.onSaved).not.toHaveBeenCalled();
  });

  it("falls back to the general error where nobody listens for unsaved ones", async () => {
    weaving.saved.mockRejectedValue({ code: "cannotWrite" });
    const given = hands();
    const { result } = renderHook(() => useKeeping(given as never));

    await act(async () => {
      await result.current.keep("a.md", "words");
    });

    expect(given.onError).toHaveBeenCalledTimes(1);
  });

  it("tells the next good save of that document", async () => {
    weaving.saved
      .mockRejectedValueOnce({ code: "cannotWrite" })
      .mockResolvedValueOnce({ fresh: null, woven: null });
    const given = hands({ onUnsaved: vi.fn(), onSaved: vi.fn() });
    const { result } = renderHook(() => useKeeping(given as never));

    await act(async () => {
      await result.current.keep("a.md", "words");
    });
    await act(async () => {
      await result.current.keep("a.md", "words again");
    });

    expect(given.onSaved).toHaveBeenCalledTimes(1);
    expect(given.onSaved).toHaveBeenCalledWith("a.md");
  });
});

describe("a save whose turn was lost twice", () => {
  it("is told as unsaved with its own words", async () => {
    weaving.saved.mockRejectedValue({ code: "saveLate", name: "a.md" });
    const given = hands({ onUnsaved: vi.fn(), onSaved: vi.fn() });
    const { result } = renderHook(() => useKeeping(given as never));

    await act(async () => {
      await result.current.keep("a.md", "words");
    });
    await act(async () => {
      await result.current.keep("a.md", "words");
    });

    expect(given.onUnsaved).toHaveBeenCalledWith("a.md", t("saveTurnLost"));
    expect(given.onError).not.toHaveBeenCalled();
  });
});
