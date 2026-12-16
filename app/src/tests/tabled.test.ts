import { describe, expect, it, vi } from "vitest";
import { went } from "../ui/paging";
import {
  beside,
  type CellAsked,
  cellMenus,
  cellOf,
  dragging,
  dressedTable,
  headsNamed,
  type Leaving,
  nthOf,
  rowsShown,
  tableClicked,
  tabled,
  tablePlace,
  typeSaid,
  typing,
  viewed,
  wordNear,
} from "../ui/tabled";

const TABLE = `<div class="table" data-at="0-90"><table><thead><tr><th scope="col">Servicio</th><th scope="col" data-type="select">Categoría</th><th scope="col" data-type="date">Cobro</th><th scope="col" data-type="check">Activa</th></tr></thead><tbody>
<tr><td>Spotify</td><td data-key="música">Música</td><td data-key="2026-11-14">2026-11-14</td><td data-key="1">✓</td></tr>
<tr><td>Netflix</td><td data-key="video">Video</td><td data-key="2026-01-03">2026-01-03</td><td data-key="0"></td></tr>
<tr><td>Duolingo</td><td data-key="educación">Educación</td><td data-amiss>pronto</td><td data-key="1">✓</td></tr>
</tbody></table></div>`;

const page = (html = TABLE): Document => {
  const made = document.implementation.createHTMLDocument("");
  made.body.innerHTML = `<article class="page">${html}</article>`;
  return made;
};

const dressed = (): Document => {
  const made = page();
  tabled(made);
  return made;
};

describe("a table dressed to be written in place", () => {
  it("gets a menu on each head, a grip on each row and a way to add one, once", () => {
    const made = dressed();
    tabled(made);
    const box = made.querySelector(".table") as HTMLElement;

    expect(box.classList.contains("dressed")).toBe(true);
    expect(box.querySelectorAll('th > button[data-act="column"]')).toHaveLength(4);
    expect(box.querySelector('th button[data-act="column"]')?.getAttribute("aria-label")).toBe(
      "Column menu: Servicio",
    );
    expect(
      Array.from(box.querySelectorAll<HTMLElement>(".row-grip")).map((one) => one.dataset.row),
    ).toEqual(["0", "1", "2"]);
    expect(box.querySelectorAll(".row-add")).toHaveLength(1);
    expect(box.querySelectorAll(".table-bar")).toHaveLength(1);
    expect(box.querySelector("th")?.getAttribute("aria-sort")).toBe("none");
  });

  it("opens a head with no name to be named instead of sorting by it", () => {
    const made = page(TABLE.replace('<th scope="col">Servicio</th>', '<th scope="col"></th>'));
    tabled(made);
    const head = made.querySelector("th") as HTMLElement;

    expect(tableClicked(head)).toEqual({ act: "cell", row: -1, column: 0 });
  });

  it("knows a cell, a head and a click that is none of its own", () => {
    const made = dressed();
    const cell = cellOf(made, 0, 1, 2) as HTMLElement;
    const head = made.querySelectorAll("th")[1] as HTMLElement;

    expect(tableClicked(cell)).toEqual({ act: "cell", row: 1, column: 2 });
    expect(tableClicked(head)).toEqual({ act: "sort", row: -1, column: 1 });
    expect(tableClicked(page().querySelector("td") as Element)).toBeNull();
    expect(went(cell, false)).toMatchObject({
      kind: "table",
      at: [0, 90],
      act: "cell",
      row: 1,
      column: 2,
    });
    const grip = made.querySelector<HTMLElement>(".row-grip") as HTMLElement;
    expect(went(grip, false)).toMatchObject({ kind: "table", act: "row", row: 0, column: -1 });
    const more = made.querySelectorAll<HTMLElement>('button[data-act="column"]')[3];
    expect(went(more, false)).toMatchObject({ kind: "table", act: "column", column: 3 });
  });

  it("finds a table by where it sits in the text", () => {
    const made = dressed();
    expect(nthOf(made, [0, 90])).toBe(0);
    expect(nthOf(made, [1, 90])).toBe(-1);
    expect(tablePlace(made, 0)).toEqual([0, 90]);
    expect(tablePlace(made, 3)).toBeNull();
    expect(cellOf(made, 0, -1, 1)?.textContent).toContain("Categoría");
    expect(cellOf(made, 5, 0, 0)).toBeNull();
  });
});

