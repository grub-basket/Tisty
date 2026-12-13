import { afterEach, describe, expect, it, vi } from "vitest";
import { edited } from "../../src/edit/blocking";
import type { Hosted } from "../../src/edit/hosted";

const OWN = "text/x-tisty-markdown";

const host = (fromHtml: Hosted["fromHtml"], fromText: Hosted["fromText"]): Hosted => ({
  say: (word) => word,
  tableEditNear: () => Promise.reject(new Error("no table here")),
  fromHtml,
  fromText,
});

const editors: { leave: () => void }[] = [];

afterEach(() => {
  for (const one of editors.splice(0)) one.leave();
  document.body.innerHTML = "";
});

const opened = (said: string, owner: Hosted) => {
  const block = document.createElement("p");
  block.textContent = said;
  document.body.append(block);
  const editing = edited(
    owner,
    block,
    said,
    () => {},
    () => {},
  );
  editors.push(editing);
  return editing.view;
};

const pastedOn = (view: { contentDOM: HTMLElement }, faces: Record<string, string>) => {
  const event = new Event("paste", { bubbles: true, cancelable: true });
  Object.defineProperty(event, "clipboardData", {
    value: { files: [], getData: (kind: string) => faces[kind] ?? "" },
  });
  view.contentDOM.dispatchEvent(event);
  return event;
};

const settled = () => new Promise((done) => setTimeout(done, 0));

describe("a paste in the Markdown view", () => {
  it("lands Tisty's own Markdown as written and asks nobody to translate", async () => {
    const fromHtml = vi.fn(async () => "HTML");
    const fromText = vi.fn(async () => "TEXT");
    const view = opened("", host(fromHtml, fromText));
    const event = pastedOn(view, {
      [OWN]: "**Hola** [sitio](https://x.y)",
      "text/plain": "Hola sitio",
      "text/html": "<p><b>Hola</b> sitio</p>",
    });
    await settled();
    expect(view.state.doc.toString()).toBe("**Hola** [sitio](https://x.y)");
    expect(event.defaultPrevented).toBe(true);
    expect(fromHtml).not.toHaveBeenCalled();
    expect(fromText).not.toHaveBeenCalled();
  });

  it("lands its lines with LF when they came with CRLF", async () => {
    const view = opened("", host(vi.fn(), vi.fn()));
    pastedOn(view, { [OWN]: "uno\r\ndos" });
    await settled();
    expect(view.state.doc.toString()).not.toContain("\r");
    expect(view.state.doc.toString()).toContain("uno");
    expect(view.state.doc.toString()).toContain("dos");
  });

  it("still goes through the html translation when there is no own type", async () => {
    const fromHtml = vi.fn(async () => "**traducido**");
    const fromText = vi.fn(async () => "TEXT");
    const view = opened("", host(fromHtml, fromText));
    pastedOn(view, { "text/plain": "traducido", "text/html": "<p><b>traducido</b></p>" });
    await settled();
    expect(fromHtml).toHaveBeenCalledWith("<p><b>traducido</b></p>");
    expect(fromText).not.toHaveBeenCalled();
    expect(view.state.doc.toString()).toBe("**traducido**");
  });

  it("translates nothing for a plain paste of words with no own type", async () => {
    const fromHtml = vi.fn(async () => "HTML");
    const fromText = vi.fn(async () => "TEXT");
    const view = opened("", host(fromHtml, fromText));
    pastedOn(view, { "text/plain": "solo palabras" });
    await settled();
    expect(fromHtml).not.toHaveBeenCalled();
    expect(fromText).not.toHaveBeenCalled();
  });
});

describe("a paste in the Markdown view when the host reads pastes", () => {
  const reading = (pasted: NonNullable<Hosted["pasted"]>): Hosted => ({
    ...host(vi.fn(), vi.fn()),
    pasted,
  });
  const keyed = (view: { contentDOM: HTMLElement }, init: KeyboardEventInit) =>
    view.contentDOM.dispatchEvent(
      new KeyboardEvent("keydown", { bubbles: true, cancelable: true, ...init }),
    );

  it("asks the host with the clipboard and lands what it answers", async () => {
    const pasted = vi.fn<NonNullable<Hosted["pasted"]>>(async () => "**hecho**");
    const view = opened("", reading(pasted));
    const event = pastedOn(view, { "text/plain": "hecho", "text/html": "<b>hecho</b>" });
    await settled();
    expect(event.defaultPrevented).toBe(true);
    expect(pasted).toHaveBeenCalledTimes(1);
    const [data, how] = pasted.mock.calls[0];
    expect(data.getData("text/html")).toBe("<b>hecho</b>");
    expect(how).toEqual({ coded: false, plainly: false });
    expect(view.state.doc.toString()).toBe("**hecho**");
  });

  it("says it was pasted inside code when the caret is in a fenced block", async () => {
    const pasted = vi.fn<NonNullable<Hosted["pasted"]>>(async () => "letras");
    const view = opened("```\n\n```", reading(pasted));
    view.dispatch({ selection: { anchor: 4 } });
    pastedOn(view, { "text/plain": "letras" });
    await settled();
    expect(pasted.mock.calls[0][1]).toEqual({ coded: true, plainly: false });
    expect(view.state.doc.toString()).toBe("```\nletras\n```");
  });

  it("asks for no formatting after Ctrl+Shift+V, for that paste only", async () => {
    const pasted = vi.fn<NonNullable<Hosted["pasted"]>>(async () => "x");
    const view = opened("", reading(pasted));
    keyed(view, { key: "V", code: "KeyV", ctrlKey: true, shiftKey: true });
    pastedOn(view, { "text/plain": "a" });
    pastedOn(view, { "text/plain": "b" });
    await settled();
    expect(pasted.mock.calls[0][1]).toEqual({ coded: false, plainly: true });
    expect(pasted.mock.calls[1][1]).toEqual({ coded: false, plainly: false });
  });

  it("does not ask for no formatting after a plain Ctrl+V", async () => {
    const pasted = vi.fn<NonNullable<Hosted["pasted"]>>(async () => "x");
    const view = opened("", reading(pasted));
    keyed(view, { key: "v", code: "KeyV", ctrlKey: true });
    pastedOn(view, { "text/plain": "a" });
    await settled();
    expect(pasted.mock.calls[0][1]).toEqual({ coded: false, plainly: false });
  });

  it("lays lines read as they were copied where the caret is, opening no block around them", async () => {
    const view = opened(
      "- uno tres",
      reading(async (data) => data.getData("text/plain")),
    );
    view.dispatch({ selection: { anchor: 6 } });
    pastedOn(view, { "text/plain": "a\nb " });
    await settled();
    expect(view.state.doc.toString()).toBe("- uno a\nb tres");
  });

  it("reads a paste inside a span of code as the page does, not as code", async () => {
    const pasted = vi.fn<NonNullable<Hosted["pasted"]>>(async () => "x");
    const view = opened("`ab`", reading(pasted));
    view.dispatch({ selection: { anchor: 2 } });
    pastedOn(view, { "text/plain": "x" });
    await settled();
    expect(pasted.mock.calls[0][1]).toEqual({ coded: false, plainly: false });
  });

  it("lands the plain text when the host refuses", async () => {
    const view = opened(
      "",
      reading(() => Promise.reject(new Error("no"))),
    );
    pastedOn(view, { "text/plain": "solo letras", "text/html": "<b>x</b>" });
    await settled();
    expect(view.state.doc.toString()).toBe("solo letras");
  });
});
