import type { Look, ThemeToken } from "tisty-api";
import { locale, onTongue } from "../locales";

export const THEME_TOKENS: readonly ThemeToken[] = [
  "bg",
  "panel",
  "rail",
  "desk",
  "sheet",
  "ink",
  "soft",
  "faint",
  "accent",
  "line",
  "hair",
  "hover",
  "active",
  "accent-soft",
];

export const LOOK_METHOD = "look";
export const LOOK_TIMEOUT_MS = 2_000;

export function lookNow(root: HTMLElement = document.documentElement): Look {
  const style = (root.ownerDocument.defaultView ?? window).getComputedStyle(root);
  const theme = Object.fromEntries(
    THEME_TOKENS.map((token) => [token, style.getPropertyValue(`--tisty-${token}`).trim()]),
  ) as Record<ThemeToken, string>;
  const dark = root.dataset.theme === "dark" || root.classList.contains("dark");
  return { theme, dark, language: locale() };
}

// A theme reaches the window as an attribute on the root or a style in the head, so both are watched.
export function onLook(
  hear: (look: Look) => void,
  root: HTMLElement = document.documentElement,
): () => void {
  let last = JSON.stringify(lookNow(root));
  const changed = () => {
    const now = lookNow(root);
    const said = JSON.stringify(now);
    if (said === last) return;
    last = said;
    hear(now);
  };
  const View = root.ownerDocument.defaultView?.MutationObserver ?? MutationObserver;
  const watching = new View(changed);
  watching.observe(root, {
    attributes: true,
    attributeFilter: ["data-theme", "data-plugin-theme", "style", "class", "lang"],
  });
  const head = root.ownerDocument.head;
  if (head) watching.observe(head, { childList: true, subtree: true, characterData: true });
  const leave = onTongue(changed);
  return () => {
    watching.disconnect();
    leave();
  };
}
