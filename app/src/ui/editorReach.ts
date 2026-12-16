import { type RefObject, useEffect } from "react";
import type { Design } from "tisty-editor/read";
import type { Choice } from "./Menu";

export type PageReach = {
  readonly formattable: boolean;
  readonly limited: boolean;
  readonly format: (open: string, close: string) => void;
  readonly undo: () => void;
  readonly redo: () => void;
  readonly text?: () => string;
  readonly formats: () => Choice[];
  readonly inserts: () => Choice[];
};

type Switch = { readonly on: boolean; readonly set: (on: boolean) => void };

export type DocReach = {
  readonly id?: string;
  readonly history?: () => void;
  readonly design?: { readonly now: Design; readonly set: (one: Design) => void };
  readonly sheets?: Switch;
  readonly landscape?: Switch;
  readonly widens?: boolean;
};

type Sheeted = { readonly room: () => Element | null; readonly reach: () => PageReach | null };

const sheets: Sheeted[] = [];
let touched: Sheeted | null = null;
let doc: (() => DocReach | null) | null = null;

const shownOn = (room: Element | null): boolean =>
  Boolean(room?.isConnected) &&
  (typeof (room as HTMLElement | null)?.checkVisibility !== "function" ||
    (room as HTMLElement).checkVisibility());

export const pageReach = (): PageReach | null => {
  const live = sheets.filter((one) => shownOn(one.room()));
  const active = document.activeElement;
  // A document just opened has no sheet touched yet; when it is the only one shown, it is the one meant.
  const sheet =
    live.find((one) => active && one.room()?.contains(active)) ??
    (touched && live.includes(touched) ? touched : undefined) ??
    (live.length === 1 ? live[0] : undefined);
  return sheet?.reach() ?? null;
};

export const docReach = (): DocReach | null => doc?.() ?? null;

export const useSheetReach = (
  frame: RefObject<Window | null>,
  reach: RefObject<() => PageReach | null>,
) => {
  // biome-ignore lint/correctness/useExhaustiveDependencies: the refs are read when asked, never at mount
  useEffect(() => {
    // The frame is drawn anew for another document, so it is looked up whenever asked, not held.
    const room = () => frame.current?.frameElement ?? null;
    const one: Sheeted = { room, reach: () => reach.current?.() ?? null };
    sheets.push(one);
    // The window loses its own focus when its frame takes it, and then the frame is the element holding it.
    const left = () => {
      const room = one.room();
      if (room && document.activeElement === room) touched = one;
    };
    window.addEventListener("blur", left);
    return () => {
      window.removeEventListener("blur", left);
      sheets.splice(sheets.indexOf(one), 1);
      if (touched === one) touched = null;
    };
  }, []);
};

export const useDocReach = (reach: RefObject<() => DocReach | null>) => {
  // biome-ignore lint/correctness/useExhaustiveDependencies: the ref is read when asked, never at mount
  useEffect(() => {
    const asked = () => reach.current?.() ?? null;
    doc = asked;
    return () => {
      if (doc === asked) doc = null;
    };
  }, []);
};
