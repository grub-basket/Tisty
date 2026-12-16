import type { MermaidConfig } from "mermaid";

type Mermaid = typeof import("mermaid")["default"];
type Studio = typeof import("tisty-diagrams/read");

let studio: Promise<Studio> | null = null;
// The window's own drawing weighs as much as the rest of the page, so it comes only for a page with a diagram.
const studioNow = (): Promise<Studio> => (studio ??= import("tisty-diagrams/read"));

const AT_MOST = 32 * 1024;
// Laying out runs on the window's own thread, and a short fence can still name thousands of links.
const MOST_PARTS = 1_000;
const KEPT_AT_MOST = 64;
const PENDING = "figure.diagram > pre > code";

let loading: Promise<Mermaid> | null = null;
let turns: Promise<unknown> = Promise.resolve();
let made = 0;
let placings = 0;
const drawings = new Map<string, string>();
// A fence half written while it is edited draws nothing, and keeping those beside the drawings would push them out.
const refused = new Set<string>();
const sources = new WeakMap<Element, string>();
const wanted = new WeakMap<Element, boolean>();

// What a figure was drawn from; before its drawing lands, the code the page carries.
export const sourceOf = (figure: Element): string =>
  sources.get(figure) ?? figure.querySelector("pre > code")?.textContent ?? "";

const keyOf = (source: string, dark: boolean) => `${dark ? "dark" : "light"}\n${source}`;

const kept = (key: string): string | null | undefined => {
  if (refused.has(key)) return null;
  const drawn = drawings.get(key);
  if (drawn === undefined) return undefined;
  drawings.delete(key);
  drawings.set(key, drawn);
  return drawn;
};

const capped = (held: Map<string, string> | Set<string>) => {
  if (held.size > KEPT_AT_MOST) held.delete(held.keys().next().value as string);
};

const keep = (key: string, drawn: string | null) => {
  if (drawn === null) {
    refused.add(key);
    capped(refused);
    return;
  }
  drawings.set(key, drawn);
  capped(drawings);
};

const parts = (source: string) =>
  source.split("\n").length + (source.match(/--|==|-\.|->/g)?.length ?? 0);

const fontNow = () => getComputedStyle(document.body).fontFamily || "sans-serif";

const OWN_WORDS = 13;
const MERMAID_WORDS = 16;

