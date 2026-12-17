import { afterEach, describe, expect, it } from "vitest";
import { heldClipboard, TISTY_MARKDOWN } from "../ui/clipboarding";
import { wired, worn } from "../ui/dressing";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

let writing: PageWriting | null = null;

afterEach(() => {
  writing?.stop();
  writing = null;
  document.documentElement.classList.remove("untitled");
  document.body.innerHTML = "";
});

const settled = () => new Promise((done) => setTimeout(done, 5));

const source = (formats: Record<string, string>) => ({
  getData: (kind: string) => formats[kind] ?? "",
});

describe("heldClipboard", () => {
  it("keeps the plain, html and Tisty markdown formats", () => {
    const held = heldClipboard(
      source({ "text/plain": "a", "text/html": "<b>a</b>", [TISTY_MARKDOWN]: "**a**" }),
    );
    expect(held.getData("text/plain")).toBe("a");
    expect(held.getData("text/html")).toBe("<b>a</b>");
    expect(held.getData(TISTY_MARKDOWN)).toBe("**a**");
  });

  it("answers an empty text for any other format", () => {
    const held = heldClipboard(source({ "text/plain": "a", "text/rtf": "rtf" }));
    expect(held.getData("text/rtf")).toBe("");
    expect(held.getData("image/png")).toBe("");
  });

  it("keeps the words after the source is gone", () => {
    const formats: Record<string, string> = { "text/plain": "a\tb\nc\td" };
    const held = heldClipboard(source(formats));
    for (const kind of Object.keys(formats)) delete formats[kind];
    expect(held.getData("text/plain")).toBe("a\tb\nc\td");
  });

  it("answers an empty text when the source throws", () => {
    const held = heldClipboard({
      getData: () => {
        throw new Error("gone");
      },
    });
    expect(held.getData("text/plain")).toBe("");
  });
});

const TSV = "Mes\tVentas\nEne\t10";
const WEBKIT_HTML =
  '<div>Mes<span class="Apple-tab-span" style="white-space:pre">\t</span>Ventas</div><div>Ene<span class="Apple-tab-span" style="white-space:pre">\t</span>10</div>';
const WEBKIT_PLAIN = "Mes\tVentasEne\t10";

const onPage = (seen: string[]) => {
  document.body.innerHTML = '<article class="page"></article>';
  const reach = {
    body: "",
    onDoc: () => {},
    onBegin: (at: number, seed: string, near: Element) => writing?.begin(at, seed, near),
  };
  worn(document, () => true, reach);
  wired(document, () => reach);
  let text = "";
  writing = writtenOn(document, {
    text: () => text,
    write: (next) => {
      text = next;
    },
    shown: () => {},
    redraw: () => {},
    near: () => Promise.reject(new Error("no core here")),
    dressed: () => {},
    translator: {
      fromHtml: async () => "",
      fromText: (plain) => {
        seen.push(plain);
        return Promise.resolve(plain);
      },
    },
    ask: () => {},
    blocks: () => {},
    acts: () => {},
  });
  document
    .querySelector(".page > h1[data-title]")
    ?.dispatchEvent(
      new MouseEvent("mousedown", { bubbles: true, cancelable: true, button: 0, clientY: 900 }),
    );
  for (const kind of ["mouseup", "click"])
    document
      .querySelector(".page > h1[data-title]")
      ?.dispatchEvent(
        new MouseEvent(kind, { bubbles: true, cancelable: true, button: 0, clientY: 900 }),
      );
  return () => text;
};

const sheet = () => document.querySelector(".page") as HTMLElement;

const pasteEvent = (formats: Record<string, string>) => {
  const event = new Event("paste", { bubbles: true, cancelable: true });
  Object.defineProperty(event, "clipboardData", { value: source(formats) });
  sheet().dispatchEvent(event);
};

const beforeInput = (formats: Record<string, string>) => {
  const event = new InputEvent("beforeinput", {
    inputType: "insertFromPaste",
    bubbles: true,
    cancelable: true,
  });
  Object.defineProperty(event, "getTargetRanges", { value: () => [] });
  Object.defineProperty(event, "dataTransfer", { value: source(formats) });
  sheet().dispatchEvent(event);
};

describe("a paste whose beforeinput carries what WebKit made", () => {
  it("reaches the translator with the tabbed text of the paste event", async () => {
    const seen: string[] = [];
    onPage(seen);
    pasteEvent({ "text/plain": TSV });
    beforeInput({ "text/html": WEBKIT_HTML, "text/plain": WEBKIT_PLAIN });
    await settled();
    expect(seen).toContain(TSV);
    expect(seen).not.toContain(WEBKIT_PLAIN);
  });

  it("uses the beforeinput's own data when no paste event came before", async () => {
    const seen: string[] = [];
    onPage(seen);
    beforeInput({ "text/plain": "Hola" });
    await settled();
    expect(seen).toContain("Hola");
  });

  it("hands the paste event's words once: a second beforeinput uses its own", async () => {
    const seen: string[] = [];
    onPage(seen);
    pasteEvent({ "text/plain": "primero" });
    beforeInput({ "text/plain": "x" });
    await settled();
    beforeInput({ "text/plain": "segundo" });
    await settled();
    expect(seen).toContain("primero");
    expect(seen).toContain("segundo");
  });

  it("drops the paste event's words after a tick", async () => {
    const seen: string[] = [];
    onPage(seen);
    pasteEvent({ "text/plain": "viejo" });
    await settled();
    beforeInput({ "text/plain": "nuevo" });
    await settled();
    expect(seen).toContain("nuevo");
    expect(seen).not.toContain("viejo");
  });
});
