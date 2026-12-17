import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { asideWords, letAsideGo, setAside } from "../keptAside";
import { t } from "../locales";
import { BACKING_OFF } from "../pacing";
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

const TECHNICAL = { code: "io", name: "Operation not permitted (os error 1)" };
const SAVED = { fresh: null, woven: null };

const hands = () => ({
  shaped: { current: "words" },
  typed: { current: 0 },
  lastRead: { current: new Map() },
  onScreen: { current: "a.md" as string | null },
  held: { current: { id: "a.md", body: "words" } as { id: string; body: string } | null },
  pageRead: { current: 0 },
  missed: { current: false },
  setClashed: vi.fn(),
  onKept: vi.fn(),
  onError: vi.fn(),
  onSent: vi.fn(),
  onWoven: vi.fn(),
  onUnsaved: vi.fn(),
  onSaved: vi.fn(),
});

const passed = (ms: number) =>
  act(async () => {
    await vi.advanceTimersByTimeAsync(ms);
  });

beforeEach(() => {
  vi.useFakeTimers();
  weaving.saved.mockReset();
  letAsideGo("a.md");
});

afterEach(() => {
  vi.useRealTimers();
});

describe("a save refused with an error nobody can read", () => {
  it("is told as not saved yet, without the technical words", async () => {
    weaving.saved.mockRejectedValue(TECHNICAL);
    const given = hands();
    const { result } = renderHook(() => useKeeping(given as never));

    await act(async () => {
      await result.current.keep("a.md", "words");
    });

    expect(given.onUnsaved).toHaveBeenCalledTimes(1);
    const said = given.onUnsaved.mock.calls[0][1] as string;
    expect(said).toBe(t("saveNotYet"));
    expect(said).not.toContain("os error");
    expect(said).not.toContain("internal");
  });

  it("is told the same way when the core only says internal", async () => {
    weaving.saved.mockRejectedValue({ code: "internal", name: "boom" });
    const given = hands();
    const { result } = renderHook(() => useKeeping(given as never));

    await act(async () => {
      await result.current.keep("a.md", "words");
    });

    expect(given.onUnsaved).toHaveBeenCalledWith("a.md", t("saveNotYet"));
  });

  it("keeps its own words when the refusal is one people can read", async () => {
    weaving.saved.mockRejectedValue({ code: "documentTooLong" });
    const given = hands();
    const { result } = renderHook(() => useKeeping(given as never));

    await act(async () => {
      await result.current.keep("a.md", "words");
    });

    expect(given.onUnsaved).toHaveBeenCalledTimes(1);
    expect(given.onUnsaved.mock.calls[0][1]).not.toBe(t("saveNotYet"));
    expect(given.onUnsaved.mock.calls[0][1]).not.toBe("");
  });
});

describe("a save that failed and nobody types again", () => {
  it("is tried again by itself after the first wait and takes the notice down when it lands", async () => {
    weaving.saved.mockRejectedValueOnce(TECHNICAL).mockResolvedValue(SAVED);
    const given = hands();
    const { result } = renderHook(() => useKeeping(given as never));

    await act(async () => {
      await result.current.keep("a.md", "words");
    });
    expect(weaving.saved).toHaveBeenCalledTimes(1);
    expect(given.onSaved).not.toHaveBeenCalled();

    await passed(BACKING_OFF[0] - 1);
    expect(weaving.saved).toHaveBeenCalledTimes(1);
    await passed(1);

    expect(weaving.saved).toHaveBeenCalledTimes(2);
    expect(given.onSaved).toHaveBeenCalledTimes(1);
    expect(given.onSaved).toHaveBeenCalledWith("a.md");
    expect(given.onUnsaved).toHaveBeenCalledTimes(1);
  });

  it("keeps trying at each longer wait and tells the failure only once", async () => {
    weaving.saved.mockRejectedValue(TECHNICAL);
    const given = hands();
    const { result } = renderHook(() => useKeeping(given as never));

    await act(async () => {
      await result.current.keep("a.md", "words");
    });
    await passed(BACKING_OFF[0]);
    expect(weaving.saved).toHaveBeenCalledTimes(2);
    await passed(BACKING_OFF[1] - 1);
    expect(weaving.saved).toHaveBeenCalledTimes(2);
    await passed(1);
    expect(weaving.saved).toHaveBeenCalledTimes(3);
    await passed(BACKING_OFF[2]);
    expect(weaving.saved).toHaveBeenCalledTimes(4);

    expect(given.onUnsaved).toHaveBeenCalledTimes(1);
    expect(given.onError).not.toHaveBeenCalled();
    expect(given.onSaved).not.toHaveBeenCalled();
  });

  it("is not tried again when it was refused for good", async () => {
    weaving.saved.mockRejectedValue({ code: "documentTooLong" });
    const given = hands();
    const { result } = renderHook(() => useKeeping(given as never));

    await act(async () => {
      await result.current.keep("a.md", "words");
    });
    await passed(BACKING_OFF.reduce((all, one) => all + one, 0));

    expect(weaving.saved).toHaveBeenCalledTimes(1);
    expect(given.onUnsaved).toHaveBeenCalledTimes(1);
  });
});

describe("words set aside while the document is on screen", () => {
  const refusedThen = async (after: () => Promise<unknown>, given = hands()) => {
    weaving.saved.mockRejectedValueOnce({ code: "documentTooLong" }).mockResolvedValue(SAVED);
    const { result } = renderHook(() => useKeeping(given as never));
    await act(async () => {
      await result.current.keep("a.md", "too many words").catch(() => {});
    });
    setAside("a.md", "too many words");
    await after();
    return { result, given };
  };

  it("are let go when a later save of the same page lands", async () => {
    const given = hands();
    const { result } = await refusedThen(async () => {}, given);
    expect(asideWords("a.md")).toBe("too many words");

    await act(async () => {
      await result.current.keep("a.md", "fewer words");
    });

    expect(asideWords("a.md")).toBeUndefined();
  });

  it("are let go when the page is told to be back to what is on disk", async () => {
    const { result } = await refusedThen(async () => {});
    expect(asideWords("a.md")).toBe("too many words");

    act(() => {
      result.current.caughtUp("a.md");
    });

    expect(asideWords("a.md")).toBeUndefined();
  });

  it("stay when the page was read from disk again in between", async () => {
    const given = hands();
    const { result } = await refusedThen(async () => {}, given);
    given.pageRead.current += 1;

    await act(async () => {
      await result.current.keep("a.md", "fewer words");
    });
    act(() => {
      result.current.caughtUp("a.md");
    });

    expect(asideWords("a.md")).toBe("too many words");
  });
});
