import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  DARK_PIE,
  diagramShot,
  diagrams,
  drawing,
  GANTT_WIDE,
  LIGHT_PIE,
  readable,
} from "../src/diagrams";
import { source } from "./source";

const drawn = vi.hoisted(() => ({
  themes: [] as string[],
  variables: [] as (Record<string, string> | undefined)[],
  gantts: [] as (Record<string, unknown> | undefined)[],
  sources: [] as string[],
  busy: false,
  overlapped: false,
}));

vi.mock("mermaid", () => ({
  default: {
    initialize: (config: {
      theme: string;
      themeVariables?: Record<string, string>;
      gantt?: Record<string, unknown>;
    }) => {
      drawn.themes.push(config.theme);
      drawn.gantts.push(config.gantt);
      drawn.variables.push(config.themeVariables);
    },
    render: async (_: string, source: string) => {
      if (drawn.busy) drawn.overlapped = true;
      drawn.busy = true;
      drawn.sources.push(source);
      await new Promise((done) => setTimeout(done, 1));
      drawn.busy = false;
      if (source.includes("broken")) throw new Error("Parse error");
      if (source.includes("wide")) {
        return {
          svg: `<svg xmlns="http://www.w3.org/2000/svg" style="max-width: 800px;" viewBox="0 0 800 400"><text>${source}</text></svg>`,
        };
      }
      return { svg: `<svg xmlns="http://www.w3.org/2000/svg"><text>${source}</text></svg>` };
    },
  },
}));

const sheet = (...sources: string[]) => {
  document.body.innerHTML = `<article class="page">${sources
    .map(
      (one, at) =>
        `<figure class="diagram" data-at="${at}-${at + 1}"><pre><code class="language-mermaid">${one}</code></pre></figure>`,
    )
    .join("")}</article>`;
  return document;
};

