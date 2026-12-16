import { act, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import { fill } from "../locales";
import Cheer from "../ui/Cheer";

const task = { id: "01T", title: "Mudanza", status: "done" } as Task;
const names = ["Reservar", "Empacar", "Avisar", "Cajas", "Llaves"];

const shown = (letGo?: readonly string[]) => {
  const onDismiss = vi.fn();
  render(<Cheer task={{ ...task, letGo }} onUndo={() => {}} onDismiss={onDismiss} />);
  return onDismiss;
};

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

describe("what a closed task says it let go", () => {
  it("names two parts it let go, on one line", () => {
    shown(names.slice(0, 2));
    expect(screen.getByText(fill("cheerLetGo", "Reservar, Empacar"))).toBeTruthy();
  });

  it("names three and counts the rest", () => {
    shown(names);
    const more = fill("cheerLetGoMore", "Reservar, Empacar, Avisar", "2");
    expect(more).toContain("2");
    expect(screen.getByText(fill("cheerLetGo", more))).toBeTruthy();
    expect(screen.queryByText(/Cajas/)).toBeNull();
  });

  it("offers to reopen the parts too, only when some were let go", () => {
    const { unmount } = render(
      <Cheer task={{ ...task, letGo: ["Reservar"] }} onUndo={() => {}} onDismiss={() => {}} />,
    );
    expect(screen.getByLabelText(fill("cheerUndoWithParts", "Mudanza"))).toBeTruthy();
    unmount();

    render(<Cheer task={task} onUndo={() => {}} onDismiss={() => {}} />);
    expect(screen.getByLabelText(fill("cheerUndoWhich", "Mudanza"))).toBeTruthy();
    expect(screen.queryByLabelText(fill("cheerUndoWithParts", "Mudanza"))).toBeNull();
  });

  it("an empty list is the same as none", () => {
    shown([]);
    expect(screen.getByLabelText(fill("cheerUndoWhich", "Mudanza"))).toBeTruthy();
  });
});

describe("how long it stays", () => {
  it("lingers 5 seconds when it let nothing go", () => {
    const dismissed = shown();
    act(() => vi.advanceTimersByTime(4999));
    expect(dismissed).not.toHaveBeenCalled();
    act(() => vi.advanceTimersByTime(1));
    expect(dismissed).toHaveBeenCalledTimes(1);
  });

  it("lingers 10 seconds when it let parts go", () => {
    const dismissed = shown(["Reservar"]);
    act(() => vi.advanceTimersByTime(5000));
    expect(dismissed).not.toHaveBeenCalled();
    act(() => vi.advanceTimersByTime(4999));
    expect(dismissed).not.toHaveBeenCalled();
    act(() => vi.advanceTimersByTime(1));
    expect(dismissed).toHaveBeenCalledTimes(1);
  });
});
