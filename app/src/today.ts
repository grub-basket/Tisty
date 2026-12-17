import { useSyncExternalStore } from "react";

const MINUTE = 60_000;

const minuteOf = (at: number) => at - (at % MINUTE);
const keyOf = (at: Date) => `${at.getFullYear()}-${at.getMonth() + 1}-${at.getDate()}`;

const told = new Set<() => void>();
let seen = 0;
let waking = 0;

const look = () => {
  const now = minuteOf(Date.now());
  if (now !== seen) {
    seen = now;
    for (const one of [...told]) one();
  }
  arm();
};

const arm = () => {
  window.clearTimeout(waking);
  waking = window.setTimeout(look, MINUTE - (Date.now() % MINUTE) + 50);
};

const subscribe = (change: () => void) => {
  if (!told.size) {
    seen = minuteOf(Date.now());
    arm();
    window.addEventListener("focus", look);
    document.addEventListener("visibilitychange", look);
  }
  told.add(change);
  return () => {
    told.delete(change);
    if (told.size) return;
    window.clearTimeout(waking);
    window.removeEventListener("focus", look);
    document.removeEventListener("visibilitychange", look);
  };
};

let held = new Date(0);
const dateAt = (at: number): Date => {
  if (held.getTime() !== at) held = new Date(at);
  return held;
};

// Memoized drawing never reads the clock by itself, so what words a time against now is handed this.
export const useMinute = (): Date =>
  dateAt(useSyncExternalStore(subscribe, () => minuteOf(Date.now())));

export const useToday = (): string => useSyncExternalStore(subscribe, () => keyOf(new Date()));

export const onDayTurn = (then: () => void): (() => void) => {
  let day = keyOf(new Date());
  return subscribe(() => {
    const now = keyOf(new Date());
    if (now === day) return;
    day = now;
    then();
  });
};

export const noonOf = (day: string): Date => {
  const [year, month, date] = day.split("-").map(Number);
  return new Date(year, month - 1, date, 12);
};

let noon = { day: "", at: new Date(0) };
const noonHeld = (day: string): Date => {
  if (noon.day !== day) noon = { day, at: noonOf(day) };
  return noon.at;
};

export const useNoon = (): Date => noonHeld(useToday());
