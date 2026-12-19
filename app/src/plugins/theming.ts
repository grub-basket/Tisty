import type { OpenPlugin, PluginTheme } from "tisty-api";
import { stored, useStored } from "../stored";
import { THEME_TOKENS } from "./look";

export const THEMED = "data-plugin-theme";
const STYLE = "plugin-theme";

// Kept on this computer: which plugin's colours the window wears, or none for Tisty's own.
const chosen = stored<{ plugin: string | null }>("tisty.theme", (said) => ({
  plugin: typeof said.plugin === "string" ? said.plugin : null,
}));

export const themeChosen = (): string | null => chosen.current().plugin;
export const useThemeChosen = (): string | null => useStored(chosen).plugin;
export const chooseTheme = (plugin: string | null) => chosen.put({ plugin });

export const themedOf = (plugins: readonly OpenPlugin[]): OpenPlugin[] =>
  plugins.filter((one) => one.theme !== undefined);

// Rust checked each value already; this keeps anything but a token and its #hex out of the style all the same.
const HEX = /^#[0-9a-f]{6}([0-9a-f]{2})?$/i;
const declared = (colours: PluginTheme["light"]): string =>
  THEME_TOKENS.flatMap((token) => {
    const colour = colours[token];
    return colour && HEX.test(colour) ? [`--tisty-${token}:${colour};`] : [];
  }).join("");

export const themeCss = (theme: PluginTheme): string => {
  const light = declared(theme.light);
  const dark = declared(theme.dark);
  return [
    light && `:root[${THEMED}]:not([data-theme="dark"]){${light}}`,
    dark && `:root[${THEMED}][data-theme="dark"]{${dark}}`,
  ]
    .filter(Boolean)
    .join("\n");
};

// The chosen plugin's colours, while it is open; otherwise Tisty's own.
export function wearTheme(
  plugins: readonly OpenPlugin[],
  root: HTMLElement = document.documentElement,
) {
  const wanted = themeChosen();
  const theme = plugins.find((one) => one.id === wanted)?.theme;
  const page = root.ownerDocument;
  let style = page.getElementById(STYLE);
  if (!theme) {
    style?.remove();
    root.removeAttribute(THEMED);
    return;
  }
  if (!style) {
    style = page.createElement("style");
    style.id = STYLE;
    page.head.append(style);
  }
  style.textContent = themeCss(theme);
  root.setAttribute(THEMED, wanted ?? "");
}
