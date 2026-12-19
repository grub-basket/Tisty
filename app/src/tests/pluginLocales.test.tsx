import { act, cleanup, render } from "@testing-library/react";
import type { OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { adopt } from "../locales";
import { offered, openPlugins, setOpen, spokenAs, useHosted } from "../plugins/host";

const plugin: OpenPlugin = {
  id: "p",
  name: "Manifest name",
  granted: ["ui.commands", "ui.views", "ui.bars", "ui.blocks"],
  contributes: {
    commands: [
      { id: "run", title: "Run" },
      { id: "stop", title: "Stop" },
    ],
    views: [{ id: "main", title: "Main", icon: "puzzle", entry: "v.html" }],
    bars: [{ id: "b", title: "Bar", where: "doc", command: "run" }],
    blocks: [
      { language: "mermaid", title: "Diagram", entry: "m.html" },
      { language: "other", title: "Other", entry: "o.html" },
    ],
  },
  locales: {
    es: {
      name: "Nombre",
      commands: { run: "Ejecutar" },
      views: { main: "Principal" },
      bars: { b: "Barra" },
      blocks: { mermaid: "Diagrama" },
    },
    en: {
      name: "English name",
      commands: { run: "Run EN", stop: "Stop EN" },
      views: { main: "Main EN" },
    },
  },
};

const titles = (one: OpenPlugin) => ({
  name: one.name,
  commands: one.contributes.commands.map((c) => c.title),
  views: one.contributes.views.map((c) => c.title),
  bars: one.contributes.bars.map((c) => c.title),
  blocks: one.contributes.blocks.map((c) => c.title),
});

describe("spokenAs", () => {
  it("prefers the spoken language, then en, then the manifest", () => {
    expect(titles(spokenAs(plugin, ["es", "en"]))).toEqual({
      name: "Nombre",
      commands: ["Ejecutar", "Stop EN"],
      views: ["Principal"],
      bars: ["Barra"],
      blocks: ["Diagrama", "Other"],
    });
  });

  it("falls back to en for words the spoken language lacks, and to the manifest when neither has it", () => {
    const spoken = spokenAs(plugin, ["fr", "en"]);
    expect(titles(spoken)).toEqual({
      name: "English name",
      commands: ["Run EN", "Stop EN"],
      views: ["Main EN"],
      bars: ["Bar"],
      blocks: ["Diagram", "Other"],
    });
  });

  it("falls back to the manifest name when no locale names the plugin", () => {
    const bare = { ...plugin, locales: { es: { commands: { run: "Ejecutar" } } } };
    expect(spokenAs(bare, ["es", "en"]).name).toBe("Manifest name");
  });

  it("returns the same object without locales", () => {
    const bare: OpenPlugin = { ...plugin, locales: undefined };
    expect(spokenAs(bare, ["es", "en"])).toBe(bare);
    expect(spokenAs(plugin, ["zz"])).toBe(plugin);
  });

  it("leaves ids, entries, icons and where untouched", () => {
    const spoken = spokenAs(plugin, ["es", "en"]);
    expect(spoken.id).toBe("p");
    expect(spoken.granted).toBe(plugin.granted);
    expect(spoken.contributes.commands.map((c) => c.id)).toEqual(["run", "stop"]);
    expect(spoken.contributes.views[0]).toMatchObject({
      id: "main",
      icon: "puzzle",
      entry: "v.html",
    });
    expect(spoken.contributes.bars[0]).toMatchObject({ id: "b", where: "doc", command: "run" });
    expect(spoken.contributes.blocks.map((b) => [b.language, b.entry])).toEqual([
      ["mermaid", "m.html"],
      ["other", "o.html"],
    ]);
  });

  it("keeps the translated titles when offered", () => {
    const shown = offered(spokenAs(plugin, ["es", "en"]));
    expect(shown.commands[0].title).toBe("Ejecutar");
    expect(shown.views[0].title).toBe("Principal");
    expect(shown.bars[0].title).toBe("Barra");
    expect(shown.blocks[0].title).toBe("Diagrama");
  });
});

let renders = 0;
const Probe = () => {
  renders += 1;
  return <p>{useHosted().plugins[0]?.name}</p>;
};

describe("the store speaks the tongue", () => {
  beforeEach(() => {
    adopt("es");
  });
  afterEach(() => {
    cleanup();
    setOpen(null);
    adopt();
  });

  it("shows the current language, en when missing, and es for es-CL", () => {
    setOpen([plugin]);
    expect(openPlugins()[0].name).toBe("Nombre");
    adopt("fr");
    expect(openPlugins()[0].name).toBe("English name");
    expect(openPlugins()[0].contributes.commands[0].title).toBe("Run EN");
    adopt("es-CL");
    expect(openPlugins()[0].name).toBe("Nombre");
  });

  it("re-renders a useHosted listener on a tongue change", () => {
    setOpen([plugin]);
    renders = 0;
    const { container } = render(<Probe />);
    expect(container.textContent).toBe("Nombre");
    const before = renders;
    act(() => adopt("fr"));
    expect(renders).toBeGreaterThan(before);
    expect(container.textContent).toBe("English name");
  });

  it("does not load anything on a tongue change before setOpen", () => {
    setOpen(null);
    adopt("fr");
    expect(openPlugins()).toEqual([]);
  });
});
