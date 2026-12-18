import { afterEach, describe, expect, it, vi } from "vitest";
import { adopt } from "../locales";
import { mountPlugin } from "../plugins/frame";

const wiring = () => ({ methods: {}, grants: new Map() });
const flush = () => new Promise<void>((done) => setTimeout(done, 0));

afterEach(() => {
  document.body.replaceChildren();
  document.documentElement.removeAttribute("data-theme");
  document.documentElement.removeAttribute("style");
  adopt("en");
});

function mounted() {
  const into = document.createElement("div");
  document.body.append(into);
  const plugin = mountPlugin(into, { id: "abc" }, wiring());
  const post = vi
    .spyOn(plugin.frame.contentWindow as Window, "postMessage")
    .mockImplementation(() => {});
  const bridge = vi.spyOn(plugin.bridge, "call").mockResolvedValue(null);
  return { plugin, post, bridge };
}

describe("mountPlugin look", () => {
  it("sends the look in the hello", () => {
    document.documentElement.dataset.theme = "dark";
    document.documentElement.style.setProperty("--tisty-bg", "#222");
    const { plugin, post } = mounted();
    plugin.frame.dispatchEvent(new Event("load"));
    const [message] = post.mock.calls[0] as unknown as [
      { kind: string; look: { dark: boolean; language: string; theme: Record<string, string> } },
    ];
    expect(message.kind).toBe("hello");
    expect(message.look.dark).toBe(true);
    expect(message.look.theme.bg).toBe("#222");
    expect(message.look.language).toBe("en");
  });

  it("calls look on the frame when the look changes", async () => {
    const { bridge } = mounted();
    document.documentElement.dataset.theme = "dark";
    await flush();
    expect(bridge).toHaveBeenCalledTimes(1);
    const [method, look, timeout] = bridge.mock.calls[0] as unknown as [
      string,
      { dark: boolean },
      number,
    ];
    expect(method).toBe("look");
    expect(look.dark).toBe(true);
    expect(timeout).toBe(2000);
  });

  it("ignores a failing look call", async () => {
    const { bridge } = mounted();
    bridge.mockRejectedValue(new Error("late"));
    const lost = vi.fn();
    process.on("unhandledRejection", lost);
    document.documentElement.dataset.theme = "dark";
    await flush();
    process.off("unhandledRejection", lost);
    expect(bridge).toHaveBeenCalledTimes(1);
    expect(lost).not.toHaveBeenCalled();
  });

  it("stops watching once the plugin is stopped", async () => {
    const { plugin, bridge } = mounted();
    plugin.stop();
    document.documentElement.dataset.theme = "dark";
    adopt("es-CL");
    await flush();
    expect(bridge).not.toHaveBeenCalled();
  });
});
