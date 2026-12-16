import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { Counted, List } from "../core";
import { t } from "../locales";
import SlashMenu from "../ui/SlashMenu";

const lists: List[] = [
  { id: "l1", name: "Trabajo", order: "a", archived: false },
  { id: "l2", name: "Casa", order: "b", archived: false },
];
const tags: Counted[] = [
  { tag: "dinero", tasks: 4, docs: 0 },
  { tag: "casa", tasks: 2, docs: 0 },
];

const show = (query = "") => {
  const onDate = vi.fn();
  const onInsert = vi.fn();
  const onClose = vi.fn();
  render(
    <SlashMenu
      from={null}
      query={query}
      lists={lists}
      tags={tags}
      onDate={onDate}
      onInsert={onInsert}
      onClose={onClose}
    />,
  );
  return { onDate, onInsert, onClose };
};

const press = (key: string) => fireEvent.keyDown(document, { key });

describe("walking the field menu with the keys", () => {
  it("wraps around the bottom and back off the top", () => {
    show();
    const rows = () => screen.getAllByRole("option");
    const on = () => rows().findIndex((one) => one.getAttribute("aria-selected") === "true");

    expect(on()).toBe(0);
    press("ArrowDown");
    expect(on()).toBe(1);
    press("ArrowUp");
    press("ArrowUp");
    expect(on()).toBe(rows().length - 1);
  });

  it("takes the one it is standing on", () => {
    const { onDate } = show();

    press("Enter");

    expect(onDate).toHaveBeenCalledWith("date");
  });

  it("closes on escape, and ignores a key that means nothing here", () => {
    const { onClose, onDate } = show();

    press("a");
    expect(onClose).not.toHaveBeenCalled();

    press("Escape");
    expect(onClose).toHaveBeenCalled();
    expect(onDate).not.toHaveBeenCalled();
  });
});

describe("the second step, once a field is chosen", () => {
  const into = (label: string) => {
    const said = show();
    fireEvent.click(screen.getByText(label));
    return said;
  };

  it("offers the lists, and writes the one you take", () => {
    const { onInsert } = into(t("fieldList"));

    expect(screen.getByText("Trabajo")).toBeTruthy();
    fireEvent.click(screen.getByText("Casa"));

    expect(onInsert).toHaveBeenCalledWith("@casa");
  });

  it("offers the tags with how many wear them", () => {
    const { onInsert } = into(t("fieldTag"));

    expect(screen.getByText("dinero")).toBeTruthy();
    fireEvent.click(screen.getByText("casa"));

    expect(onInsert).toHaveBeenCalledWith("#casa");
  });

  it("offers the cadences in words", () => {
    const { onInsert } = into(t("fieldRepeat"));

    const rows = screen.getAllByRole("option");
    expect(rows.length).toBeGreaterThan(1);
    fireEvent.click(rows[0]);

    expect(onInsert).toHaveBeenCalledWith(expect.any(String));
  });

  it("offers the priorities, written the way you would type them", () => {
    const { onInsert } = into(t("fieldPriority"));

    const rows = screen.getAllByRole("option");
    fireEvent.click(rows[0]);

    expect(onInsert).toHaveBeenCalledWith(expect.stringMatching(/^!/));
  });

  it("asks for the deadline, which is a date of its own", () => {
    const { onDate } = into(t("fieldDeadline"));

    expect(onDate).toHaveBeenCalledWith("deadline");
  });
});

describe("Enter on a list or tag already written whole", () => {
  const enter = () => {
    const event = new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true });
    document.dispatchEvent(event);
    return event;
  };
  const at = (from: "list" | "tag", query: string) => {
    const onInsert = vi.fn();
    render(
      <SlashMenu
        from={from}
        query={query}
        lists={lists}
        tags={tags}
        onDate={vi.fn()}
        onInsert={onInsert}
        onClose={vi.fn()}
      />,
    );
    return onInsert;
  };

  it("is left alone for a list, whatever its case", () => {
    for (const query of ["Trabajo", "trabajo"]) {
      const onInsert = at("list", query);
      expect(enter().defaultPrevented).toBe(false);
      expect(onInsert).not.toHaveBeenCalled();
      cleanup();
    }
  });

  it("is left alone for a tag", () => {
    const onInsert = at("tag", "dinero");
    expect(enter().defaultPrevented).toBe(false);
    expect(onInsert).not.toHaveBeenCalled();
  });

  it("still takes the highlighted row for a partial query", () => {
    const onInsert = at("list", "Trab");
    expect(enter().defaultPrevented).toBe(true);
    expect(onInsert).toHaveBeenCalledWith("@trabajo");
  });

  it("takes the row the arrows chose, even when the words name a list whole", () => {
    const onInsert = vi.fn();
    const both: List[] = [...lists, { id: "l3", name: "Casa-playa", order: "c", archived: false }];
    render(
      <SlashMenu
        from="list"
        query="casa"
        lists={both}
        tags={tags}
        onDate={vi.fn()}
        onInsert={onInsert}
        onClose={vi.fn()}
      />,
    );
    act(() => {
      document.dispatchEvent(
        new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true, cancelable: true }),
      );
    });
    expect(enter().defaultPrevented).toBe(true);
    expect(onInsert).toHaveBeenCalledWith("@casa-playa");
  });

  it("still walks with the arrows when written whole", () => {
    at("list", "trabajo");
    const event = new KeyboardEvent("keydown", {
      key: "ArrowDown",
      bubbles: true,
      cancelable: true,
    });
    document.dispatchEvent(event);
    expect(event.defaultPrevented).toBe(true);
  });
});
