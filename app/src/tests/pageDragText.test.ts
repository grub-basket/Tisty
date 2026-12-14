import { afterEach, describe, expect, it } from "vitest";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

let writing: PageWriting | null = null;
const lost: string[] = [];

afterEach(() => {
  writing?.stop();
  writing = null;
  lost.length = 0;
  document.body.innerHTML = "";
  Reflect.deleteProperty(document, "caretRangeFromPoint");
});

const BODY = "# T\n\nuno dos tres\n\ncuatro cinco\n";
const PLACED =
  '<h1 data-at="0-4"><span data-src="2-3">T</span></h1>' +
  '<p data-at="5-18"><span data-src="5-17">uno dos tres</span></p>' +
  '<p data-at="19-32"><span data-src="19-31">cuatro cinco</span></p>';

const opened = () => {
  let text = BODY;
  document.body.innerHTML = `<article class="page">${PLACED}</article>`;
  writing = writtenOn(document, {
    text: () => text,
    write: (next) => {
      text = next;
    },
    shown: () => {},
    redraw: () => {},
    near: () => Promise.reject(new Error("no core here")),
    dressed: () => {},
    translator: { fromHtml: async () => "", fromText: async (plain) => plain },
    ask: () => {},
    blocks: () => {},
    acts: () => {},
    lost: (said) => {
      lost.push(said);
    },
  });
  writing.drawn();
  return () => text;
};

const nodeOf = (said: string) => {
  const walk = document.createTreeWalker(
    document.querySelector(".page") as Node,
    NodeFilter.SHOW_TEXT,
  );
  for (let node = walk.nextNode(); node; node = walk.nextNode())
    if ((node as Text).data === said) return node as Text;
  throw new Error(`no "${said}" on the page`);
};

const rangeIn = (node: Text, from: number, to: number) => {
  const range = document.createRange();
  range.setStart(node, from);
  range.setEnd(node, to);
  return range;
};

const chose = (range: Range) => {
  document.getSelection()?.removeAllRanges();
  document.getSelection()?.addRange(range);
  document.dispatchEvent(new Event("selectionchange"));
};

const asked = (inputType: string, reach: Range | null, plain: string | null = null) => {
  const event = new InputEvent("beforeinput", { inputType, bubbles: true, cancelable: true });
  Object.defineProperty(event, "getTargetRanges", { value: () => (reach ? [reach] : []) });
  if (plain !== null)
    Object.defineProperty(event, "dataTransfer", {
      value: {
        getData: (kind: string) => (kind === "text/plain" ? plain : ""),
        types: ["text/plain"],
        files: [],
        items: [],
      },
    });
  document.querySelector(".page")?.dispatchEvent(event);
  return event;
};

const nextTask = () => new Promise<void>((done) => setTimeout(done, 0));

const dosChosen = () => {
  const first = nodeOf("uno dos tres");
  const dos = rangeIn(first, 4, 7);
  chose(dos);
  return dos;
};

const atEndOfSecond = () => {
  const second = nodeOf("cuatro cinco");
  return rangeIn(second, second.length, second.length);
};

describe("words dragged inside the page", () => {
  it("move from where they were to where they are let go, with no warning", () => {
    const text = opened();
    const dos = dosChosen();
    const target = atEndOfSecond();
    asked("deleteByDrag", dos);
    asked("insertFromDrop", target, "dos");
    expect(text()).toBe("# T\n\nuno  tres\n\ncuatro cincodos\n");
    expect(lost).toEqual([]);
  });

  it("are undone in one step", () => {
    const text = opened();
    const dos = dosChosen();
    const target = atEndOfSecond();
    asked("deleteByDrag", dos);
    asked("insertFromDrop", target, "dos");
    expect(text()).toBe("# T\n\nuno  tres\n\ncuatro cincodos\n");
    asked("historyUndo", null);
    expect(text()).toBe(BODY);
  });

  it("are not deleted when nothing is let down after them", () => {
    const text = opened();
    const dos = dosChosen();
    const event = asked("deleteByDrag", dos);
    expect(event.defaultPrevented).toBe(true);
    expect(text()).toBe(BODY);
    expect(lost).toEqual([]);
  });

  it("from another app are written where they are let go, not where the caret was", async () => {
    const text = opened();
    const uno = nodeOf("uno dos tres");
    chose(rangeIn(uno, 1, 1));
    asked("insertFromDrop", atEndOfSecond(), "ajeno");
    await expect.poll(text).toBe("# T\n\nuno dos tres\n\ncuatro cincoajeno\n");
    expect(lost).toEqual([]);
  });

  it("are not moved when they are let down after the task that took them ended", async () => {
    const text = opened();
    const dos = dosChosen();
    const target = atEndOfSecond();
    asked("deleteByDrag", dos);
    await nextTask();
    expect(text()).toBe(BODY);
    asked("insertFromDrop", target, "dos");
    await expect.poll(text).toBe("# T\n\nuno dos tres\n\ncuatro cincodos\n");
    expect(lost).toEqual([]);
  });

  const letGoAtEnd = () => {
    const target = atEndOfSecond();
    Object.defineProperty(document, "caretRangeFromPoint", {
      configurable: true,
      value: () => target,
    });
    const drop = new Event("drop", { bubbles: true, cancelable: true });
    Object.defineProperty(drop, "clientX", { value: 10 });
    Object.defineProperty(drop, "clientY", { value: 20 });
    document.querySelector(".page")?.dispatchEvent(drop);
  };

  it("move to where the drop was let go when the browser aims it at the words dragged", () => {
    const text = opened();
    const dos = dosChosen();
    letGoAtEnd();
    asked("deleteByDrag", dos);
    asked("insertFromDrop", dos, "dos");
    expect(text()).toBe("# T\n\nuno  tres\n\ncuatro cincodos\n");
    expect(lost).toEqual([]);
  });

  it("from another app are written where the drop was let go, not at the range aimed", async () => {
    const text = opened();
    const dos = dosChosen();
    letGoAtEnd();
    asked("insertFromDrop", dos, "ajeno");
    await expect.poll(text).toBe("# T\n\nuno dos tres\n\ncuatro cincoajeno\n");
    expect(lost).toEqual([]);
  });

  it("are neither moved, pasted nor deleted when the drag took other words than the chosen", async () => {
    const text = opened();
    const first = nodeOf("uno dos tres");
    chose(rangeIn(first, 0, 3));
    const target = atEndOfSecond();
    asked("deleteByDrag", rangeIn(first, 4, 7));
    asked("insertFromDrop", target, "dos");
    await nextTask();
    await nextTask();
    expect(text()).toBe(BODY);
    expect(lost).toEqual([]);
  });
});
