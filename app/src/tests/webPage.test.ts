import { describe, expect, it, vi } from "vitest";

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
