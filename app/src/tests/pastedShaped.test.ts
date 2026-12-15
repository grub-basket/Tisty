import { afterEach, describe, expect, it } from "vitest";
import { PASTED_SHAPED, type PastedShaped, reshaped, shapedBy } from "../ui/pagePasting";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

const TWO = "# T\n\nHola mundo bonito\n\nSegundo párrafo\n";
const PLACED =
  '<h1 id="t" data-at="0-4"><span data-src="2-3">T</span></h1><p data-at="5-23"><span data-src="5-22">Hola mundo bonito</span></p><p data-at="24-41"><span data-src="24-40">Segundo párrafo</span></p>';

let writing: PageWriting | null = null;

afterEach(() => {
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
});

const settled = () => new Promise((done) => setTimeout(done, 0));

const onPage = () => {
  const here = { text: TWO, told: [] as PastedShaped[] };
  document.body.innerHTML = `<article class="page">${PLACED}</article>`;
  document.addEventListener(PASTED_SHAPED, (event) =>
    here.told.push((event as CustomEvent<PastedShaped>).detail),
  );
  writing = writtenOn(document, {
    text: () => here.text,
    write: (next) => {
      here.text = next;
    },
    shown: () => {},
    redraw: () => {},
    near: () => Promise.reject(new Error("no core here")),
    dressed: () => {},
    translator: {
      fromHtml: () => Promise.resolve("**dos**"),
      fromText: () => Promise.resolve(null),
    },
    pasted: () => Promise.resolve(""),
    ask: () => {},
    blocks: () => {},
    acts: () => {},
    seat: () => null,
  });
  const words = document.querySelector('[data-src="5-22"]')?.firstChild as Text;
  document.getSelection()?.collapse(words, words.length);
  return here;
};

const pasted = (plain: string, html = "") => {
  const event = new InputEvent("beforeinput", {
    inputType: "insertFromPaste",
    bubbles: true,
    cancelable: true,
  });
  Object.defineProperty(event, "getTargetRanges", { value: () => [] });
  Object.defineProperty(event, "dataTransfer", {
    value: {
      getData: (kind: string) => (kind === "text/html" ? html : kind === "text/plain" ? plain : ""),
    },
  });
  document.querySelector(".page")?.dispatchEvent(event);
};

const undone = () =>
  document
    .querySelector(".page")
    ?.dispatchEvent(
      new KeyboardEvent("keydown", { key: "z", ctrlKey: true, bubbles: true, cancelable: true }),
    );

describe("words that open a block", () => {
  it.each([
    "# Título",
    "- uno",
    "* uno",
    "1. uno",
    "2) dos",
    "> cita",
    "```",
    "| a | b |",
    "---",
    "2026. año",
    "texto\n- uno",
  ])("are told for «%j»", (said) => {
    expect(shapedBy(said)).toBe(true);
  });

  it.each(["texto suelto", "\\# no", "\\- no", "1\\. no", "#etiqueta", "-guion", "2026 año"])(
    "are not told for «%j»",
    (said) => {
      expect(shapedBy(said)).toBe(false);
    },
  );
});

describe("a paste that changed the shape", () => {
  it("is one that opened blocks its letters would not", () => {
    expect(reshaped("Hola\n\n- uno\n- dos\n", "Hola\\- uno\n\\- dos\n")).toBe(true);
  });

  it("is not one laid on a heading begun by hand, which stays a heading either way", () => {
    expect(reshaped("# 1. Introducción\n", "# 1\\. Introducción\n")).toBe(false);
  });
});

describe("a paste that became headings, lists or quotes", () => {
  it("offers its letters back as text, which lands them escaped and one step back takes away", async () => {
    const here = onPage();
    pasted("- uno\n- dos");
    await settled();
    expect(here.text).toMatch(/^- uno$/m);
    expect(here.told).toHaveLength(1);
    const [told] = here.told;
    expect(told.gone()).toBe(false);

    expect(told.asText()).toBe(true);
    expect(here.text).toContain("\\- uno\n\\- dos");
    expect(here.text).not.toMatch(/^- /m);
    expect(here.text).toContain("Segundo párrafo");
    expect(told.gone()).toBe(true);

    undone();
    expect(here.text).toBe(TWO);
  });

  it("lands a heading pasted in a sentence as its letters", async () => {
    const here = onPage();
    pasted("\n# Título\n");
    await settled();
    const [told] = here.told;
    expect(told.asText()).toBe(true);
    expect(here.text).toMatch(/^\\# Título$/m);
  });

  it("is not offered once anything else was written", async () => {
    const here = onPage();
    pasted("> cita");
    await settled();
    const [told] = here.told;
    here.text = `${here.text}más\n`;
    expect(told.gone()).toBe(true);
    const before = here.text;
    expect(told.asText()).toBe(false);
    expect(here.text).toBe(before);
  });

  it("is not offered for words that open nothing", async () => {
    const here = onPage();
    pasted("solo palabras");
    await settled();
    expect(here.text).toContain("solo palabras");
    expect(here.told).toHaveLength(0);
  });

  it("is not offered for a paste that brought its own formatting", async () => {
    const here = onPage();
    pasted("- dos", "<ul><li>dos</li></ul>");
    await settled();
    expect(here.told).toHaveLength(0);
  });
});