describe("a table shown on screen only", () => {
  it("lays its rows in the order asked and says so above it", () => {
    const made = dressed();
    viewed(
      made,
      0,
      { sort: { column: 2, down: false, order: [1, 0, 2] }, filters: [] },
      "2026-10-27",
    );

    expect(rowsShown(made, 0)).toEqual([1, 0, 2]);
    expect(made.querySelectorAll("th")[2].getAttribute("aria-sort")).toBe("ascending");
    const bar = made.querySelector<HTMLElement>(".table-bar") as HTMLElement;
    expect(bar.hidden).toBe(false);
    expect(bar.textContent).toContain("Sorted by Cobro, on screen only");
    expect(bar.querySelector('[data-act="keep"]')).not.toBeNull();

    viewed(made, 0, undefined, "2026-10-27");
    expect(rowsShown(made, 0)).toEqual([0, 1, 2]);
    expect(bar.hidden).toBe(true);
  });

  // One filter per line: the column, what it keeps, then the rows left on screen.
  const FILTERS = `
0 has net        => 1
1 is música      => 0
3 yes            => 0 2
3 no             => 1
2 soon           => 0
2 past           => 1
`;

  it("hides the rows a filter leaves out and keeps the rest in place", () => {
    for (const line of FILTERS.trim().split("\n")) {
      const [asked, left] = line.split("=>").map((one) => one.trim());
      const [column, kind, said = ""] = asked.split(/\s+/);
      const made = dressed();
      viewed(
        made,
        0,
        {
          filters: [{ column: Number(column), kind: kind as never, said, label: `${kind}` }],
        },
        "2026-10-27",
      );
      expect(rowsShown(made, 0).join(" "), line).toBe(left);
      expect(made.querySelector('.table-chip [data-act="unfilter"]'), line).not.toBeNull();
    }
  });
});

