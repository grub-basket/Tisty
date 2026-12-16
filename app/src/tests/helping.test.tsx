import { readFileSync } from "node:fs";
import { EditorView } from "@codemirror/view";
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { askedHere } from "../guide/asked";
import { topicsOf } from "../guide/reference";
import { kindOf, slugOf, TOPICS } from "../guide/topicOf";
import { adopt, t } from "../locales";
import { inTheRepo } from "./repo";

afterEach(() => adopt());

const reference = (lang: string) =>
  readFileSync(inTheRepo("crates/tisty-markdown/reference", `${lang}.md`), "utf8");

const late = vi.hoisted(() => ({ held: false }));

const GUIDE =
  "# Guide\n\nIntro.\n\n## Glance\n\n| a |\n\n## Pens\n\nA pen.\n\n### Colours\n\nSome.\n\n## Tables\n\nA table.";

vi.mock("../core", async (original) => ({
  ...(await original<typeof import("../core")>()),
  openLink: () => Promise.resolve(),
}));

vi.mock("../guide/calls", async (original) => ({
  ...(await original<typeof import("../guide/calls")>()),
  helpReference: () => (late.held ? new Promise<string>(() => undefined) : Promise.resolve(GUIDE)),
  helpReferenceHere: () => Promise.resolve(GUIDE),
  helpDrawn: (body: string) => Promise.resolve(`<p>${body.length}</p>`),
  helpAnchors: () => Promise.resolve([["guide", "glance"], ["pens", "colours"], ["tables"]]),
}));

vi.mock("../ui/Page", () => ({
  default: ({ label, onHere }: { label: string; onHere?: (id: string) => void }) => (
    <section aria-label="page">
      <h2>{label}</h2>
      <button type="button" onClick={() => onHere?.("colours")}>
        jump
      </button>
    </section>
  ),
}));

import Help from "../ui/Help";
import HelpKey from "../ui/HelpKey";

describe("the topic a block of writing asks about", () => {
  it("names topics both references have, in both languages", () => {
    const english = new Set(topicsOf(reference("en")).map((one) => one.slug));
    const spanish = new Set(topicsOf(reference("es")).map((one) => one.slug));
    for (const key of Object.values(TOPICS)) {
      adopt("en");
      expect(english.has(t(key)), key).toBe(true);
      adopt("es");
      expect(spanish.has(t(key)), key).toBe(true);
    }
  });

  it("reads a block's shape first, then what the caret's line carries", () => {
    expect(kindOf("```mermaid\ngraph TD\n```")).toBe("drawn");
    expect(kindOf("```rust\nfn x() {}\n```")).toBe("code");
    expect(kindOf("| a | b |\n| - | - |")).toBe("tables");
    expect(kindOf("> [!NOTE]\n> ojo")).toBe("callouts");
    expect(kindOf(":::details Más\nx\n:::")).toBe("folds");
    expect(kindOf("## Título")).toBe("headings");
    expect(kindOf("- [ ] algo")).toBe("lists");
    expect(kindOf("---")).toBe("breaks");
    expect(kindOf("---\ntitle: Plan\n---")).toBe("properties");
    expect(kindOf("un ==rotulador==")).toBe("pens");
    expect(kindOf("[[Plan]] aquí")).toBe("references");
    expect(kindOf("ver https://x.y")).toBe("links");
    expect(kindOf("sobre #viaje")).toBe("tags");
    expect(kindOf("solo palabras")).toBeNull();
    expect(kindOf(":::nota rara\nx\n:::")).toBeNull();
    expect(kindOf("ticket #1234")).toBeNull();
    expect(kindOf("a las 10:30:00 en punto")).toBeNull();
    expect(kindOf("listo :tada:")).toBe("emoji");
    expect(kindOf(":::tip\nojo\n:::")).toBe("callouts");
    adopt("es");
    expect(slugOf("tables")).toBe("tablas");
    adopt("en");
    expect(slugOf("tables")).toBe("tables");
  });
});

