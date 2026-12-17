import { describe, expect, it } from "vitest";
import type { Task } from "../bridge";
import { civilOf, weighed, whenOf } from "../when";

type Spec = NonNullable<Task["date"]>;

const spec = (at: string, has_time: boolean): Spec => ({
  at,
  tz: "America/Santiago",
  floating: !has_time,
  has_time,
});

const NOW = new Date(2026, 5, 15, 12, 0);

describe("civilOf", () => {
  it("keeps the calendar day of a date without a time whatever its offset says", () => {
    const at = civilOf(spec("2026-03-05T23:30:00-04:00", false));
    expect([at.getFullYear(), at.getMonth(), at.getDate()]).toEqual([2026, 2, 5]);
    expect([at.getHours(), at.getMinutes()]).toEqual([0, 0]);
  });

  it("reads a date with a time as the instant it is", () => {
    const at = civilOf(spec("2026-03-05T10:15:00.000Z", true));
    expect(at.toISOString()).toBe("2026-03-05T10:15:00.000Z");
  });
});

describe("whenOf", () => {
  it("says only the hour for today", () => {
    expect(whenOf("es", spec(new Date(2026, 5, 15, 9, 5).toISOString(), true), NOW)).toBe("09:05");
  });

  it("says the day alone for today without an hour", () => {
    expect(whenOf("es", spec("2026-06-15T00:00:00", false), NOW)).toBe("Hoy");
  });

  it("says yesterday with its hour", () => {
    expect(whenOf("es", spec(new Date(2026, 5, 14, 18, 0).toISOString(), true), NOW)).toBe(
      "Ayer, 18:00",
    );
  });

  it("says a short day further away", () => {
    expect(whenOf("es", spec("2026-06-18T00:00:00", false), NOW)).toMatch(/^Jue\.? 18$/i);
    expect(whenOf("es", spec("2026-07-20T00:00:00", false), NOW)).toMatch(/^20 jul/i);
  });
});

describe("weighed", () => {
  it("steps through the units with at most one decimal", () => {
    expect(weighed("es", 999)).toBe("999 B");
    expect(weighed("es", 1000)).toBe("1 kB");
    expect(weighed("es", 420_000)).toBe("420 kB");
    expect(weighed("es", 2_400_000)).toBe("2,4 MB");
    expect(weighed("es", 3_000_000_000)).toBe("3 GB");
  });

  it("stops at gigabytes", () => {
    expect(weighed("es", 5_000_000_000_000)).toBe("5000 GB");
  });
});
