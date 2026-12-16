import { act, render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { Reaching } from "../ui/dressing";
import Frame from "../ui/Frame";

const framed = (agent?: boolean, lang?: string | null) =>
  render(
    <Frame
      html=""
      turn={0}
      label="page"
      tall={false}
      hidden={false}
      agent={agent}
      lang={lang}
      reach={() => ({}) as Reaching}
      onReady={() => {}}
    />,
  );

describe("the frame an agent's file is drawn in", () => {
  it("marks its page as an agent's, so the page drops its paper and title", () => {
    const { container } = framed(true);
    const frame = container.querySelector("iframe") as HTMLIFrameElement;
    expect(frame.contentDocument?.documentElement.classList.contains("agent")).toBe(true);
  });

  it("leaves any other document's page unmarked", () => {
    const { container } = framed();
    const frame = container.querySelector("iframe") as HTMLIFrameElement;
    expect(frame.contentDocument?.documentElement.classList.contains("agent")).toBe(false);
  });
});

const loaded = (lang?: string | null) => {
  const view = framed(false, lang);
  const frame = view.container.querySelector("iframe") as HTMLIFrameElement;
  const page = frame.contentDocument as Document;
  page.body.innerHTML = '<div class="page"></div>';
  act(() => {
    frame.dispatchEvent(new Event("load"));
  });
  return { view, page };
};

describe("the language a frame's page is written in", () => {
  it("takes the document's own language", () => {
    const { page } = loaded("ko");
    expect(page.documentElement.lang).toBe("ko");
  });

  it("follows the document's language when it changes", () => {
    const { view, page } = loaded("ko");
    view.rerender(
      <Frame
        html=""
        turn={0}
        label="page"
        tall={false}
        hidden={false}
        lang="ja"
        reach={() => ({}) as Reaching}
        onReady={() => {}}
      />,
    );
    expect(page.documentElement.lang).toBe("ja");
  });

  it("falls back to the window's language when the document has none", () => {
    document.documentElement.lang = "es";
    const { page } = loaded(null);
    expect(page.documentElement.lang).toBe("es");
  });
});

describe("a frame left for the next document, whose root is not there yet", () => {
  const props = (agent: boolean, shaping: boolean) => (
    <Frame
      html=""
      turn={0}
      label="page"
      tall={false}
      hidden={false}
      agent={agent}
      shaping={shaping}
      reach={() => ({}) as Reaching}
      onReady={() => {}}
    />
  );

  it("takes the agent and shaping marks without throwing, and wears the next ones once the root comes", () => {
    const view = render(props(false, false));
    const frame = view.container.querySelector("iframe") as HTMLIFrameElement;
    const page = frame.contentDocument as Document;
    const root = page.documentElement;
    Object.defineProperty(page, "documentElement", { configurable: true, get: () => null });
    try {
      expect(() => view.rerender(props(true, true))).not.toThrow();
    } finally {
      delete (page as { documentElement?: unknown }).documentElement;
    }
    expect(page.documentElement).toBe(root);
    view.rerender(props(false, false));
    view.rerender(props(true, true));
    expect(root.classList.contains("agent")).toBe(true);
    expect(root.classList.contains("shaping")).toBe(true);
  });
});