describe("writing in a cell", () => {
  it("ends as the key that left it says, with what was written", () => {
    // One key per line, then how the writing ended.
    const KEYS = `
Enter           => enter
Escape          => cancel
Tab             => tab
shift+Tab       => back
alt+ArrowUp     => up
alt+ArrowDown   => down
`;
    for (const line of KEYS.trim().split("\n")) {
      const [key, how] = line.split("=>").map((one) => one.trim());
      const made = dressed();
      const cell = cellOf(made, 0, 0, 0) as HTMLElement;
      const done = vi.fn();
      const input = typing(cell, "Spotify", "Cell", done);
      input.value = "Tidal";
      const [mods, name] = key.includes("+") ? key.split("+") : ["", key];
      input.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: name,
          shiftKey: mods === "shift",
          altKey: mods === "alt",
          bubbles: true,
        }),
      );
      expect(done, line).toHaveBeenCalledWith("Tidal", how as Leaving);
      expect(cell.querySelector(".table-input"), line).toBeNull();
    }
  });

  it("leaves a cell of the rows downward with the arrow and out with Ctrl+Enter, and a filter's cell does not", () => {
    for (const [inRows, key, mods, how] of [
      [true, "ArrowDown", {}, "below"],
      [true, "Enter", { ctrlKey: true }, "out"],
      [true, "ArrowDown", { altKey: true }, "down"],
      [false, "ArrowDown", {}, undefined],
      [false, "Enter", { ctrlKey: true }, "enter"],
    ] as const) {
      const made = dressed();
      const done = vi.fn();
      const input = typing(cellOf(made, 0, 0, 0) as HTMLElement, "a", "Cell", done, inRows);
      input.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, ...mods }));
      const said = `${inRows} ${key} ${JSON.stringify(mods)}`;
      if (how) expect(done, said).toHaveBeenCalledWith("a", how);
      else expect(done, said).not.toHaveBeenCalled();
    }
  });

  it("does not take ArrowDown with Shift held as a way below", () => {
    const done = vi.fn();
    const input = typing(cellOf(dressed(), 0, 0, 0) as HTMLElement, "a", "Cell", done, true);
    input.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", shiftKey: true }));
    expect(done).not.toHaveBeenCalled();
  });

  it("leaves the cell when it loses the focus, and only once", () => {
    const made = dressed();
    const done = vi.fn();
    const input = typing(cellOf(made, 0, 0, 0) as HTMLElement, "x", "Cell", done);
    input.dispatchEvent(new FocusEvent("blur"));
    input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter" }));
    input.dispatchEvent(new KeyboardEvent("keydown", { key: "a" }));
    expect(done).toHaveBeenCalledTimes(1);
    expect(done).toHaveBeenCalledWith("x", "blur");
  });

  // From a row and column, how the writing ended, then where the caret goes next.
  const NEXT = `
0 0 tab    => 0 1
0 3 tab    => 1 0
2 3 tab    => new
0 1 back   => 0 0
1 0 back   => 0 3
0 0 back   => none
0 2 enter  => 1 2
2 2 enter  => none
1 1 blur   => none
`;

  it("moves on as a spreadsheet does, among the rows shown", () => {
    for (const line of NEXT.trim().split("\n")) {
      const [from, to] = line.split("=>").map((one) => one.trim());
      const [row, column, how] = from.split(/\s+/);
      const next = beside([0, 1, 2], 4, Number(row), Number(column), how as Leaving);
      const said = next === null ? "none" : next === "new" ? "new" : `${next.row} ${next.column}`;
      expect(said, line).toBe(to);
    }
    expect(beside([0, 1, 2], 4, 0, 2, "below")).toEqual({ row: 1, column: 2 });
    expect(beside([0, 1, 2], 4, 2, 2, "below")).toBeNull();
    expect(beside([0, 1, 2], 4, 1, 2, "out")).toBeNull();
    expect(beside([2, 0, 1], 4, 2, 0, "enter")).toEqual({ row: 0, column: 0 });
    expect(beside([2, 0, 1], 4, -1, 3, "enter")).toEqual({ row: 2, column: 3 });
  });
});

describe("a row dragged by its grip", () => {
  it("lands on the row under the pointer, and a small slip is a click", () => {
    const made = dressed();
    const rows = Array.from(made.querySelectorAll<HTMLElement>("tbody > tr"));
    rows.forEach((one, at) => {
      one.getBoundingClientRect = () => ({ top: at * 40, bottom: at * 40 + 40 }) as DOMRect;
    });
    const moved = vi.fn();
    dragging(made, (box, from, to) => moved(box.dataset.at, from, to));
    const grip = made.querySelectorAll<HTMLElement>(".row-grip")[0];
    const pointer = (type: string, y: number, target: EventTarget = made) =>
      target.dispatchEvent(new MouseEvent(type, { bubbles: true, clientY: y, button: 0 }));

    const marks = () =>
      rows.map((one) =>
        ["row-dragged", "row-landing-above", "row-landing-below"]
          .filter((name) => one.classList.contains(name))
          .join(" "),
      );
    pointer("pointerdown", 10, grip);
    pointer("pointermove", 95);
    expect(marks()).toEqual(["row-dragged", "", "row-landing-below"]);
    pointer("pointerup", 95);
    expect(moved).toHaveBeenCalledWith("0-90", 0, 2);
    expect(marks()).toEqual(["", "", ""]);

    moved.mockClear();
    pointer("pointerdown", 90, made.querySelectorAll<HTMLElement>(".row-grip")[2]);
    pointer("pointermove", 20);
    expect(marks()).toEqual(["row-landing-above", "", "row-dragged"]);
    pointer("pointerup", 20);
    expect(moved).toHaveBeenCalledWith("0-90", 2, 0);

    moved.mockClear();
    pointer("pointerdown", 10, grip);
    pointer("pointermove", 12);
    pointer("pointerup", 12);
    expect(moved).not.toHaveBeenCalled();

    pointer("pointerdown", 10, grip);
    pointer("pointermove", 95);
    pointer("pointercancel", 95);
    expect(marks()).toEqual(["", "", ""]);
    pointer("pointerup", 95);
    expect(moved).not.toHaveBeenCalled();
  });
});

