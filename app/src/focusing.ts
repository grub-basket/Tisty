import { useSyncExternalStore } from "react";
import { stored, useStored } from "./stored";

export type FocusWays = {
  readonly count: boolean;
  readonly dim: boolean;
  readonly typewriter: boolean;
  readonly full: boolean;
};

export type FocusWay = keyof FocusWays;

export const FOCUS_WAYS: readonly FocusWay[] = ["count", "dim", "typewriter", "full"];

export const FOCUS_ASKED = "tisty:focus";

const ways = stored<FocusWays>("tisty.focus", (said) => ({
  count: said.count !== false,
  dim: said.dim === true,
  typewriter: said.typewriter === true,
  full: said.full === true,
}));

export const focusWays = ways.current;

export const useFocusWays = () => useStored(ways);

export const focusWay = (way: FocusWay, on: boolean) => ways.put({ ...ways.current(), [way]: on });

// The mode is the window's and never kept, so a window opened again always shows its sidebar.
let on = false;
const heard = new Set<() => void>();

const hear = (change: () => void) => {
  heard.add(change);
  return () => heard.delete(change);
};

export const focused = (): boolean => on;

// Only a window showing a page it can focus listens for the ask, so the palette offers it only then.
let offered = false;

export const focusOffered = (): boolean => offered;

export const focusOffer = (able: boolean) => {
  offered = able;
};

export const focusTo = (next: boolean) => {
  if (on === next) return;
  on = next;
  for (const one of heard) one();
};

export const useFocused = (): boolean => useSyncExternalStore(hear, focused);

let whole = false;

export const filledTo = (next: boolean) => {
  if (whole === next) return;
  whole = next;
  for (const one of heard) one();
};

export const useFilled = (): boolean => useSyncExternalStore(hear, () => whole);
