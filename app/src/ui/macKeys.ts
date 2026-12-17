import { letterOf, modKey } from "tisty-diagrams/macKeys";
import type { Edge, Pressed, Walk } from "tisty-platform";
import { platform } from "tisty-platform";

export { keyOf, letterOf, modKey, shortcut } from "tisty-diagrams/macKeys";
export type { Edge, LineKey } from "tisty-platform";

const keys = platform.keys;

export const { menuClick, moveKey, pastePlain: PASTE_PLAIN } = keys;
export const { moveKeys: MOVE_KEYS, moveShortcuts: MOVE_SHORTCUTS } = keys;

type Walked = Omit<Pressed, "isComposing">;

export const caretWalk = (event: Walked): Walk | null => keys.caretWalk(event, letterOf(event));

export const edgeWalk = (event: Pressed): Edge | null => {
  if (event.shiftKey || event.isComposing) return null;
  const walked = caretWalk(event);
  if (walked === "start" || walked === "end") return { toStart: walked === "start", visual: false };
  return keys.commandEdge(event);
};

export const { lineKey } = keys;

export const pageReach = (event: Pressed): "start" | "end" | null => {
  if (!event.shiftKey || event.altKey || event.isComposing || !modKey(event)) return null;
  return keys.pageEdge(event);
};

type Kinded = Pressed & { readonly getModifierState?: (key: string) => boolean };

const TITLES: Readonly<Record<string, string>> = { "1": "h1", "2": "h2", "3": "h3" };
const LISTS: Readonly<Record<string, string>> = { Digit7: "numbers", Digit8: "bullets" };

// The keys of Word and Google Docs for a line's kind: Ctrl+Alt with 1 to 3 for a title, Ctrl+Shift with 7 or 8 for a list.
// AltGr is Ctrl+Alt on Windows and writes `@` or `#` on many layouts, so a title is read from the digit the key writes.
export const lineKindAsked = (event: Kinded): string | null => {
  if (event.isComposing || !modKey(event) || event.getModifierState?.("AltGraph")) return null;
  if (event.altKey && !event.shiftKey) {
    const digit = /^Digit([1-3])$/.exec(event.code)?.[1];
    return (
      TITLES[event.key] ?? (platform.keys.command === "⌘" && digit ? TITLES[digit] : null) ?? null
    );
  }
  // On Spanish and German layouts `/` is Shift+7: Ctrl+/ opens the blocks menu, Cmd+Shift+7 numbers.
  if (!event.shiftKey || event.altKey) return null;
  if (event.key === "/" && platform.keys.command !== "⌘") return null;
  return LISTS[event.code] ?? null;
};

// Without Shift the same keys lay the caret at the page's edge, in one press.
export const pageJump = (event: Pressed): "start" | "end" | null => {
  if (event.shiftKey || event.altKey || event.isComposing || !modKey(event)) return null;
  return keys.pageEdge(event);
};

// The history opens on Google Docs' own keys, as the palette writes them.
export const HISTORY_KEYS = platform.keys.command === "⌘" ? "⌥⇧⌘H" : "Ctrl+Alt+Shift+H";
