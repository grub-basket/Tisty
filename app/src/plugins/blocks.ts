import type { OpenPlugin } from "tisty-api";
import { placeCopied } from "../ui/pagePlaces";
import type { Lending } from "../ui/widgeting";
import { BridgeRefusal, type Method } from "./bridge";
import { mountPlugin } from "./frame";
import { blocksOf, grantsOf, openPlugins } from "./host";
import { reads } from "./methods";
import { opens } from "./opening";

export const BLOCK_READ = "block.read";
export const BLOCK_SIZE = "block.size";
const BLOCKS = "ui.blocks";
const SHORTEST = 40;
const TALLEST = 2400;
const CLIMBS_AT_MOST = 3;
const CLIMBING_MS = 250;
const PREFIX = "language-";

export const languageOf = (code: Element): string | undefined => {
  for (const one of code.classList) if (one.startsWith(PREFIX)) return one.slice(PREFIX.length);
  return undefined;
};

const languages = (plugins: readonly OpenPlugin[]) =>
  new Map(blocksOf(plugins).map((one) => [one.item.language, one]));

type Written = { readonly language: string; readonly source: string };

const written = new WeakMap<Element, Written>();

export const blockSourceOf = (drawn: Element): Written | undefined => written.get(drawn);

// A block is drawn in its plugin's frame as a whole, so an edit that touches it draws its page again.
export const holdsPluginBlock = (one: Element, plugins = openPlugins()): boolean => {
  if (one.matches("figure.plugin-block") || one.querySelector("figure.plugin-block")) return true;
  const known = languages(plugins);
  if (known.size === 0) return false;
  const codes = one.matches("code") ? [one] : Array.from(one.querySelectorAll("code"));
  return codes.some((code) => known.has(languageOf(code) ?? ""));
};

// A frame says how tall it wants to be; one that keeps climbing stops where it got to.
const sized = (frame: HTMLIFrameElement) => {
  const climbs: number[] = [];
  return async (args: unknown) => {
    const height = (args as { height?: unknown } | null)?.height;
    if (typeof height !== "number" || !Number.isFinite(height)) throw new BridgeRefusal("invalid");
    const now = Math.min(TALLEST, Math.max(SHORTEST, Math.ceil(height)));
    const was = Number.parseFloat(frame.style.height) || SHORTEST;
    if (now > was) {
      const at = Date.now();
      while (climbs.length && at - climbs[0] > CLIMBING_MS) climbs.shift();
      if (climbs.length >= CLIMBS_AT_MOST) return null;
      climbs.push(at);
    }
    frame.style.height = `${now}px`;
    return null;
  };
};

// The fence is drawn by the plugin that declares its language; without it the page keeps the code.
export function pluginBlocks(page: Document, plugins = openPlugins()): Lending[] {
  const known = languages(plugins);
  if (known.size === 0) return [];
  return Array.from(page.querySelectorAll("figure.code > pre > code")).flatMap((code) => {
    const language = languageOf(code);
    const shown = language === undefined ? undefined : known.get(language);
    const figure = code.closest("figure");
    if (!shown || !figure || language === undefined) return [];
    const { plugin, item } = shown;
    const source = code.textContent ?? "";
    const drawn = page.createElement("figure");
    drawn.className = figure.className.replace(/\bcode\b/, "plugin-block");
    placeCopied(figure, drawn);
    drawn.dataset.language = language;
    written.set(drawn, { language, source });
    figure.replaceWith(drawn);
    let here = true;
    const methods: Record<string, Method> = {
      ...reads(plugin.id),
      ...opens(plugin.id, () => here),
      [BLOCK_READ]: { permission: BLOCKS, run: async () => ({ language, source }) },
    };
    const mounted = mountPlugin(
      drawn,
      { id: plugin.id, entry: item.entry },
      { methods, grants: grantsOf(plugin) },
      page.documentElement,
    );
    methods[BLOCK_SIZE] = { permission: BLOCKS, run: sized(mounted.frame) };
    mounted.frame.className = "plugin-block-frame";
    mounted.frame.title = item.title;
    mounted.frame.style.cssText = `display:block;width:100%;border:0;height:${SHORTEST}px`;
    return [
      {
        retheme: () => {},
        shade: () => {},
        drop: () => {
          here = false;
          mounted.stop();
        },
      },
    ];
  });
}
