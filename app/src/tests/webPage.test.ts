import { afterEach, describe, expect, it, vi } from "vitest";

const drawn = vi.hoisted(() => ({ asked: [] as string[], refused: false, html: "" }));

vi.mock("../core", async (original) => ({
  ...(await original<typeof import("../core")>()),
  docDrawn: (body: string) =>
    Promise.resolve(
      drawn.html ||
        `<h1 data-at="0-6">${body}</h1><p data-at="7-40">ver <a class="card" data-doc="x.md">Otro</a> y <a href="tisty:doc/y.md">aquel</a></p><p><img src="foto-0006bf09.png" alt="foto"><img src="acta-0006bf10.pdf" alt="acta"></p><p data-at="41-90"><a class="card" data-task="01JC4M7Q3B8YH2A9K6TN5VXZRD">Cambiar los neumáticos</a></p>`,
    ),
  attached: (reference: string) => {
    drawn.asked.push(reference);
    return drawn.refused ? Promise.reject(new Error("gone")) : Promise.resolve([137, 80, 78, 71]);
  },
}));

import { webPage } from "../ui/webPage";

describe("a document as one web page that travels alone", () => {
  it("carries its pictures inside and leaves the window's own links as words", async () => {
    const made = await webPage(["Plan", "Anexo"], "Plan & más");

    expect(made.startsWith("<!doctype html>")).toBe(true);
    expect(made).toContain("<title>Plan &amp; más</title>");
    expect(made).toContain('src="data:image/png;base64,iVBORw=="');
    expect(made).toContain("Anexo");
    expect(made).not.toContain("data-at");
    expect(made).not.toContain("tisty:doc");
    expect(made).not.toContain('class="card"');
    expect(made).not.toContain("data-task");
    expect(made).toContain("Cambiar los neumáticos");
    expect(made).not.toContain("inert");
    expect(made).toContain("acta");
    expect(drawn.asked).toEqual(["foto-0006bf09.png", "foto-0006bf09.png"]);
  });

  it("says the day it is handed right under the title, with no sheet", async () => {
    drawn.refused = false;
    const made = await webPage(["Plan"], "Plan", undefined, undefined, {
      said: "6 de diciembre de 2026",
      day: "2026-12-06",
    });
    const title = new DOMParser().parseFromString(made, "text/html").querySelector("h1");

    expect(title?.nextElementSibling?.className).toBe("dateline");
    expect(title?.nextElementSibling?.getAttribute("data-day")).toBe("2026-12-06");
    expect(title?.nextElementSibling?.textContent).toContain("6 de diciembre de 2026");
    expect(await webPage(["Plan"], "Plan")).not.toContain("dateline");
  });

  it("names a picture it cannot read instead of pointing at nothing", async () => {
    drawn.refused = true;
    const made = await webPage(["Plan"], "Plan");

    expect(made).not.toContain("foto-0006bf09.png");
    expect(made).toContain("foto");
  });
});

