import { act, fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import { t } from "../locales";
import { Title } from "../ui/Detail";

const task = (title: string, id = "t1") => ({ id, title }) as unknown as Task;

const field = () => screen.getByLabelText(t("fieldTitle")) as HTMLTextAreaElement;

const focused = () => {
  const one = field();
  act(() => one.focus());
  expect(document.activeElement).toBe(one);
  return one;
};

describe("the title of a task renamed from outside", () => {
  it("keeps what the person is typing while the field has the focus", () => {
    const { rerender } = render(<Title task={task("Llamar")} onRename={vi.fn()} />);
    const one = focused();
    fireEvent.change(one, { target: { value: "Llamar a Ana" } });
    rerender(<Title task={task("Llamar al banco")} onRename={vi.fn()} />);
    expect(field().value).toBe("Llamar a Ana");
  });

  it("renames to what was typed when the field lets go", () => {
    const onRename = vi.fn();
    const { rerender } = render(<Title task={task("Llamar")} onRename={onRename} />);
    const one = focused();
    fireEvent.change(one, { target: { value: "Llamar a Ana" } });
    rerender(<Title task={task("Llamar al banco")} onRename={onRename} />);
    act(() => one.blur());
    expect(onRename).toHaveBeenCalledWith("Llamar a Ana");
  });

  it("takes the new name, and sends no old one back, when the person typed nothing", () => {
    const onRename = vi.fn();
    const { rerender } = render(<Title task={task("Llamar")} onRename={onRename} />);
    const one = focused();
    rerender(<Title task={task("Llamar al banco")} onRename={onRename} />);
    act(() => one.blur());
    expect(onRename).not.toHaveBeenCalled();
    expect(field().value).toBe("Llamar al banco");
  });

  it("takes the new name at once when the field has no focus", () => {
    const { rerender } = render(<Title task={task("Llamar")} onRename={vi.fn()} />);
    rerender(<Title task={task("Llamar al banco")} onRename={vi.fn()} />);
    expect(field().value).toBe("Llamar al banco");
  });

  it("shows the other task's title when another task opens, focus or not", () => {
    const { rerender } = render(<Title task={task("Llamar")} onRename={vi.fn()} />);
    const one = focused();
    fireEvent.change(one, { target: { value: "Llamar a Ana" } });
    rerender(<Title task={task("Pagar", "t2")} onRename={vi.fn()} />);
    expect(field().value).toBe("Pagar");
  });

  it("renames back to the old name when the person types it again", () => {
    const onRename = vi.fn();
    const { rerender } = render(<Title task={task("Llamar")} onRename={onRename} />);
    const one = focused();
    rerender(<Title task={task("Llamar al banco")} onRename={onRename} />);
    fireEvent.change(one, { target: { value: "" } });
    fireEvent.change(one, { target: { value: "Llamar" } });
    act(() => one.blur());
    expect(onRename).toHaveBeenCalledWith("Llamar");
  });

  it("holds what is typed in another task opened while the field kept the focus", () => {
    const { rerender } = render(<Title task={task("Llamar")} onRename={vi.fn()} />);
    const one = focused();
    rerender(<Title task={task("Pagar", "t2")} onRename={vi.fn()} />);
    fireEvent.change(one, { target: { value: "Pagar la luz" } });
    rerender(<Title task={task("Pagar el agua", "t2")} onRename={vi.fn()} />);
    expect(field().value).toBe("Pagar la luz");
  });

  it("takes the new name when the window lost the focus, as its blur already settled the field", () => {
    const { rerender } = render(<Title task={task("Llamar")} onRename={vi.fn()} />);
    focused();
    const away = vi.spyOn(document, "hasFocus").mockReturnValue(false);
    rerender(<Title task={task("Llamar al banco")} onRename={vi.fn()} />);
    away.mockRestore();
    expect(field().value).toBe("Llamar al banco");
  });

  it("goes back to the newest name on Escape", () => {
    const onRename = vi.fn();
    const { rerender } = render(<Title task={task("Llamar")} onRename={onRename} />);
    const one = focused();
    fireEvent.change(one, { target: { value: "Llamar a Ana" } });
    rerender(<Title task={task("Llamar al banco")} onRename={onRename} />);
    fireEvent.keyDown(one, { key: "Escape" });
    expect(onRename).not.toHaveBeenCalled();
    expect(field().value).toBe("Llamar al banco");
  });
});

describe("a line break pasted into the title of a task", () => {
  it("becomes a space, so the title stays one line", () => {
    render(<Title task={task("Llamar")} onRename={vi.fn()} />);
    const one = focused();
    fireEvent.change(one, { target: { value: "Llamar\r\na Ana\nhoy" } });
    expect(field().value).toBe("Llamar a Ana hoy");
  });

  it("never reaches the rename", () => {
    const onRename = vi.fn();
    render(<Title task={task("Llamar")} onRename={onRename} />);
    const one = focused();
    fireEvent.change(one, { target: { value: "Llamar\n\na Ana\n" } });
    act(() => one.blur());
    expect(onRename).toHaveBeenCalledWith("Llamar a Ana");
  });
});