describe("asking for the guide", () => {
  it("opens it on F1", async () => {
    const onHelp = vi.fn();
    render(<HelpKey onHelp={onHelp} />);
    act(() => {
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "F1" }));
    });
    await waitFor(() => expect(onHelp).toHaveBeenCalledWith(undefined));
  });

  it("opens the shortcuts on Ctrl+/, also where / is a shifted key", async () => {
    const onHelp = vi.fn();
    const onShortcuts = vi.fn();
    render(<HelpKey onHelp={onHelp} onShortcuts={onShortcuts} />);
    const press = (init: KeyboardEventInit, on: EventTarget = document.body) => {
      const event = new KeyboardEvent("keydown", { cancelable: true, bubbles: true, ...init });
      act(() => {
        on.dispatchEvent(event);
      });
      return event;
    };
    expect(press({ key: "/", ctrlKey: true }).defaultPrevented).toBe(true);
    press({ key: "/", ctrlKey: true, shiftKey: true });
    expect(onShortcuts).toHaveBeenCalledTimes(2);
    press({ key: "/" });
    press({ key: "/", ctrlKey: true, altKey: true });
    press({ key: "/", ctrlKey: true, repeat: true });
    expect(onShortcuts).toHaveBeenCalledTimes(2);
    // Keys from a page being written come up at the window itself, and a field keeps its own.
    expect(press({ key: "/", ctrlKey: true }, window).defaultPrevented).toBe(false);
    const field = document.body.appendChild(document.createElement("input"));
    expect(press({ key: "/", ctrlKey: true }, field).defaultPrevented).toBe(false);
    field.remove();
    expect(onShortcuts).toHaveBeenCalledTimes(2);
    expect(onHelp).not.toHaveBeenCalled();
  });

  it("opens it on what the block being written is made of", async () => {
    const frame = document.createElement("iframe");
    document.body.append(frame);
    const page = frame.contentDocument as Document;
    const writing = page.createElement("div");
    writing.className = "editing";
    page.body.append(writing);
    const view = new EditorView({ doc: "| a |", parent: writing });
    const onHelp = vi.fn();
    render(<HelpKey onHelp={onHelp} />);
    act(() => {
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "F1" }));
    });
    await waitFor(() => expect(onHelp).toHaveBeenCalledWith("tables"));
    view.destroy();
    frame.remove();
  });

  it("keeps what the block was made of when it closes just after F1", async () => {
    const frame = document.createElement("iframe");
    document.body.append(frame);
    const page = frame.contentDocument as Document;
    const writing = page.createElement("div");
    writing.className = "editing";
    page.body.append(writing);
    const view = new EditorView({ doc: "| a |", parent: writing });
    const asked = askedHere();
    view.destroy();
    expect(await asked).toBe("tables");
    frame.remove();
  });
});

describe("the guide inside the window", () => {
  it("lists every topic, opens the one asked for and walks to the next", async () => {
    render(<Help topic="pens" />);
    expect(await screen.findByRole("heading", { name: "Pens" })).toBeTruthy();
    const nav = screen.getByRole("navigation", { name: /topics|temas/i });
    expect(nav.textContent).toContain("Tables");
    await userEvent.click(within(nav).getByRole("button", { name: "Tables" }));
    expect(await screen.findByRole("heading", { name: "Tables" })).toBeTruthy();
  });

  it("shows the topic asked for from the copy it carries while the published one is on its way", async () => {
    late.held = true;
    render(<Help topic="tables" />);
    expect(await screen.findByRole("heading", { name: "Tables" })).toBeTruthy();
    late.held = false;
  });

  it("follows a link to a section of another topic", async () => {
    render(<Help topic="tables" />);
    await screen.findByRole("heading", { name: "Tables" });
    await userEvent.click(screen.getByRole("button", { name: "jump" }));
    await waitFor(() => expect(screen.getByRole("heading", { name: "Pens" })).toBeTruthy());
  });
});