describe("a click around a table written in place", () => {
  it("opens neither the cell nor the Markdown when it falls on the bar or beside the cells", () => {
    const made = dressed();
    viewed(
      made,
      0,
      { sort: { column: 0, down: false, order: [0, 1, 2] }, filters: [] },
      "2026-10-27",
    );
    const said = made.querySelector(".table-bar > span") as Element;
    expect(went(said, false)).toBeNull();
    expect(went(made.querySelector(".table") as Element, false)).toBeNull();
    expect(
      went(made.querySelector("tfoot td") ?? (made.querySelector(".table") as Element), false),
    ).toBeNull();
  });

  it("still opens a picture held in a cell", () => {
    const made = page(
      TABLE.replace("<td>Spotify</td>", '<td><img src="plano-0006bf09.png" alt="plano"></td>'),
    );
    tabled(made);
    expect(went(made.querySelector("td img") as Element, false)).toEqual({
      kind: "picture",
      nth: 0,
    });
  });

  it("keeps what is typed in a cell from the page's own shortcuts", () => {
    const made = dressed();
    const heard = vi.fn();
    made.addEventListener("keydown", heard);
    const input = typing(cellOf(made, 0, 0, 0) as HTMLElement, "x", "Cell", () => {});
    input.dispatchEvent(new KeyboardEvent("keydown", { key: "b", ctrlKey: true, bubbles: true }));
    input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
    expect(heard).not.toHaveBeenCalled();
  });
});

const NESTED = `<ul data-at="0-150"><li data-at="0-63"><p data-at="2-12"><span data-src="2-6">uno</span></p><div class="table" data-at="15-63"><table><thead><tr><th scope="col">norte</th><th scope="col">sur</th></tr></thead><tbody><tr><td>lejos</td><td>cerca</td></tr></tbody></table></div></li></ul>
<blockquote data-at="150-211"><p data-at="152-157"><span data-src="152-156">cita</span></p><div class="table" data-at="161-211"><table><thead><tr><th scope="col">este</th><th scope="col">oeste</th></tr></thead><tbody><tr><td>arriba</td><td>abajo</td></tr></tbody></table></div></blockquote>`;

describe("a table inside a list item or a quote", () => {
  it("is dressed and written in place by its own place, as one at the top of the page", () => {
    const made = page(`${TABLE}${NESTED}`);
    tabled(made);
    expect(
      Array.from(made.querySelectorAll(".table.dressed"), (one) => one.getAttribute("data-at")),
    ).toEqual(["0-90", "15-63", "161-211"]);
    expect(nthOf(made, [15, 63])).toBe(1);
    expect(tablePlace(made, 2)).toEqual([161, 211]);
    const cell = cellOf(made, 1, 0, 1) as HTMLElement;
    expect(cell.textContent).toBe("cerca");
    expect(went(cell, false)).toMatchObject({
      kind: "table",
      at: [15, 63],
      act: "cell",
      row: 0,
      column: 1,
    });
    const quoted = cellOf(made, 2, 0, 0) as HTMLElement;
    expect(went(quoted, false)).toMatchObject({ kind: "table", at: [161, 211], row: 0, column: 0 });
    const grip = made.querySelectorAll<HTMLElement>(".row-grip")[3] as HTMLElement;
    expect(went(grip, false)).toMatchObject({ kind: "table", at: [15, 63], act: "row", row: 0 });
    const adding = made.querySelectorAll<HTMLElement>(".row-add")[2] as HTMLElement;
    expect(went(adding, false)).toMatchObject({ kind: "table", at: [161, 211], act: "rowAdd" });
    expect(went(made.querySelectorAll(".table")[1] as Element, false)).toBeNull();
  });
});

