import { act, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { noonOf, onDayTurn, useMinute, useToday } from "../today";

afterEach(() => {
  vi.setSystemTime(new Date(2026, 5, 10, 9, 0, 0));
});

const Reader = () => <p>{useToday()}</p>;

const Minute = ({ seen }: { seen: Date[] }) => {
  const at = useMinute();
  seen.push(at);
  return <p>{at.getMinutes()}</p>;
};

const nearMidnight = () => vi.setSystemTime(new Date(2026, 5, 10, 23, 59, 50));

describe("the day key", () => {
  it("turns at local midnight and tells whoever listens", () => {
    nearMidnight();
    const turned = vi.fn();
    const stop = onDayTurn(turned);

    act(() => {
      vi.advanceTimersByTime(5_000);
    });
    expect(turned).not.toHaveBeenCalled();

    act(() => {
      vi.advanceTimersByTime(8_000);
    });
    expect(turned).toHaveBeenCalledTimes(1);
    stop();
  });

  it("draws a reader again with the new day", () => {
    nearMidnight();
    const { container } = render(<Reader />);
    expect(container.textContent).toBe("2026-6-10");

    act(() => {
      vi.advanceTimersByTime(20_000);
    });

    expect(container.textContent).toBe("2026-6-11");
  });

  it("notices the day on focus when the timer slept through it", () => {
    const turned = vi.fn();
    const stop = onDayTurn(turned);

    vi.setSystemTime(new Date(2026, 5, 12, 8, 0, 0));
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });

    expect(turned).toHaveBeenCalledTimes(1);
    stop();
  });

  it("stops listening once the last listener leaves", () => {
    const turned = vi.fn();
    onDayTurn(turned)();

    vi.setSystemTime(new Date(2026, 5, 12, 8, 0, 0));
    window.dispatchEvent(new Event("focus"));
    act(() => {
      vi.advanceTimersByTime(86_400_000);
    });

    expect(turned).not.toHaveBeenCalled();
  });

  it("gives back noon of the day it was given", () => {
    const at = noonOf("2026-6-11");

    expect([at.getFullYear(), at.getMonth(), at.getDate(), at.getHours()]).toEqual([
      2026, 5, 11, 12,
    ]);
  });
});

describe("the shared minute", () => {
  it("draws a reader again when a minute passes, not within it", () => {
    vi.setSystemTime(new Date(2026, 5, 10, 9, 0, 30));
    const seen: Date[] = [];
    const { container } = render(<Minute seen={seen} />);
    expect(container.textContent).toBe("0");

    act(() => {
      vi.advanceTimersByTime(20_000);
    });
    expect(container.textContent).toBe("0");
    expect(new Set(seen).size).toBe(1);

    act(() => {
      vi.advanceTimersByTime(40_000);
    });
    expect(container.textContent).toBe("1");
    expect(new Set(seen).size).toBe(2);
  });

  it("does not tell a day listener about a mere minute", () => {
    vi.setSystemTime(new Date(2026, 5, 10, 9, 0, 30));
    const turned = vi.fn();
    const stop = onDayTurn(turned);

    act(() => {
      vi.advanceTimersByTime(180_000);
    });
    expect(turned).not.toHaveBeenCalled();

    vi.setSystemTime(new Date(2026, 5, 11, 0, 0, 10));
    act(() => {
      vi.advanceTimersByTime(60_000);
    });
    expect(turned).toHaveBeenCalledTimes(1);
    stop();
  });

  it("leaves no timer armed once the last subscriber is gone", () => {
    const before = vi.getTimerCount();
    const one = render(<Reader />);
    const two = render(<Minute seen={[]} />);
    expect(vi.getTimerCount()).toBe(before + 1);

    one.unmount();
    expect(vi.getTimerCount()).toBe(before + 1);
    two.unmount();
    expect(vi.getTimerCount()).toBe(before);
  });
});
