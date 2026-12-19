import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { OpenPlugin, PluginTheme } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { THEME_TOKENS } from "../plugins/look";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginsOpen: vi.fn(),
  pluginWorked: vi.fn(async () => undefined),
  pluginFailed: vi.fn(async () => "again"),
}));
vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn((into: HTMLElement) => {
      const frame = document.createElement("iframe");
      into.append(frame);
      const stop = vi.fn();
      return { frame, bridge: { call: vi.fn(), stop, stopped: false }, stop };
    }),
  };
});

import { setOpen } from "../plugins/host";
import PluginHost from "../plugins/PluginHost";
import ThemePicker from "../plugins/ThemePicker";
import { chooseTheme, themeChosen, themeCss, themedOf, wearTheme } from "../plugins/theming";

const THEME: PluginTheme = {
  light: { bg: "#FBF7F0", ink: "#2a2118", "accent-soft": "#9a341214" },
  dark: { bg: "#1d1a16", ink: "#f3ece2" },
};

const plugin = (id: string, theme?: PluginTheme): OpenPlugin => ({
  id,
  name: `Name of ${id}`,
  contributes: { commands: [], views: [], bars: [], blocks: [] },
  granted: [],
  ...(theme ? { theme } : {}),
});

const style = () => document.getElementById("plugin-theme");
const attr = () => document.documentElement.getAttribute("data-plugin-theme");

beforeEach(() => {
  localStorage.clear();
  chooseTheme(null);
  setOpen(null);
});
afterEach(() => {
  cleanup();
  wearTheme([]);
  chooseTheme(null);
  setOpen(null);
  localStorage.clear();
});

describe("themeCss", () => {
  it("declares only known tokens with a hex value", () => {
    const css = themeCss({
      light: {
        bg: "#fbf7f0",
        ink: "#2a2118",
        nope: "#123456",
        "--evil": "#123456",
      } as never,
      dark: {},
    });
    expect(css).toBe(
      ':root[data-plugin-theme]:not([data-theme="dark"]){--tisty-bg:#fbf7f0;--tisty-ink:#2a2118;}',
    );
  });

  it("never lets a non-hex value reach the CSS", () => {
    const bad = [
      "red;}body{",
      "url(x)",
      "red",
      "#12345",
      "#1234567",
      "#ggg",
      "#fff",
      "#123456;}",
      " #123456",
      "#123456\n",
    ];
    for (const value of bad) {
      const css = themeCss({ light: { bg: value }, dark: { bg: value } });
      expect(css).toBe("");
    }
    const mixed = themeCss({ light: { bg: "red;}body{", ink: "#abcdef" }, dark: {} });
    expect(mixed).not.toContain("red");
    expect(mixed).not.toContain("body");
    expect(mixed).toContain("--tisty-ink:#abcdef;");
  });

  it("accepts #rrggbb and #rrggbbaa in either case", () => {
    const css = themeCss({ light: { bg: "#ABCDEF", ink: "#abcdef80" }, dark: {} });
    expect(css).toContain("--tisty-bg:#ABCDEF;");
    expect(css).toContain("--tisty-ink:#abcdef80;");
  });

  it("gives no rule for an empty mode and scopes each mode by selector", () => {
    const light = themeCss({ light: THEME.light, dark: {} });
    expect(light).toContain(':root[data-plugin-theme]:not([data-theme="dark"]){');
    expect(light).not.toContain('[data-theme="dark"]{');

    const dark = themeCss({ light: {}, dark: THEME.dark });
    expect(dark).toBe(
      ':root[data-plugin-theme][data-theme="dark"]{--tisty-bg:#1d1a16;--tisty-ink:#f3ece2;}',
    );

    expect(themeCss({ light: {}, dark: {} })).toBe("");
    expect(themeCss(THEME).split("\n")).toHaveLength(2);
  });
});

describe("themedOf and the choice", () => {
  it("keeps only plugins with a theme", () => {
    expect(themedOf([plugin("a"), plugin("b", THEME)]).map((p) => p.id)).toEqual(["b"]);
  });

  it("stores the choice", () => {
    expect(themeChosen()).toBeNull();
    chooseTheme("b");
    expect(themeChosen()).toBe("b");
    expect(JSON.parse(localStorage.getItem("tisty.theme") ?? "{}")).toEqual({ plugin: "b" });
    chooseTheme(null);
    expect(themeChosen()).toBeNull();
  });
});

