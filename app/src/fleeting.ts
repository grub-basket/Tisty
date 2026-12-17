import { useState, useSyncExternalStore } from "react";

// Held outside React's state, so a change draws again only what reads it, not the whole window.
export interface Fleeting<T> {
  get: () => T;
  set: (next: T | ((was: T) => T)) => void;
  subscribe: (change: () => void) => () => void;
}

export const fleeting = <T>(first: T): Fleeting<T> => {
  let now = first;
  const told = new Set<() => void>();
  return {
    get: () => now,
    set: (next) => {
      const value = typeof next === "function" ? (next as (was: T) => T)(now) : next;
      if (Object.is(value, now)) return;
      now = value;
      for (const one of told) one();
    },
    subscribe: (change) => {
      told.add(change);
      return () => {
        told.delete(change);
      };
    },
  };
};

export const useFleetingHeld = <T>(first: T): Fleeting<T> => useState(() => fleeting(first))[0];

export const useFleeting = <T>(one: Fleeting<T>): T => useSyncExternalStore(one.subscribe, one.get);

export const useFleetingOf = <T, U>(one: Fleeting<T>, pick: (now: T) => U): U =>
  useSyncExternalStore(one.subscribe, () => pick(one.get()));
