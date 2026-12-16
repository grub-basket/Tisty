import { useEffect } from "react";
import { fold } from "../breadth";
import { focusTo } from "../focusing";
import { letterOf, modKey, shortcut } from "./macKeys";

export const FINDER = "side-finder";
export const FIND_KEY = shortcut("K");

export function useFindKey(shown: boolean, onFind: () => void) {
  useEffect(() => {
    if (!shown) return;
    const pressed = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.repeat || event.altKey || event.shiftKey) return;
      if (!modKey(event) || letterOf(event) !== "k") return;
      if (covered()) return;
      event.preventDefault();
      onFind();
    };
    window.addEventListener("keydown", pressed);
    return () => window.removeEventListener("keydown", pressed);
  }, [shown, onFind]);
}

export const covered = (): boolean => document.querySelector('[aria-modal="true"]') !== null;

export const focusFinder = () => document.getElementById(FINDER)?.focus();

// A folded or hidden sidebar has no finder to reach, so it unfolds and comes back first.
export const findNow = (folded: boolean) => {
  focusTo(false);
  if (folded) fold(false);
  requestAnimationFrame(focusFinder);
};