// A drawing is never shrunk to its room, so its words read as the page's; what does not fit scrolls.
export const readable = (svg: string, words: number): string => {
  const opening = svg.match(/^<svg\b[^>]*>/)?.[0];
  if (!opening) return svg;
  const wide = Number(opening.match(/\bviewBox="[-+\d.eE]+[\s,]+[-+\d.eE]+[\s,]+([+\d.eE]+)/)?.[1]);
  if (!(wide > 0)) return svg;
  const em = Math.round((wide / words) * 100) / 100;
  const own = opening
    .replace(/\sstyle="[^"]*"/, "")
    .replace(/^<svg\b/, `<svg style="--diagram-wide:${em}em"`);
  return own + svg.slice(opening.length);
};

// Mermaid darkens a pie's slices from its own dark greys, so on a dark sheet they would all read as one.
export const DARK_PIE = [
  "#7cb4ff",
  "#ffb066",
  "#6fd6a0",
  "#ff8fa3",
  "#b9a2ff",
  "#f2d05e",
  "#5fd3e0",
  "#f5a3cf",
  "#a8d46b",
  "#d9a98a",
  "#95a6ff",
  "#e09cf0",
];

// Mermaid's light pie and bars start from near-white pastels, so on white paper they fade into the sheet.
export const LIGHT_PIE = [
  "#2f6fd6",
  "#c25410",
  "#1d8556",
  "#c93558",
  "#7052d1",
  "#a06600",
  "#11798c",
  "#b23f88",
  "#4f7f14",
  "#99593a",
  "#4859cc",
  "#9441b3",
];

const painted = (palette: readonly string[], words: string, ground: string) => ({
  ...Object.fromEntries(palette.map((color, at) => [`pie${at + 1}`, color])),
  pieSectionTextColor: words,
  pieStrokeColor: ground,
  pieOuterStrokeColor: ground,
  xyChart: { plotColorPalette: palette.join(","), dataLabelColor: words },
});

const darkPie = painted(DARK_PIE, "#141416", "#232326");
// Mermaid lays slices at 70 % over the sheet; on white that would wash out the colour its white words are measured against.
// The ring around the pie goes, so a page with a coloured ground does not frame it in white.
const lightPie = {
  ...painted(LIGHT_PIE, "#ffffff", "#ffffff"),
  pieOpacity: "1",
  pieOuterStrokeWidth: "0",
};

// Mermaid sizes a Gantt to the whole window; this fills the page's 740px column at sixteen units for an em of 15px.
export const GANTT_WIDE = 784;

const gantt = { useWidth: GANTT_WIDE, fontSize: 13, sectionFontSize: 13, axisFormat: "%m-%d" };

const settings = (dark: boolean): MermaidConfig => ({
  startOnLoad: false,
  securityLevel: "strict",
  suppressErrorRendering: true,
  maxTextSize: AT_MOST,
  theme: dark ? "dark" : "default",
  darkMode: dark,
  themeVariables: dark ? darkPie : lightPie,
  htmlLabels: false,
  fontFamily: fontNow(),
  flowchart: { htmlLabels: false },
  gantt,
});

const mermaidNow = (): Promise<Mermaid> => {
  loading ??= import("mermaid")
    .then((one) => one.default)
    .catch((error: unknown) => {
      loading = null;
      throw error;
    });
  return loading;
};

// Mermaid keeps one configuration for the whole window, so drawings take turns.
export const drawing = (
  source: string,
  dark: boolean,
  still: () => boolean = () => true,
): Promise<string | null> => {
  const key = keyOf(source, dark);
  const ready = kept(key);
  if (ready !== undefined) return Promise.resolve(ready);
  if (!source.trim() || source.length > AT_MOST || parts(source) > MOST_PARTS)
    return Promise.resolve(null);
  const turn = turns.then(async () => {
    const again = kept(key);
    if (again !== undefined) return again;
    if (!still()) return null;
    made += 1;
    const named = `tisty-diagram-${made}`;
    // What the window draws is shown as the window draws it, with its places, its shapes and its margin.
    const own = await studioNow()
      .then(({ PALETTES, pictureOf, svgOf }) => {
        const picture = pictureOf(source);
        if (!picture) return undefined;
        const svg = svgOf(picture, PALETTES[dark ? "dark" : "light"], null, fontNow(), `${named}-`);
        return readable(svg.replace(/^<svg\b/, '<svg data-margined=""'), OWN_WORDS);
      })
      .catch(() => undefined);
    if (own !== undefined) {
      keep(key, own);
      return own;
    }
    const mermaid = await mermaidNow().catch(() => null);
    if (!mermaid) return null;
    mermaid.initialize(settings(dark));
    const drawn = await mermaid
      .render(named, source)
      .then((one) => readable(one.svg, MERMAID_WORDS))
      .catch(() => null);
    keep(key, drawn);
    return drawn;
  });
  turns = turn.catch(() => null);
  return turn.catch(() => null);
};

const placed = (figure: Element, svg: string, dark: boolean) => {
  const sheet = figure.ownerDocument.createElement("div");
  sheet.className = "diagram-sheet";
  placings += 1;
  // One drawing placed twice would share its markers' names, and a line reaches the first in the page, even a hidden one.
  sheet.innerHTML = svg.replace(/tisty-diagram-\d+/g, `$&-${placings}`);
  figure.replaceChildren(sheet, ...figure.querySelectorAll(":scope > .diagram-bar"));
  figure.classList.add("drawn");
  figure.classList.remove("unreadable");
  figure.setAttribute("data-theme", dark ? "dark" : "light");
};

// A diagram written in its place is drawn from the words as they go, and words that draw nothing leave the last drawing.
export const drawnAgain = (
  figure: Element,
  source: string,
  dark: boolean,
  still: () => boolean,
): Promise<boolean> =>
  drawing(source, dark, still).then((svg) => {
    if (svg === null || !still()) return false;
    sources.set(figure, source);
    placed(figure, svg, dark);
    return true;
  });

export const diagrams = (within: ParentNode, dark: boolean, live: () => boolean): Promise<void> => {
  const waiting: Promise<void>[] = [];
  const asked = new Set<Element>();
  for (const code of within.querySelectorAll(PENDING)) {
    const figure = code.closest("figure.diagram");
    if (!figure) continue;
    sources.set(figure, code.textContent ?? "");
    asked.add(figure);
  }
  for (const figure of within.querySelectorAll("figure.diagram.drawn")) asked.add(figure);
  for (const figure of asked) {
    const source = sources.get(figure);
    if (source === undefined) continue;
    wanted.set(figure, dark);
    if (figure.getAttribute("data-theme") === (dark ? "dark" : "light")) continue;
    const ready = kept(keyOf(source, dark));
    if (typeof ready === "string") {
      placed(figure, ready, dark);
      continue;
    }
    // Only the look last asked for lands, so a slow drawing never paints over a newer one.
    const still = () => live() && figure.isConnected && wanted.get(figure) === dark;
    waiting.push(
      drawing(source, dark, still).then((svg) => {
        if (!still()) return;
        if (svg === null) figure.classList.add("unreadable");
        else placed(figure, svg, dark);
      }),
    );
  }
  return Promise.all(waiting).then(() => {});
};

// The viewer lays a picture on white, so a dark drawing brings the dark sheet it was drawn for.
export const diagramShot = (figure: Element): string | null => {
  const svg = figure.querySelector("svg");
  if (!svg) return null;
  if (figure.getAttribute("data-theme") !== "dark")
    return `data:image/svg+xml,${encodeURIComponent(svg.outerHTML)}`;
  const box = svg.viewBox?.baseVal;
  const size = box?.width ? { wide: box.width, tall: box.height } : { wide: 800, tall: 600 };
  const ground = getComputedStyle(figure).getPropertyValue("--tisty-sheet").trim() || "#232326";
  // The ground goes in the drawing itself, under all of it, so the studio never loads only to frame a picture.
  const shot = svg.cloneNode(true) as SVGSVGElement;
  shot.setAttribute("width", String(size.wide));
  shot.setAttribute("height", String(size.tall));
  const under = shot.ownerDocument.createElementNS("http://www.w3.org/2000/svg", "rect");
  for (const [name, value] of [
    ["x", box?.x ?? 0],
    ["y", box?.y ?? 0],
    ["width", size.wide],
    ["height", size.tall],
  ] as const)
    under.setAttribute(name, String(value));
  under.setAttribute("fill", ground);
  shot.prepend(under);
  return `data:image/svg+xml,${encodeURIComponent(shot.outerHTML)}`;
};
