import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";
import { platform } from "tisty-platform";
import { stepText } from "../textSize";
import { letterOf, modKey } from "./macKeys";

export const WHOLE_ASKED = "tisty:whole";

export const ALL_ASKED = "tisty:all";

export const KEEP_NOW = "tisty:keep-now";

// Counts a sheet reads as asks: Ctrl+E opens or leaves the whole document, Ctrl+A chooses every word.
// A document also hears Ctrl+S, as in every editor: what is written is kept at once, not when the keys rest.
export function useWholeKeys(shown: boolean, wholeable: boolean, keepable = false) {
  const [wholeAsked, setWholeAsked] = useState(0);
  const [allAsked, setAllAsked] = useState(0);
  useEffect(() => {
    if (!shown) return;
    // The page hears every Ctrl key the block left alone, so the keys work from inside a block too.
    const pressed = (event: KeyboardEvent) => {
      if (!modKey(event) || event.shiftKey || event.altKey) return;
      const key = letterOf(event);
      // A field of the window's own, the search or a title, keeps its keys.
      const field = (event.target as Element | null)?.closest?.(
        "input, textarea, [contenteditable]",
      );
      if (event.repeat || field) {
        if (platform.keys.hushedInFields.includes(key)) event.preventDefault();
        return;
      }
      if (key === "s" && keepable) {
        event.preventDefault();
        window.dispatchEvent(new CustomEvent(KEEP_NOW));
      }
      if (key === "e" && wholeable) {
        event.preventDefault();
        setWholeAsked((many) => many + 1);
      }
      // A page just opened has the window's focus, not its own, so select-all is handed to it;
      // the page's own keys come back aimed at the window itself, which is no element.
      if (key === "a" && event.target instanceof Node) {
        event.preventDefault();
        setAllAsked((many) => many + 1);
      }
    };
    const asked = () => {
      if (wholeable) setWholeAsked((many) => many + 1);
    };
    const allHanded = () => setAllAsked((many) => many + 1);
    window.addEventListener("keydown", pressed);
    window.addEventListener(WHOLE_ASKED, asked);
    window.addEventListener(ALL_ASKED, allHanded);
    // On a Mac the menu holds the keys, so the switch arrives as its item.
    let drop: (() => void) | undefined;
    let gone = false;
    listen("whole", asked)
      .then((off) => {
        if (gone) off();
        else drop = off;
      })
      .catch(() => undefined);
    return () => {
      gone = true;
      drop?.();
      window.removeEventListener("keydown", pressed);
      window.removeEventListener(WHOLE_ASKED, asked);
      window.removeEventListener(ALL_ASKED, allHanded);
    };
  }, [shown, wholeable, keepable]);
  return { wholeAsked, allAsked };
}

// Long enough to be read after Ctrl+S, short enough not to stand for the page's state.
const KEPT_SAID_MS = 1500;

// True for a moment once Ctrl+S has kept the document, so its foot can say so.
export function useKeptNow(flush: () => unknown): boolean {
  const [keptNow, setKeptNow] = useState(false);
  const keeping = useRef(flush);
  keeping.current = flush;
  useEffect(() => {
    // The page settles what it holds as the key goes by, so the words are kept a beat after it.
    const asked = () =>
      setTimeout(() => {
        void Promise.resolve(keeping.current()).then(
          () => setKeptNow(true),
          () => undefined,
        );
      });
    window.addEventListener(KEEP_NOW, asked);
    return () => window.removeEventListener(KEEP_NOW, asked);
  }, []);
  useEffect(() => {
    if (!keptNow) return;
    const gone = setTimeout(() => setKeptNow(false), KEPT_SAID_MS);
    return () => clearTimeout(gone);
  }, [keptNow]);
  return keptNow;
}

type Sized = Pick<KeyboardEvent, "key" | "code" | "altKey" | "ctrlKey" | "metaKey" | "shiftKey">;

export const findAsked = (event: Sized): boolean =>
  modKey(event) && !event.shiftKey && !event.altKey && letterOf(event) === "f";

// Shift is let through: on many layouts `+` or `=` is a shifted key, as `=` is Shift+0 in Latin America.
export const textSizeAsked = (event: Sized): -1 | 0 | 1 | null => {
  if (!modKey(event) || event.altKey) return null;
  if (event.code === "NumpadAdd" || event.key === "+" || event.key === "=") return 1;
  if (event.code === "NumpadSubtract" || event.key === "-" || event.key === "_") return -1;
  if (event.code === "Numpad0" || event.key === "0") return 0;
  return null;
};

// One listener for the window: the page hands its Ctrl keys up to it, so they work while writing too.
export function useTextSizeKeys() {
  useEffect(() => {
    const pressed = (event: KeyboardEvent) => {
      if (event.defaultPrevented) return;
      const by = textSizeAsked(event);
      if (by === null) return;
      event.preventDefault();
      stepText(by);
    };
    window.addEventListener("keydown", pressed);
    return () => window.removeEventListener("keydown", pressed);
  }, []);
}

const FIELD = /^(INPUT|TEXTAREA)$/;

// The Mac's Select All comes as its menu item: a field chooses its own words, a page takes its own steps.
export const allChosen = (outer: Document) => {
  const active = outer.activeElement;
  const framed = active?.tagName === "IFRAME";
  const inner = framed ? (active as HTMLIFrameElement).contentDocument?.activeElement : active;
  if (inner && FIELD.test(inner.tagName)) return (inner as HTMLInputElement).select();
  const written = !framed && active instanceof HTMLElement && active.isContentEditable;
  if (written && !active.closest(".cm-editor")) return outer.execCommand("selectAll");
  window.dispatchEvent(new CustomEvent(ALL_ASKED));
};

type Chosen = Window & { tistyAllChosen?: () => void };

// The Mac's menu asks the window it acts in through this name, so a window that never set it selects as the system does.
export function useMenuChoosesAll() {
  useEffect(() => {
    const own = window as Chosen;
    own.tistyAllChosen = () => allChosen(document);
    return () => {
      own.tistyAllChosen = undefined;
    };
  }, []);
}

export function TextSizeKeys() {
  useTextSizeKeys();
  useMenuChoosesAll();
  return null;
}
