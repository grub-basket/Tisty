import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { above } from "./above";

// Tisty's own colours are written as --tisty-own-*, each token pointing at its own: read them as the tokens themselves.
export const owned = (css: string): string =>
  css
    .replace(/^\s*--tisty-[a-z0-9-]+: var\(--tisty-own-[a-z0-9-]+\);\n/gm, "")
    .replace(/--tisty-own-/g, "--tisty-");

// The window's colours live in two files: a drawn page's in tisty-sheet, the rest here.
export const themeCss = (): string =>
  [above("packages/tisty-sheet/src/tokens.css"), resolve(process.cwd(), "src/index.css")]
    .map((file) => owned(readFileSync(file, "utf8")))
    .join("\n");

export const themed = (css: string, opener: string): string => {
  const blocks: string[] = [];
  for (let at = css.indexOf(opener); at > -1; at = css.indexOf(opener, at + opener.length))
    blocks.push(css.slice(at, css.indexOf("\n}", at)));
  return blocks.join("\n");
};