const MONEY = TABLE.replace(
  '<th scope="col">Servicio</th>',
  '<th scope="col" data-type="money" data-currency="CLP">Servicio</th>',
);

describe("the type shown in a head", () => {
  it("says the type and, for money, its currency", () => {
    const head = (type: string, currency = "") => {
      const made = page(
        `<table><thead><tr><th data-type="${type}" data-currency="${currency}"></th></tr></thead></table>`,
      );
      return typeSaid(made.querySelector("th") as HTMLElement);
    };
    expect(head("date")).toBe("Date");
    expect(head("money", "CLP")).toBe("Money · CLP");
    expect(head("money")).toBe("Money");
    expect(head("number", "CLP")).toBe("Number");
    expect(head("")).toBe("");
    expect(head("nonsense")).toBe("");
  });

  it("is a mark of its own in each typed head, left out of the head's name", () => {
    const made = page(MONEY);
    tabled(made);
    const heads = Array.from(made.querySelectorAll("th"));
    expect(heads[0].querySelector(".col-type")?.textContent).toBe("Money · CLP");
    expect(heads[0].querySelector(".col-type")?.getAttribute("aria-hidden")).toBe("true");
    expect(heads[1].querySelector(".col-type")?.textContent).toBe("Choice");
    expect(heads[0].querySelector('[data-act="column"]')?.getAttribute("aria-label")).toBe(
      "Servicio column menu, Money · CLP",
    );
    expect(headsNamed(made, 0)).toEqual(["Servicio", "Categoría", "Cobro", "Activa"]);
  });

  it("is no mark in a head with no type, which keeps the plain menu label", () => {
    const made = dressed();
    const head = made.querySelector("th") as HTMLElement;
    expect(head.querySelector(".col-type")).toBeNull();
    expect(head.querySelector('[data-act="column"]')?.getAttribute("aria-label")).toBe(
      "Column menu: Servicio",
    );
  });
});

describe("a cell asking for its menu from its keys", () => {
  it("ends on Alt+Enter and opens the menu, and on no other Enter", () => {
    for (const init of [
      { ctrlKey: true, altKey: true },
      { altKey: true, metaKey: true },
    ]) {
      const menu = vi.fn();
      const input = typing(
        cellOf(dressed(), 0, 0, 0) as HTMLElement,
        "x",
        "Cell",
        vi.fn(),
        false,
        menu,
      );
      input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", ...init }));
      expect(menu).not.toHaveBeenCalled();
    }
    const done = vi.fn();
    const menu = vi.fn();
    const input = typing(
      cellOf(dressed(), 0, 0, 0) as HTMLElement,
      "Spotify",
      "Cell",
      done,
      false,
      menu,
    );
    const alt = new KeyboardEvent("keydown", { key: "Enter", altKey: true, cancelable: true });
    input.dispatchEvent(alt);
    expect(alt.defaultPrevented).toBe(true);
    expect(done).toHaveBeenCalledTimes(1);
    expect(done).toHaveBeenCalledWith("Spotify", "blur");
    expect(menu).toHaveBeenCalledTimes(1);
  });

  it("takes Alt+Enter as a plain Enter when there is no menu to open", () => {
    const done = vi.fn();
    const input = typing(cellOf(dressed(), 0, 0, 0) as HTMLElement, "x", "Cell", done);
    input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", altKey: true }));
    expect(done).toHaveBeenCalledWith("x", "enter");
  });

  it("stays open while the focus goes into the cell's bar, and ends when it goes anywhere else", () => {
    const made = dressed();
    const bar = made.createElement("div");
    bar.className = "cell-bar";
    const button = made.createElement("button");
    bar.append(button);
    made.body.append(bar);
    const done = vi.fn();
    const input = typing(cellOf(made, 0, 0, 0) as HTMLElement, "x", "Cell", done);
    input.dispatchEvent(new FocusEvent("blur", { relatedTarget: button }));
    expect(done).not.toHaveBeenCalled();
    input.dispatchEvent(new FocusEvent("blur", { relatedTarget: made.body }));
    expect(done).toHaveBeenCalledWith("x", "blur");
  });
});

