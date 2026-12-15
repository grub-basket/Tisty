import { act, fireEvent, render, screen } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, describe, expect, it } from "vitest";
import { t } from "../locales";
import { usePageFinder } from "../ui/PageFinder";
import { pageSeeker, rangesIn, spansIn } from "../ui/pageSeeking";
import { findAsked } from "../ui/wholeKeys";

afterEach(() => {
  document.body.innerHTML = "";
});

const sheetOf = (html: string) => {
  document.body.innerHTML = `<article class="page">${html}</article>`;
  return document.querySelector(".page") as Element;
};

describe("words sought in a text", () => {
  it("are found with no case and no accent", () => {
    expect(spansIn("La Acción y la accion", "acción")).toEqual([
      [3, 9],
      [15, 21],
    ]);
  });

  it("are found past a letter written as two", () => {
    const text = "éxito y éxito";
    expect(spansIn(text, "exito").map(([from, to]) => text.slice(from, to))).toEqual([
      "éxito",
      "éxito",
    ]);
  });

  it("take in the accent written after the last letter", () => {
    const text = "cafe\u0301 solo";
    const [[from, to]] = spansIn(text, "cafe");
    expect(text.slice(from, to)).toBe("cafe\u0301");
  });

  it("find nothing for blank words", () => {
    expect(spansIn("hola", "  ")).toEqual([]);
  });
});

describe("words sought on a page", () => {
  it("are found across bold and plain within a block", () => {
    const sheet = sheetOf("<p>Hola <b>mun</b>do</p>");
    const [range] = rangesIn(sheet, "hola mundo");
    expect(range.toString()).toBe("Hola mundo");
  });

  it("are never found across two blocks", () => {
    const sheet = sheetOf("<p>Hola</p><p>mundo</p>");
    expect(rangesIn(sheet, "holamundo")).toHaveLength(0);
    expect(rangesIn(sheet, "mundo")).toHaveLength(1);
  });

  it("step round from the last find to the first, and the shown one becomes the choice", () => {
    const sheet = sheetOf("<p>uno dos</p><p>dos tres</p>");
    const seeker = pageSeeker(sheet);
    expect(seeker.seek("dos")).toEqual({ at: 1, of: 2 });
    expect(seeker.step(1)).toEqual({ at: 2, of: 2 });
    expect(seeker.step(1)).toEqual({ at: 1, of: 2 });
    expect(seeker.step(-1)).toEqual({ at: 2, of: 2 });
    seeker.done(true);
    expect(document.getSelection()?.toString()).toBe("dos");
    expect(document.getSelection()?.anchorNode?.textContent).toBe("dos tres");
  });

  it("are found again when the page changes under them", () => {
    const sheet = sheetOf("<p>uno</p>");
    const seeker = pageSeeker(sheet);
    expect(seeker.seek("uno")).toEqual({ at: 1, of: 1 });
    sheet.innerHTML = "<p>uno</p><p>uno</p>";
    expect(seeker.again()).toEqual({ at: 1, of: 2 });
  });
});

describe("the find key", () => {
  const key = (init: KeyboardEventInit) => new KeyboardEvent("keydown", { key: "f", ...init });

  it("is Ctrl+F alone", () => {
    expect(findAsked(key({ ctrlKey: true }))).toBe(true);
    expect(findAsked(key({ ctrlKey: true, shiftKey: true }))).toBe(false);
    expect(findAsked(key({ ctrlKey: true, altKey: true }))).toBe(false);
    expect(findAsked(key({}))).toBe(false);
  });
});

function Sheet({ name, words }: { readonly name: string; readonly words: string }) {
  const room = useRef<HTMLDivElement>(null);
  const finder = usePageFinder(
    room,
    () => window,
    () => null,
  );
  return (
    <div ref={room} data-testid={name} tabIndex={-1}>
      {finder}
      <article className="page">
        <p>{words}</p>
      </article>
    </div>
  );
}

const pressFind = () => {
  const event = new KeyboardEvent("keydown", {
    key: "f",
    code: "KeyF",
    ctrlKey: true,
    bubbles: true,
    cancelable: true,
  });
  act(() => {
    window.dispatchEvent(event);
  });
  return event;
};

describe("Tisty's own search", () => {
  it("opens on Ctrl+F in place of the engine's bar, counts the finds and closes on Escape", () => {
    render(<Sheet name="one" words="dos y dos" />);
    const asked = pressFind();
    expect(asked.defaultPrevented).toBe(true);
    const field = screen.getByRole("searchbox", { name: t("seekPage") });
    expect(document.activeElement).toBe(field);

    fireEvent.change(field, { target: { value: "dos" } });
    expect(screen.getByText("1 of 2")).toBeTruthy();
    fireEvent.keyDown(field, { key: "Enter" });
    expect(screen.getByText("2 of 2")).toBeTruthy();
    fireEvent.keyDown(field, { key: "Enter", shiftKey: true });
    expect(screen.getByText("1 of 2")).toBeTruthy();

    fireEvent.change(field, { target: { value: "tres" } });
    expect(screen.getByText(t("seekNone"))).toBeTruthy();

    fireEvent.keyDown(field, { key: "Escape" });
    expect(screen.queryByRole("searchbox")).toBeNull();
  });

  it("opens only on the sheet that holds the focus", () => {
    render(
      <>
        <Sheet name="one" words="uno" />
        <Sheet name="two" words="dos" />
      </>,
    );
    act(() => {
      screen.getByTestId("one").focus();
    });
    pressFind();
    const fields = screen.getAllByRole("searchbox");
    expect(fields).toHaveLength(1);
    expect(screen.getByTestId("one").contains(fields[0])).toBe(true);
  });

  it("stays shut while a dialog over the sheet holds the focus", () => {
    render(
      <>
        <Sheet name="one" words="uno" />
        <div role="dialog">
          <input aria-label="palette" />
        </div>
      </>,
    );
    act(() => {
      screen.getByLabelText("palette").focus();
    });
    expect(pressFind().defaultPrevented).toBe(true);
    expect(screen.queryByRole("searchbox")).toBeNull();
  });

  it("chooses the words again when asked again with the search open", () => {
    render(<Sheet name="one" words="uno" />);
    pressFind();
    const field = screen.getByRole("searchbox") as HTMLInputElement;
    fireEvent.change(field, { target: { value: "uno" } });
    act(() => {
      field.blur();
    });
    pressFind();
    expect(document.activeElement).toBe(field);
    expect(field.selectionStart).toBe(0);
    expect(field.selectionEnd).toBe(3);
  });
});
