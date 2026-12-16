import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef } from "react";
import { askedHere } from "../guide/asked";
import { modKey } from "./macKeys";

// Shift is let through: on a Spanish layout `/` is Shift+7. A page being written keeps its own Ctrl+/, the blocks menu:
// its keys come up aimed at the window itself, which is no element, and a field keeps the keys it is typed in.
export const shortcutsAsked = (event: KeyboardEvent): boolean =>
  modKey(event) &&
  !event.altKey &&
  event.key === "/" &&
  event.target instanceof Element &&
  !event.target.closest("input, textarea, select, [contenteditable], .cm-editor");

export default function HelpKey({
  onHelp,
  onShortcuts,
}: {
  readonly onHelp: (topic?: string) => void;
  readonly onShortcuts?: () => void;
}) {
  const now = useRef(onHelp);
  now.current = onHelp;
  const keys = useRef(onShortcuts);
  keys.current = onShortcuts;
  useEffect(() => {
    const keyed = (event: KeyboardEvent) => {
      if (shortcutsAsked(event) && keys.current) {
        event.preventDefault();
        if (!event.repeat) keys.current();
        return;
      }
      if (event.key !== "F1" || event.repeat || modKey(event)) return;
      event.preventDefault();
      void askedHere()
        .catch(() => undefined)
        .then((topic) => now.current(topic));
    };
    window.addEventListener("keydown", keyed);
    let drop: (() => void) | undefined;
    let gone = false;
    listen("help", () => now.current())
      .then((off) => {
        if (gone) off();
        else drop = off;
      })
      .catch(() => undefined);
    return () => {
      gone = true;
      drop?.();
      window.removeEventListener("keydown", keyed);
    };
  }, []);
  return null;
}