describe("a document as a page on paper", () => {
  it("takes the sheet, folds what folds on screen, opens with a cover and credits Tisty at the end", async () => {
    drawn.refused = false;
    const light = document.createElement("style");
    light.textContent = ":root{--tisty-ink:#123456}";
    document.head.append(light);
    const made = await webPage(["Plan<details><summary>Más</summary>x</details>"], "Plan", {
      leaf: "a4",
      stamp: { card: [{ label: "Autor", said: "Ana Pérez" }], credited: true },
    });
    light.remove();
    const sheet = new DOMParser().parseFromString(made, "text/html").querySelector("article.page");

    expect(made).toContain("@page{size:A4");
    expect(made).not.toContain("<details open");
    const cover = sheet?.firstElementChild;
    expect(cover?.className).toBe("cover");
    expect(cover?.querySelector(".stamp")?.textContent).toBe("AutorAna Pérez");
    expect(cover?.nextElementSibling?.tagName).toBe("H1");
    expect(sheet?.lastElementChild?.className).toBe("credit");
  });

  it("turns the paper where the screen's sheets turn, and only in the first body", async () => {
    const made = await webPage(["Plan", "Anexo"], "Plan", { leaf: "a4", turns: ["7-40"] });
    const sheet = new DOMParser().parseFromString(made, "text/html").querySelector("article.page");
    const turned = sheet?.querySelectorAll(".turned");

    expect(turned).toHaveLength(1);
    expect(turned?.[0].textContent).toContain("ver");
    expect(made).toContain(".page>.turned{break-before:page");
  });

  it("opens a fold left open on screen however deep it sits", async () => {
    drawn.html =
      '<details data-at="0-60"><summary>a</summary><details data-at="10-30"><summary>b</summary>x</details><blockquote data-at="31-59"><details data-at="35-50"><summary>c</summary>y</details></blockquote></details><details data-at="61-80"><summary>d</summary>z</details>';
    try {
      const made = await webPage(["Plan"], "Plan", {
        leaf: "a4",
        opened: ["0-60", "10-30", "35-50"],
      });
      const folds = new DOMParser().parseFromString(made, "text/html").querySelectorAll("details");
      expect(Array.from(folds, (one) => one.hasAttribute("open"))).toEqual([
        true,
        true,
        true,
        false,
      ]);
    } finally {
      drawn.html = "";
    }
  });

  it("marks a table too wide for the paper, only in the first body, so it alone breaks its words", async () => {
    const made = await webPage(["Plan", "Anexo"], "Plan", { leaf: "a4", wide: ["7-40"] });
    const sheet = new DOMParser().parseFromString(made, "text/html").querySelector("article.page");

    expect(sheet?.querySelectorAll(".wide")).toHaveLength(1);
  });

  it("wears the design of its cover in its light colors, over white paper, even in a dark window", async () => {
    document.documentElement.dataset.theme = "dark";
    const cover = "---\ndesign: coral\n---\nPlan";
    const made = await webPage([cover, "---\ndesign: fiordo\n---\nAnexo"], "Plan", { leaf: "a4" });
    delete document.documentElement.dataset.theme;
    expect(made).toContain("--tisty-heading: #b5391a");
    expect(made).not.toContain("#2f5d62");
    expect(made).toContain("--tisty-sheet: #fff7f1");
    expect(made).toContain(
      "html:not(.tall) .page{max-width:none;margin:0;padding:0;border-radius:0;box-shadow:none;background:none}",
    );
    expect(await webPage(["Plan"], "Plan", { leaf: "a4" })).not.toContain("--tisty-heading:");
  });

  it("wears the design it is handed, as a page wears its document's", async () => {
    const page = "---\ndesign: coral\n---\nEnero";
    const made = await webPage([page], "Enero", { leaf: "a4", design: "fiordo" });
    expect(made).toContain("--tisty-heading: #2f5d62");
    expect(await webPage([page], "Enero", undefined, "tisty")).not.toContain("--tisty-heading:");
  });

  it("leaves the card and the credit out unless asked for", async () => {
    const made = await webPage(["Plan"], "Plan", { leaf: "a4", stamp: { credited: false } });

    expect(made).not.toContain('class="cover"');
    expect(made).not.toContain('class="credit"');
  });
});

const WIDGET_FIGURE = (source: string, cls = "code", name = "Medidor") =>
  `<figure class="${cls}"><figcaption>${name}</figcaption><pre><code class="language-widget">${source.replace(/</g, "&lt;")}</code></pre></figure>`;

// The one hidden frame that lays the whole page out cannot do it here, so it answers as a page would: one measured height per widget frame.
const laying = (heights: (number | null)[] | "never") => {
  const frames: HTMLIFrameElement[] = [];
  const spy = vi
    .spyOn(document.body, "append")
    .mockImplementation((...nodes: (Node | string)[]) => {
      for (const one of nodes) {
        if (!(one instanceof HTMLIFrameElement)) continue;
        frames.push(one);
        if (heights === "never") continue;
        const inner = heights.map((high) => {
          const box = { scrollHeight: high, getBoundingClientRect: () => ({ height: 0 }) };
          return { contentDocument: { querySelector: () => (high === null ? null : box) } };
        });
        Object.defineProperty(one, "contentDocument", {
          value: { querySelectorAll: () => inner },
        });
        queueMicrotask(() => one.dispatchEvent(new Event("load")));
      }
    });
  return { spy, frames };
};

const figuresOf = (made: string) => new DOMParser().parseFromString(made, "text/html");

const staysCode = (made: Document) => {
  expect(made.querySelector("figure.widget")).toBeNull();
  expect(made.querySelector("figure.code code.language-widget")).not.toBeNull();
};