describe("the word near a caret", () => {
  // What is written with | where the caret is, then the word it touches.
  const NEAR = `
hola| mundo        => hola
ho|la mundo        => hola
hola |mundo        => mundo
|hola              => hola
hola|              => hola
don't| stop        => don't
'quoted'|          => quoted
12|3               =>
 | x               =>
niño| y            => niño
`;

  it("is the letters around it, with the quotes at its ends dropped, and none for no letters", () => {
    for (const line of NEAR.trim().split("\n")) {
      const [written, word = ""] = line.split("=>").map((one) => one.trim());
      const text = line.split("=>")[0].replace(/^\s/, "").replace(/\s+$/, "");
      const at = text.indexOf("|");
      expect(wordNear(text.replace("|", ""), at), written).toBe(word);
    }
    expect(wordNear("abc", 99)).toBe("abc");
    expect(wordNear("", 0)).toBe("");
  });
});

describe("a right click on a table written in place", () => {
  const asking = (html = TABLE) => {
    const made = page(html);
    tabled(made);
    const asked = vi.fn<(asked: CellAsked) => void>();
    cellMenus(made, () => asked);
    return { made, asked };
  };

  const click = (target: Element, init: MouseEventInit = {}) => {
    const event = new MouseEvent("contextmenu", { bubbles: true, cancelable: true, ...init });
    target.dispatchEvent(event);
    return event;
  };

  it("asks for the cell's menu with its row, column and place, and keeps the browser's own away", () => {
    const { made, asked } = asking();
    const cell = cellOf(made, 0, 1, 2) as HTMLElement;
    const reached = vi.fn();
    made.addEventListener("contextmenu", reached);
    const event = click(cell, { clientX: 30, clientY: 40 });
    expect(event.defaultPrevented).toBe(true);
    expect(reached).not.toHaveBeenCalled();
    expect(asked).toHaveBeenCalledWith({
      box: made.querySelector(".table"),
      row: 1,
      column: 2,
      x: 30,
      y: 40,
      word: "",
    });
  });

  it("is row -1 on a head, and the cell's edge when asked from the keyboard", () => {
    const { made, asked } = asking();
    click(made.querySelectorAll("th")[1], { clientX: 5, clientY: 6 });
    expect(asked.mock.calls[0][0]).toMatchObject({ row: -1, column: 1, x: 5, y: 6 });
    click(cellOf(made, 0, 0, 0) as HTMLElement);
    expect(asked.mock.calls[1][0]).toMatchObject({ row: 0, column: 0, x: 0, y: 0 });
  });

  it("takes the word under the pointer from the text it fell on", () => {
    const { made, asked } = asking();
    const cell = cellOf(made, 0, 0, 0) as HTMLElement;
    const text = made.createTreeWalker(cell, NodeFilter.SHOW_TEXT).nextNode() as Text;
    const range = made.createRange();
    range.setStart(text, Math.min(3, text.length));
    made.caretRangeFromPoint = () => range;
    click(cell, { clientX: 9, clientY: 9 });
    expect(asked.mock.calls[0][0].word).toBe("Spotify");
  });

  it("takes the word from the caret when the cell is open for writing", () => {
    const { made, asked } = asking();
    const cell = cellOf(made, 0, 0, 0) as HTMLElement;
    const input = typing(cell, "hola mundo", "Cell", () => {});
    input.setSelectionRange(8, 8);
    click(input, { clientX: 9, clientY: 9 });
    expect(asked.mock.calls[0][0]).toMatchObject({ row: 0, column: 0, word: "mundo" });
    expect(asked.mock.calls[0][0].x).toBe(0);
  });

  it("leaves the browser's menu where it cannot ask: no asker, outside a table or on its bar", () => {
    const made = page(`${TABLE}<p>Outside</p>`);
    tabled(made);
    const asked = vi.fn();
    let ready = false;
    cellMenus(made, () => (ready ? asked : undefined));
    expect(click(cellOf(made, 0, 0, 0) as HTMLElement).defaultPrevented).toBe(false);
    ready = true;
    expect(click(made.querySelector("p") as Element).defaultPrevented).toBe(false);
    expect(click(made.querySelector(".table-bar") as Element).defaultPrevented).toBe(false);
    expect(asked).not.toHaveBeenCalled();
  });

  it("leaves a table not dressed alone", () => {
    const made = page();
    const asked = vi.fn();
    cellMenus(made, () => asked);
    expect(click(made.querySelector("td") as Element).defaultPrevented).toBe(false);
    expect(asked).not.toHaveBeenCalled();
  });
});