describe("wearTheme", () => {
  it("wears nothing until a plugin is chosen", () => {
    wearTheme([plugin("b", THEME)]);
    expect(style()).toBeNull();
    expect(attr()).toBeNull();
  });

  it("adds, updates and removes the style and the attribute for the chosen open plugin", () => {
    chooseTheme("b");
    wearTheme([plugin("b", THEME)]);
    expect(attr()).toBe("b");
    expect(style()?.textContent).toBe(themeCss(THEME));

    const other: PluginTheme = { light: { bg: "#000000" }, dark: {} };
    wearTheme([plugin("b", other)]);
    expect(document.querySelectorAll("#plugin-theme")).toHaveLength(1);
    expect(style()?.textContent).toBe(themeCss(other));

    wearTheme([]);
    expect(style()).toBeNull();
    expect(attr()).toBeNull();
  });

  it("ignores a themed plugin that is not the chosen one, and a chosen one with no theme", () => {
    chooseTheme("a");
    wearTheme([plugin("a"), plugin("b", THEME)]);
    expect(style()).toBeNull();
    expect(attr()).toBeNull();
  });

  it("leaves dark without a rule when the theme only has light", () => {
    chooseTheme("b");
    wearTheme([plugin("b", { light: { bg: "#fbf7f0" }, dark: {} })]);
    const css = style()?.textContent ?? "";
    expect(css).toContain(':not([data-theme="dark"])');
    expect(css).not.toContain('[data-theme="dark"]{');
  });

  it("returns to none when the choice goes back to Tisty's own", () => {
    chooseTheme("b");
    wearTheme([plugin("b", THEME)]);
    chooseTheme(null);
    wearTheme([plugin("b", THEME)]);
    expect(style()).toBeNull();
    expect(attr()).toBeNull();
  });
});

describe("ThemePicker", () => {
  it("is hidden without a themed plugin open", () => {
    setOpen([plugin("a")]);
    const { container } = render(<ThemePicker tell={vi.fn()} />);
    expect(container.querySelector("select")).toBeNull();
  });

  it("lists Tisty's own and each themed plugin, and choosing stores the choice and tells", () => {
    setOpen([plugin("a"), plugin("b", THEME), plugin("c", THEME)]);
    const tell = vi.fn();
    render(<ThemePicker tell={tell} />);
    const select = screen.getByRole("combobox") as HTMLSelectElement;
    expect(Array.from(select.options).map((o) => o.value)).toEqual(["", "b", "c"]);
    expect(select.value).toBe("");

    fireEvent.change(select, { target: { value: "c" } });
    expect(themeChosen()).toBe("c");
    expect(tell).toHaveBeenCalledTimes(1);
    expect(select.value).toBe("c");

    fireEvent.change(select, { target: { value: "" } });
    expect(themeChosen()).toBeNull();
  });

  it("shows Tisty's own when the chosen plugin is not open", () => {
    chooseTheme("gone");
    setOpen([plugin("b", THEME)]);
    render(<ThemePicker tell={vi.fn()} />);
    expect((screen.getByRole("combobox") as HTMLSelectElement).value).toBe("");
  });
});

describe("PluginHost wearing", () => {
  it("wears the chosen plugin's theme once plugins load, follows the choice, and clears on unmount", async () => {
    chooseTheme("b");
    const { unmount } = render(
      <PluginHost load={() => Promise.resolve([plugin("a"), plugin("b", THEME)])} />,
    );
    await waitFor(() => expect(attr()).toBe("b"));
    expect(style()?.textContent).toBe(themeCss(THEME));

    act(() => {
      chooseTheme(null);
    });
    await waitFor(() => expect(attr()).toBeNull());
    expect(style()).toBeNull();

    act(() => {
      chooseTheme("b");
    });
    await waitFor(() => expect(attr()).toBe("b"));

    unmount();
    expect(attr()).toBeNull();
    expect(style()).toBeNull();
  });
});

describe("Tisty's own surfaces", () => {
  // A theme only takes the root's place: every token a plugin may set points back at Tisty's own on a .tisty-own surface.
  it("point each of the 14 tokens at Tisty's own colour, for any theme to give way to", () => {
    const css = [
      readFileSync(resolve(process.cwd(), "../packages/tisty-sheet/src/tokens.css"), "utf8"),
      readFileSync(resolve(process.cwd(), "src/index.css"), "utf8"),
    ].join("\n");
    const pointed = [
      ...css.matchAll(/:root,\s*\[data-theme="dark"\],\s*\.tisty-own\s*\{([^}]*)\}/g),
    ]
      .map(([, body]) => body)
      .join("\n");
    for (const token of THEME_TOKENS)
      expect(pointed).toContain(`--tisty-${token}: var(--tisty-own-${token});`);
  });
});
