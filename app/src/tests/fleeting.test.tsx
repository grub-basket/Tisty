import { act, render } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { type Fleeting, fleeting, useFleeting, useFleetingHeld, useFleetingOf } from "../fleeting";

const Whole = ({ store }: { store: Fleeting<number> }) => <p>{useFleeting(store)}</p>;

const Odd = ({
  store,
  drawn,
}: {
  store: Fleeting<{ id: string; noise: number }>;
  drawn: (odd: boolean) => void;
}) => {
  const odd = useFleetingOf(store, (now) => now.id === "b");
  drawn(odd);
  return <p>{String(odd)}</p>;
};

const Holder = ({ seen }: { seen: unknown[] }) => {
  seen.push(useFleetingHeld(0));
  return null;
};

describe("a fleeting store", () => {
  it("takes a value or an updater, and tells its readers", () => {
    const store = fleeting(1);
    const told = vi.fn();
    store.subscribe(told);

    store.set(5);
    store.set((was) => was + 1);

    expect(store.get()).toBe(6);
    expect(told).toHaveBeenCalledTimes(2);
  });

  it("does not tell anyone when the value is the same", () => {
    const same = { a: 1 };
    const store = fleeting(same);
    const told = vi.fn();
    store.subscribe(told);

    store.set(same);
    store.set((was) => was);

    expect(told).not.toHaveBeenCalled();
  });

  it("stops telling a reader that left", () => {
    const store = fleeting(0);
    const told = vi.fn();
    const leave = store.subscribe(told);
    leave();

    store.set(1);

    expect(told).not.toHaveBeenCalled();
  });

  it("draws a reader of the whole value on every change", () => {
    const store = fleeting(0);
    const { container } = render(<Whole store={store} />);

    act(() => store.set(3));

    expect(container.textContent).toBe("3");
  });

  it("draws a reader of one part only when that part changes", () => {
    const store = fleeting({ id: "a", noise: 0 });
    const drawn = vi.fn();
    const { container } = render(<Odd store={store} drawn={drawn} />);
    drawn.mockClear();

    act(() => store.set((was) => ({ ...was, noise: 1 })));
    expect(drawn).not.toHaveBeenCalled();

    act(() => store.set((was) => ({ ...was, id: "b" })));
    expect(drawn).toHaveBeenCalledWith(true);
    expect(container.textContent).toBe("true");
  });

  it("keeps the same store for the life of the component that holds it", () => {
    const seen: unknown[] = [];
    const { rerender } = render(<Holder seen={seen} />);
    rerender(<Holder seen={seen} />);

    expect(seen[0]).toBe(seen[1]);
  });
});
