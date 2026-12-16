import { drawing, sourceOf } from "tisty-editor/read";
import { docDrawn } from "../core";

export type Drawing = { readonly source: string; readonly png: string };

export type Raster = (svg: string) => Promise<string | null>;

// Twice the size the page shows, so Word's zoom does not blur the lines; the file says it at its real size.
const SCALE = 2;
const WIDE = 800;
const TALL = 600;

export const drawnKey = (source: string): string => source.replace(/\r/g, "").trimEnd();

export const sized = (svg: string): string | null => {
  const read = new DOMParser().parseFromString(svg, "image/svg+xml");
  const root = read.documentElement;
  if (root.nodeName !== "svg") return null;
  const box = (root.getAttribute("viewBox") ?? "").split(/[\s,]+/).map(Number);
  root.setAttribute("width", String(box[2] > 0 ? box[2] : WIDE));
  root.setAttribute("height", String(box[3] > 0 ? box[3] : TALL));
  root.removeAttribute("style");
  return new XMLSerializer().serializeToString(root);
};

export const rastered: Raster = (svg) =>
  new Promise((done) => {
    const fitted = sized(svg);
    if (!fitted) return done(null);
    const shot = new Image();
    shot.onerror = () => done(null);
    shot.onload = () => {
      const canvas = document.createElement("canvas");
      canvas.width = Math.ceil((shot.naturalWidth || WIDE) * SCALE);
      canvas.height = Math.ceil((shot.naturalHeight || TALL) * SCALE);
      const pen = canvas.getContext("2d");
      if (!pen) return done(null);
      pen.fillStyle = "#ffffff";
      pen.fillRect(0, 0, canvas.width, canvas.height);
      pen.drawImage(shot, 0, 0, canvas.width, canvas.height);
      try {
        done(canvas.toDataURL("image/png").split(",")[1] || null);
      } catch {
        done(null);
      }
    };
    shot.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(fitted)}`;
  });

type Ways = {
  readonly drawn?: (body: string) => Promise<string>;
  readonly draw?: (source: string) => Promise<string | null>;
  readonly raster?: Raster;
};

export const drawingsForWord = async (
  bodies: readonly string[],
  { drawn = docDrawn, draw = (source) => drawing(source, false), raster = rastered }: Ways = {},
): Promise<Drawing[]> => {
  const out: Drawing[] = [];
  const seen = new Set<string>();
  for (const body of bodies) {
    const html = await drawn(body).catch(() => "");
    const page = new DOMParser().parseFromString(html, "text/html");
    for (const figure of page.querySelectorAll("figure.diagram")) {
      const source = drawnKey(sourceOf(figure));
      if (!source || seen.has(source)) continue;
      seen.add(source);
      const svg = await draw(source).catch(() => null);
      const png = svg ? await raster(svg).catch(() => null) : null;
      if (png) out.push({ source, png });
    }
  }
  return out;
};