describe("a table dressed only to be read", () => {
  const read = () => {
    const made = page();
    tabled(made, false);
    return made;
  };

  it("leaves no grip and no new row, but numbers the rows and keeps the heads", () => {
    const box = read().querySelector(".table") as HTMLElement;
    expect(box.classList.contains("dressed")).toBe(true);
    expect(box.querySelectorAll(".row-grip")).toHaveLength(0);
    expect(box.querySelectorAll(".row-add")).toHaveLength(0);
    const rows = Array.from(box.querySelectorAll<HTMLElement>("tbody tr"));
    expect(rows.map((one) => one.dataset.row)).toEqual(["0", "1", "2"]);
    expect(box.querySelectorAll('th > button[data-act="column"]')).toHaveLength(4);
    expect(box.querySelectorAll(".table-bar")).toHaveLength(1);
  });

  it("marks the box read and leaves out the keep button of a sort on screen", () => {
    const made = read();
    const box = made.querySelector(".table") as HTMLElement;
    expect(box.hasAttribute("data-read")).toBe(true);
    viewed(
      made,
      0,
      { sort: { column: 2, down: false, order: [1, 0, 2] }, filters: [] },
      "2026-10-27",
    );
    const bar = box.querySelector(".table-bar") as HTMLElement;
    expect(bar.textContent).toContain("Sorted by Cobro");
    expect(bar.querySelector('[data-act="keep"]')).toBeNull();
    expect(bar.querySelector('[data-act="unsort"]')).not.toBeNull();
  });

  it("loses its grips and new row when dressed again to be read, and gets them back once", () => {
    const made = dressed();
    const box = made.querySelector(".table") as HTMLElement;
    expect(box.hasAttribute("data-read")).toBe(false);

    dressedTable(made, box, false);
    expect(box.hasAttribute("data-read")).toBe(true);
    expect(box.querySelectorAll(".row-grip, .row-add")).toHaveLength(0);
    expect(box.querySelectorAll('th > button[data-act="column"]')).toHaveLength(4);
    expect(box.querySelectorAll(".table-bar")).toHaveLength(1);

    dressedTable(made, box, true);
    dressedTable(made, box, true);
    expect(box.hasAttribute("data-read")).toBe(false);
    expect(box.querySelectorAll(".row-grip")).toHaveLength(3);
    expect(box.querySelectorAll(":scope > .row-add")).toHaveLength(1);
    expect(box.querySelectorAll("tbody tr td:first-child .row-grip")).toHaveLength(3);
  });

  it("is the same through dressedTable, which writes by default", () => {
    const one = page();
    dressedTable(one, one.querySelector(".table") as Element, false);
    expect(one.querySelectorAll(".row-grip, .row-add")).toHaveLength(0);
    const two = page();
    dressedTable(two, two.querySelector(".table") as Element);
    expect(two.querySelectorAll(".row-grip")).toHaveLength(3);
    expect(two.querySelectorAll(".row-add")).toHaveLength(1);
  });

  it("still takes a head's click as a sort", () => {
    const head = read().querySelectorAll("th")[1] as HTMLElement;
    expect(tableClicked(head)).toEqual({ act: "sort", row: -1, column: 1 });
  });
});
