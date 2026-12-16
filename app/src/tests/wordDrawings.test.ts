import { describe, expect, it, vi } from "vitest";

vi.mock("../core", () => ({ docDrawn: vi.fn() }));

import { drawingsForWord, drawnKey, sized } from "../ui/wordDrawings";

const figure = (source: string) =>
  `<figure class="diagram"><pre><code>${source.replace(/>/g, "&gt;")}</code></pre></figure>`;

const page = (...sources: string[]) => `<p>x</p>${sources.map(figure).join("")}`;

describe("drawingsForWord", () => {
  it("draws each distinct diagram once, in order, with its source trimmed", async () => {
    const pages: Record<string, string> = {
      a: page("graph TD\nA-->B\n", "graph LR\nC-->D\n"),
      b: page("graph TD\nA-->B\n"),
    };
    const drawn = vi.fn(async (body: string) => pages[body]);
    const draw = vi.fn(async (source: string) => `<svg>${source}</svg>`);
    const raster = vi.fn(async (svg: string) => `png:${svg.length}`);

    const out = await drawingsForWord(["a", "b"], { drawn, draw, raster });

    expect(out.map((one) => one.source)).toEqual(["graph TD\nA-->B", "graph LR\nC-->D"]);
    expect(out.every((one) => one.png.startsWith("png:"))).toBe(true);
    expect(draw).toHaveBeenCalledTimes(2);
    expect(raster).toHaveBeenCalledTimes(2);
  });

  it("skips a diagram whose drawing or rasterizing fails and goes on with the rest", async () => {
    const drawn = async () => page("one", "two", "three", "four");
    const draw = async (source: string) => {
      if (source === "one") return null;
      if (source === "two") throw new Error("no");
      return `<svg>${source}</svg>`;
    };
    const raster = async (svg: string) => {
      if (svg.includes("three")) throw new Error("no");
      return svg.includes("four") ? "ok" : null;
    };
    const out = await drawingsForWord(["x"], { drawn, draw, raster });
    expect(out).toEqual([{ source: "four", png: "ok" }]);
  });

  it("ignores empty sources and pages without diagrams", async () => {
    const drawn = async (body: string) => (body === "p" ? "<p>plain</p>" : page("  \n"));
    const draw = vi.fn(async () => "<svg/>");
    const out = await drawingsForWord(["p", "q"], { drawn, draw, raster: async () => "x" });
    expect(out).toEqual([]);
    expect(draw).not.toHaveBeenCalled();
  });
});

describe("drawnKey", () => {
  it("drops carriage returns and trailing blanks", () => {
    expect(drawnKey("a\r\nb  \r\n\n")).toBe("a\nb");
  });
});

describe("sized", () => {
  it("sets width and height from the viewBox and drops the style", () => {
    const out = sized(
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 45" style="max-width:9px"><g/></svg>',
    );
    expect(out).toContain('width="120"');
    expect(out).toContain('height="45"');
    expect(out).not.toContain("style=");
  });

  it("falls back to 800 by 600 without a usable viewBox", () => {
    for (const svg of [
      '<svg xmlns="http://www.w3.org/2000/svg"/>',
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 0 0"/>',
    ]) {
      const out = sized(svg);
      expect(out).toContain('width="800"');
      expect(out).toContain('height="600"');
    }
  });

  it("returns null for what is not an svg", () => {
    expect(sized("<div>no</div>")).toBeNull();
    expect(sized("not xml at all <")).toBeNull();
  });
});