const luminance = (hex: string) => {
  const [r, g, b] = [1, 3, 5].map((at) => {
    const one = Number.parseInt(hex.slice(at, at + 2), 16) / 255;
    return one <= 0.03928 ? one / 12.92 : ((one + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};

const contrast = (one: string, other: string) => {
  const [hi, lo] = [luminance(one), luminance(other)].sort((a, b) => b - a);
  return (hi + 0.05) / (lo + 0.05);
};

describe("a pie on a dark sheet", () => {
  it("gets slices that stand out from the sheet and from its words", async () => {
    await drawing('pie\n  "A" : 1\n  "B" : 2', true);

    const said = drawn.variables[drawn.variables.length - 1];
    expect(DARK_PIE.map((_, at) => said?.[`pie${at + 1}`])).toEqual(DARK_PIE);
    for (const slice of DARK_PIE) {
      expect(contrast(slice, "#232326")).toBeGreaterThan(4.5);
      expect(contrast(slice, said?.pieSectionTextColor ?? "#000000")).toBeGreaterThan(4.5);
    }
  });

  it("carries the same palette to a bar chart", async () => {
    await drawing("xychart-beta\n  bar [1, 2]", true);

    const said = drawn.variables[drawn.variables.length - 1] as Record<string, unknown>;
    expect((said.xyChart as { plotColorPalette: string }).plotColorPalette).toBe(
      DARK_PIE.join(","),
    );
  });
});

describe("a pie on a light sheet", () => {
  it("gets slices that stand out from the paper and from its white words", async () => {
    await drawing('pie\n  "C" : 1\n  "D" : 2', false);

    const said = drawn.variables[drawn.variables.length - 1];
    expect(LIGHT_PIE.map((_, at) => said?.[`pie${at + 1}`])).toEqual(LIGHT_PIE);
    expect(said?.pieSectionTextColor).toBe("#ffffff");
    expect(said?.pieOpacity).toBe("1");
    for (const slice of LIGHT_PIE) {
      expect(contrast(slice, said?.pieSectionTextColor ?? "#000000")).toBeGreaterThan(4.5);
      expect(contrast(slice, "#ffffff")).toBeGreaterThan(3);
    }
  });

  it("carries the same palette to a bar chart", async () => {
    await drawing("xychart-beta\n  bar [1, 2]", false);

    const said = drawn.variables[drawn.variables.length - 1] as Record<string, unknown>;
    expect((said.xyChart as { plotColorPalette: string }).plotColorPalette).toBe(
      LIGHT_PIE.join(","),
    );
  });
});

beforeEach(() => {
  drawn.themes.length = 0;
  drawn.variables.length = 0;
  drawn.sources.length = 0;
  drawn.overlapped = false;
});

describe("a diagram on a page", () => {
  it("is drawn in place of its words, once for each look", async () => {
    const page = sheet("journey; Rina-->Walk");
    await diagrams(page, false, () => true);
    const figure = page.querySelector("figure.diagram") as Element;
    expect(figure.classList.contains("drawn")).toBe(true);
    expect(figure.querySelector(".diagram-sheet svg text")?.textContent).toBe(
      "journey; Rina-->Walk",
    );
    expect(figure.querySelector("pre")).toBeNull();

    await diagrams(sheet("journey; Rina-->Walk"), false, () => true);
    expect(drawn.sources).toEqual(["journey; Rina-->Walk"]);
    expect(drawn.themes).toEqual(["default"]);
  });

  it("is drawn again when the look turns dark", async () => {
    const page = sheet("journey; Day-->Night");
    await diagrams(page, false, () => true);
    const figure = page.querySelector("figure.diagram") as Element;
    await diagrams(page, true, () => true);
    expect(figure.getAttribute("data-theme")).toBe("dark");
    expect(drawn.themes).toEqual(["default", "dark"]);
    expect(decodeURIComponent(diagramShot(figure) ?? "")).toContain("Day--&gt;Night");
  });

  it("stays as the words it is made of when it cannot be drawn", async () => {
    const page = sheet("journey; broken");
    await diagrams(page, false, () => true);
    const figure = page.querySelector("figure.diagram") as Element;
    expect(figure.classList.contains("unreadable")).toBe(true);
    expect(figure.querySelector("pre code")?.textContent).toBe("journey; broken");
  });

  it("is left alone when the page it was asked for is gone", async () => {
    const page = sheet("journey; Gone-->Away");
    await diagrams(page, false, () => false);
    expect(page.querySelector("figure.diagram.drawn")).toBeNull();
  });

  it("takes its turn, since the drawer keeps one look for the whole window", async () => {
    await Promise.all([
      drawing("journey; One-->Two", false),
      drawing("journey; Two-->Three", true),
      drawing("journey; Three-->Four", false),
    ]);
    expect(drawn.overlapped).toBe(false);
    expect(drawn.themes).toEqual(["default", "dark", "default"]);
  });

  it("is drawn as the diagram window draws it when the window draws its kind, places and all", async () => {
    const svg = await drawing(
      'flowchart LR\n  A@{ shape: cloud, label: "Nube" } --> B[Fin]\n  %% tisty: A 300 100',
      false,
    );

    expect(svg).toContain(">Nube<");
    expect(svg).toMatch(/^<svg style="--diagram-wide:[\d.]+em" /);
    expect(svg?.match(/^<svg\b[^>]*>/)?.[0] ?? "").not.toContain("max-width");
    expect(svg?.match(/^<svg\b[^>]*>/)?.[0]).toContain('data-margined=""');
    expect(drawn.sources).toEqual([]);
  });

  it("is Mermaid's when a flowchart is written on one line", async () => {
    const svg = await drawing("graph TD; A-->B; B-->C", false);

    expect(svg).toContain("<text>");
    expect(drawn.sources).toEqual(["graph TD; A-->B; B-->C"]);
  });

  it("names its markers apart from another drawing's, so a line never reaches a hidden one", async () => {
    const flow = "flowchart TD\n  Apart --> Named\n";
    const markers = (svg: string | null) =>
      [...(svg ?? "").matchAll(/<marker id="([^"]+)"/g)].map((one) => one[1]);

    const light = await drawing(flow, false);
    const dark = await drawing(flow, true);

    expect(markers(light).length).toBeGreaterThan(0);
    expect(markers(light).filter((one) => markers(dark).includes(one))).toEqual([]);
    expect(markers(light).some((one) => light?.includes(`marker-end="url(#${one})"`))).toBe(true);
  });

  it("names its markers apart when the same drawing is placed twice", async () => {
    const page = sheet("flowchart TD\n  Twice --> Placed\n", "flowchart TD\n  Twice --> Placed\n");
    await diagrams(page, false, () => true);

    const [first, second] = [...page.querySelectorAll("figure.diagram")].map((figure) => ({
      markers: [...figure.querySelectorAll("marker")].map((one) => one.id),
      line: figure.querySelector("[marker-end]")?.getAttribute("marker-end"),
    }));

    expect(first.markers.length).toBeGreaterThan(0);
    expect(first.markers.filter((one) => second.markers.includes(one))).toEqual([]);
    expect(first.markers.map((one) => `url(#${one})`)).toContain(first.line);
    expect(second.markers.map((one) => `url(#${one})`)).toContain(second.line);
  });

  it("is not drawn when it is empty or too long to lay out", async () => {
    expect(await drawing("   ", false)).toBeNull();
    expect(await drawing(`graph TD\n${"A-->B\n".repeat(8000)}`, false)).toBeNull();
    expect(await drawing(`graph TD\n${"A-->B;".repeat(1200)}`, false)).toBeNull();
    expect(drawn.sources).toEqual([]);
  });

  it("keeps the look last asked for when an older drawing lands late", async () => {
    const page = sheet("journey; Late-->Look");
    await diagrams(page, false, () => true);
    const figure = page.querySelector("figure.diagram") as Element;
    const dark = diagrams(page, true, () => true);
    await diagrams(page, false, () => true);
    await dark;
    expect(figure.getAttribute("data-theme")).toBe("light");
  });

  it("skips a drawing nobody waits for any more", async () => {
    const page = sheet("journey; Typed-->Once");
    const first = diagrams(page, false, () => true);
    sheet("journey; Typed-->Twice");
    await first;
    expect(drawn.sources).toEqual([]);
  });

  it("shows a dark drawing in the viewer on the dark sheet it was drawn for", async () => {
    const page = sheet("journey; Night-->Owl");
    await diagrams(page, true, () => true);
    const shot = decodeURIComponent(
      diagramShot(page.querySelector("figure.diagram") as Element) ?? "",
    );
    expect(shot).toContain("<rect");
    expect(shot).toContain("Night--&gt;Owl");
  });
});

const FLOW = [
  "flowchart LR",
  '  A["Cuaderno de préstamos: quién tiene qué"] --> B["Depósito de $5.000: se devuelve al entregar"]',
  '  B --> C["Reponer o pagar la reparación si vuelve rota o no vuelve"]',
  '  C -.-> D["Herramientas caras como el extractor?"]',
].join("\n");

const wideOf = (svg: string | null | undefined) =>
  Number(svg?.match(/^<svg\b[^>]*--diagram-wide:([\d.]+)em/)?.[1]);

describe("a drawing that is never shrunk to its room", () => {
  it("is as wide as its words at one em for each thirteen units, light or dark", async () => {
    const light = await drawing(FLOW, false);
    const dark = await drawing(FLOW, true);

    const box = Number(
      light?.match(/^<svg\b[^>]*\sviewBox="[-\d.]+[\s,]+[-\d.]+[\s,]+([\d.]+)/)?.[1],
    );
    expect(box).toBeGreaterThan(0);
    expect(wideOf(light)).toBeGreaterThan(0);
    expect(wideOf(light)).toBe(wideOf(dark));
    expect(wideOf(light)).toBeCloseTo(box / 13, 2);
    expect(drawn.sources).toEqual([]);
  });

  it("is Mermaid's, read at sixteen units for an em, without its old style", async () => {
    const svg = await drawing('pie\n  "wide" : 1', false);

    const opening = svg?.match(/^<svg\b[^>]*>/)?.[0] ?? "";
    expect(opening).toContain("--diagram-wide:50em");
    expect(opening).not.toContain("max-width");
    expect(opening.match(/\sstyle=/g)).toHaveLength(1);
  });

  it("replaces a style and rounds to two places", () => {
    expect(readable('<svg style="max-width: 5px;" viewBox="0 0 100 50"><g/></svg>', 3)).toBe(
      '<svg style="--diagram-wide:33.33em" viewBox="0 0 100 50"><g/></svg>',
    );
  });

  it("is left as it is without a width to read", () => {
    const noBox = '<svg style="max-width: 5px;"><g/></svg>';
    const empty = '<svg viewBox="0 0 0 40"><g/></svg>';
    const text = 'text <svg viewBox="0 0 100 50"></svg>';
    expect(readable(noBox, 13)).toBe(noBox);
    expect(readable(empty, 13)).toBe(empty);
    expect(readable(text, 13)).toBe(text);
  });
});

describe("a Gantt chart", () => {
  it("is drawn for the page's column, not for the whole window", async () => {
    await drawing("gantt\n  title Mudanza\n  Embalar :a1, 2026-12-14, 3d", false);

    const gantt = drawn.gantts[drawn.gantts.length - 1];
    expect(gantt?.useWidth).toBe(GANTT_WIDE);
    expect((GANTT_WIDE / 16) * 15).toBeLessThanOrEqual(820 - 2 * 40);
  });

  it("names its days briefly enough that they never run into each other", async () => {
    await drawing("gantt\n  Ordenar :a1, 2026-12-14, 3d", true);

    expect(drawn.gantts[drawn.gantts.length - 1]?.axisFormat).toBe("%m-%d");
  });
});

describe("the sheet's style for a diagram", () => {
  const css = source("diagrams.css");
  const rule = (selector: string, from = css) => {
    const at = from.indexOf(`${selector} {`);
    return at < 0 ? "" : from.slice(at, from.indexOf("}", at));
  };
  const at = css.lastIndexOf("@media print");
  const end = css.indexOf("\n}\n", at) + 3;
  const print = css.slice(at, end);
  const plain = css.slice(0, at) + css.slice(end);

  it("lets a drawing keep its width, and the sheet scroll what does not fit", () => {
    expect(rule("figure.diagram .diagram-sheet > svg", plain)).toMatch(
      /width:\s*var\(--diagram-wide/,
    );
    expect(rule("figure.diagram .diagram-sheet > svg", plain)).toMatch(/max-width:\s*none/);
    expect(rule("figure.diagram .diagram-sheet", plain)).toMatch(/overflow-x:\s*auto/);
  });

  it("fits a fixed-canvas chart to a narrower column, while a flowchart or sequence keeps its width", () => {
    const fit = plain
      .split("}")
      .find((block) => block.includes("svg:is(") && /max-width:\s*100%/.test(block));
    expect(fit).toBeDefined();
    for (const kind of ["gantt", "xychart", "radar", "sankey", "pie", "quadrantChart"]) {
      expect(fit).toContain(`[aria-roledescription="${kind}"]`);
    }
    for (const kind of ["flowchart", "sequence", "timeline", "kanban"]) {
      expect(fit).not.toContain(kind);
    }
  });

  it("gives the bar a strip of its own only over a drawing without a margin", () => {
    expect(rule("figure.diagram:has(> .diagram-bar)", plain)).toMatch(/padding-top:\s*32px/);
    expect(rule("figure.diagram:has(> .diagram-sheet > svg[data-margined])", plain)).toMatch(
      /padding-top:\s*0/,
    );
  });

  it("fits a drawing to the paper when printed", () => {
    expect(rule("figure.diagram .diagram-sheet > svg", print)).toMatch(/max-width:\s*100%/);
    expect(rule("figure.diagram .diagram-sheet", print)).toMatch(/overflow:\s*visible/);
  });
});