describe("a widget on paper", () => {
  afterEach(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
    drawn.html = "";
  });

  it("is drawn as a frame of the height the laid page gave it, kept with its name and its sheet turn", async () => {
    drawn.html = WIDGET_FIGURE("<div>hola</div>", "code turned");
    const { frames } = laying([120.2]);
    const made = figuresOf(await webPage(["Plan"], "Plan", { leaf: "a4" }));
    const figure = made.querySelector("figure.widget");
    const frame = figure?.querySelector("iframe.lit-widget");

    expect(figure?.classList.contains("turned")).toBe(true);
    expect(figure?.classList.contains("code")).toBe(false);
    expect(figure?.querySelector(".widget-name")?.textContent).toBe("Medidor");
    expect(frame?.getAttribute("srcdoc")).toContain("hola");
    expect(frame?.getAttribute("style")).toMatch(/height:\s*121px/);
    expect(frame?.getAttribute("sandbox")).toBe("allow-same-origin");
    expect(made.querySelector("code.language-widget")).toBeNull();
    expect(frames).toHaveLength(1);
    expect(frames[0].srcdoc).toContain("figure");
  });

  it("gives each widget its own height, in order", async () => {
    drawn.html = WIDGET_FIGURE("<div>a</div>") + WIDGET_FIGURE("<div>b</div>");
    laying([100, 200]);
    const frames = figuresOf(await webPage(["Plan"], "Plan", { leaf: "a4" })).querySelectorAll(
      "figure.widget iframe.lit-widget",
    );

    expect(Array.from(frames, (one) => one.getAttribute("style"))).toEqual([
      expect.stringMatching(/height:\s*100px/),
      expect.stringMatching(/height:\s*200px/),
    ]);
  });

  it("stays as its code on a web page, where there is no sheet, and lays nothing out", async () => {
    drawn.html = WIDGET_FIGURE("<div>hola</div>");
    const { spy } = laying([100]);
    staysCode(figuresOf(await webPage(["Plan"], "Plan")));

    expect(spy).not.toHaveBeenCalled();
  });

  it("stays as its code when the page refuses it, and lays nothing out", async () => {
    drawn.html = WIDGET_FIGURE("<script>alert(1)</script>");
    const { spy } = laying([100]);
    staysCode(figuresOf(await webPage(["Plan"], "Plan", { leaf: "a4" })));

    expect(spy).not.toHaveBeenCalled();
  });

  it("stays as its code when the laid page never loads, after waiting for it", async () => {
    drawn.html = WIDGET_FIGURE("<div>hola</div>");
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    const { spy, frames } = laying("never");
    const asked = webPage(["Plan"], "Plan", { leaf: "a4" });
    while (!spy.mock.calls.length) await new Promise((next) => setImmediate(next));
    vi.advanceTimersByTime(8000);
    staysCode(figuresOf(await asked));

    expect(frames[0].isConnected).toBe(false);
  });

  it("stays as its code when its height does not fit a sheet", async () => {
    drawn.html = WIDGET_FIGURE("<div>alto</div>");
    laying([2400]);
    staysCode(figuresOf(await webPage(["Plan"], "Plan", { leaf: "a4" })));
  });

  it("stays as its code when it could not be measured", async () => {
    drawn.html = WIDGET_FIGURE("<div>hola</div>");
    laying([null]);
    staysCode(figuresOf(await webPage(["Plan"], "Plan", { leaf: "a4" })));
  });

  it("turns every widget back to its code when the laid page shows another count", async () => {
    drawn.html = WIDGET_FIGURE("<div>a</div>") + WIDGET_FIGURE("<div>b</div>");
    laying([100]);
    const made = figuresOf(await webPage(["Plan"], "Plan", { leaf: "a4" }));

    expect(made.querySelector("figure.widget")).toBeNull();
    expect(made.querySelectorAll("figure.code code.language-widget")).toHaveLength(2);
  });

  it("keeps the ones that fit and returns only the one too tall for a sheet", async () => {
    drawn.html = WIDGET_FIGURE("<div>a</div>") + WIDGET_FIGURE("<div>b</div>");
    laying([100, 2400]);
    const made = figuresOf(await webPage(["Plan"], "Plan", { leaf: "a4" }));

    expect(made.querySelectorAll("figure.widget")).toHaveLength(1);
    expect(made.querySelectorAll("figure.code code.language-widget")).toHaveLength(1);
  });

  it("always takes the hidden frame out of the page", async () => {
    drawn.html = WIDGET_FIGURE("<div>hola</div>");
    const { frames } = laying([100]);
    await webPage(["Plan"], "Plan", { leaf: "a4" });

    expect(frames).toHaveLength(1);
    expect(frames[0].isConnected).toBe(false);
  });
});
