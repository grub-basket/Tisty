import { act, renderHook } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { useOwnedNotices } from "../ui/useOwnedNotices";

const setup = (initial: { looked: string | null; onScreen: string | null }) => {
  const tell = vi.fn();
  const onQuiet = vi.fn();
  const onLoss = vi.fn();
  const onScreen = { current: initial.onScreen };
  const view = renderHook(
    ({ looked }) => useOwnedNotices({ tell, onQuiet, onLoss, onScreen, looked }),
    { initialProps: { looked: initial.looked } },
  );
  return { ...view, tell, onQuiet, onLoss, onScreen };
};

describe("a notice a document raised", () => {
  it("is told as it comes and hushed when the shown file changes", () => {
    const { result, rerender, tell, onQuiet } = setup({ looked: "a.md", onScreen: "a.md" });
    act(() => result.current.onError("Could not read it"));
    expect(tell).toHaveBeenCalledWith("Could not read it");
    expect(onQuiet).not.toHaveBeenCalled();

    rerender({ looked: "b.md" });
    expect(onQuiet).toHaveBeenCalledTimes(1);
    expect(onQuiet).toHaveBeenCalledWith("Could not read it");
  });

  it("stays while the same file is shown", () => {
    const { result, rerender, onQuiet } = setup({ looked: "a.md", onScreen: "a.md" });
    act(() => result.current.onError("Could not read it"));
    rerender({ looked: "a.md" });
    expect(onQuiet).not.toHaveBeenCalled();
  });

  it("is hushed once, not again on later changes", () => {
    const { result, rerender, onQuiet } = setup({ looked: "a.md", onScreen: "a.md" });
    act(() => result.current.onError("Could not read it"));
    rerender({ looked: "b.md" });
    rerender({ looked: "c.md" });
    expect(onQuiet).toHaveBeenCalledTimes(1);
  });

  it("says a refusal plainly when it is not words already", () => {
    const { result, tell } = setup({ looked: "a.md", onScreen: "a.md" });
    act(() => result.current.onError({ code: "cannotRead", name: "x" }));
    expect(typeof tell.mock.calls[0][0]).toBe("string");
    expect(tell.mock.calls[0][0].length).toBeGreaterThan(0);
  });

  it("belongs to no document when none is on screen, so a change does not hush it", () => {
    const { result, rerender, onQuiet } = setup({ looked: null, onScreen: null });
    act(() => result.current.onError("Something"));
    rerender({ looked: "b.md" });
    expect(onQuiet).not.toHaveBeenCalled();
  });
});

describe("a notice about a save", () => {
  it("is a loss, and goes with that file's next good save", () => {
    const { result, tell, onLoss, onQuiet } = setup({ looked: "a.md", onScreen: "a.md" });
    act(() => result.current.onUnsaved("a.md", "Not saved"));
    expect(onLoss).toHaveBeenCalledWith("Not saved");
    expect(tell).not.toHaveBeenCalled();

    act(() => result.current.onSaved("b.md"));
    expect(onQuiet).not.toHaveBeenCalled();
    act(() => result.current.onSaved("a.md"));
    expect(onQuiet).toHaveBeenCalledWith("Not saved");
    act(() => result.current.onSaved("a.md"));
    expect(onQuiet).toHaveBeenCalledTimes(1);
  });

  it("falls back to the general notice where no loss line is given", () => {
    const tell = vi.fn();
    const { result } = renderHook(() =>
      useOwnedNotices({ tell, onScreen: { current: null }, looked: null }),
    );
    act(() => result.current.onUnsaved("a.md", "Not saved"));
    expect(tell).toHaveBeenCalledWith("Not saved");
  });

  it("stays while another document still fails with the same words", () => {
    const { result, rerender, onQuiet } = setup({ looked: "a.md", onScreen: "a.md" });
    act(() => result.current.onUnsaved("a.md", "Disk full"));
    act(() => result.current.onUnsaved("b.md", "Disk full"));
    act(() => result.current.onSaved("a.md"));
    expect(onQuiet).not.toHaveBeenCalled();
    act(() => result.current.onError("Disk full"));
    rerender({ looked: "c.md" });
    expect(onQuiet).not.toHaveBeenCalled();
    act(() => result.current.onSaved("b.md"));
    expect(onQuiet).toHaveBeenCalledWith("Disk full");
  });

  it("is not hushed by a save that had nothing to hush", () => {
    const { result, onQuiet } = setup({ looked: "a.md", onScreen: "a.md" });
    act(() => result.current.onSaved("a.md"));
    expect(onQuiet).not.toHaveBeenCalled();
  });
});
