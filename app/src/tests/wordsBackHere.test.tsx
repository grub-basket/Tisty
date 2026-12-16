import { act, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import type { PageWriting } from "../ui/pageWriting";
import { useWordsBackHere } from "../ui/sheetCaret";
import { WORDS_BACK } from "../ui/wordsBack";

const framed = () => {
  const frame = document.createElement("iframe");
  document.body.append(frame);
  const page = frame.contentDocument as Document;
  const sheet = page.createElement("div");
  sheet.className = "page";
  sheet.tabIndex = 0;
  const menu = page.createElement("button");
  page.body.append(sheet, menu);
  return { frame, page, sheet, menu };
};

const sent = async () => {
  window.dispatchEvent(new Event(WORDS_BACK));
  await act(async () => {});
};

describe("the keys given back to a sheet", () => {
  afterEach(() => {
    for (const frame of document.querySelectorAll("iframe")) frame.remove();
  });

  it("go back to the sheet when a control inside the page was drawn away with no caret left", async () => {
    const { frame, page, sheet, menu } = framed();
    const hands = { caretAt: () => null, placeAt: () => {} } as unknown as PageWriting;
    renderHook(() =>
      useWordsBackHere(undefined, {
        room: { current: null },
        shown: { current: frame.contentWindow },
        open: { current: null },
        pageWriter: { current: { hands } },
      }),
    );
    frame.focus();
    menu.focus();
    menu.remove();
    expect(page.activeElement).toBe(page.body);
    await sent();
    expect(page.activeElement).toBe(sheet);
  });

  it("leave a control inside the page that still holds them", async () => {
    const { frame, page, menu } = framed();
    const hands = { caretAt: () => null, placeAt: () => {} } as unknown as PageWriting;
    renderHook(() =>
      useWordsBackHere(undefined, {
        room: { current: null },
        shown: { current: frame.contentWindow },
        open: { current: null },
        pageWriter: { current: { hands } },
      }),
    );
    frame.focus();
    menu.focus();
    await sent();
    expect(page.activeElement).toBe(menu);
  });
});
