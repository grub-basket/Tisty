import { charsAt } from "tisty-editor/read";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  answered,
  datedSteps,
  fitted,
  pictures,
  type Reaching,
  widgets,
  wired,
  worn,
} from "../ui/dressing";
import { framed } from "../ui/framed";
import { takenOver } from "../ui/pagePatching";
import { went } from "../ui/paging";

const calls = vi.hoisted(() => ({
  links: [] as string[],
  served: [] as string[],
  shown: [] as string[],
  released: [] as string[],
  lent: [] as string[],
  dropped: 0,
  here: true,
  refused: false,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: { url?: string }) => {
    if (cmd === "open_link") calls.links.push(args?.url ?? "");
    if (cmd === "kept_here") return Promise.resolve(calls.here);
    return Promise.resolve(null);
  },
  convertFileSrc: (path: string) => `http://asset.localhost/${path}`,
}));

vi.mock("../inUse", () => ({
  serve: (at: string) => {
    calls.served.push(at);
    if (calls.refused) return Promise.reject({ code: "cloudLater", name: at });
    return Promise.resolve(`C:/kept/${at}`);
  },
  askAgain: () => {},
  showing: (at: string) => {
    calls.shown.push(at);
    return () => calls.released.push(at);
  },
}));

vi.mock("../ui/widgeting", () => ({
  notWidget: (source: string) => (source.includes("<script") ? "no widget" : null),
  lend: (_: HTMLElement, source: string) => {
    calls.lent.push(source);
    return {
      retheme: () => {},
      shade: () => {},
      drop: () => {
        calls.dropped += 1;
      },
    };
  },
}));

vi.mock("../glyphs", () => ({
  markup: (name: string) => (name === "star" ? '<path d="M1 1"/>' : null),
}));

const page = (html: string): Document => new DOMParser().parseFromString(framed(html), "text/html");

const reaching = () => {
  const heard = {
    docs: [] as string[],
    opened: [] as string[],
    tags: [] as string[],
  };
  const reach: Reaching = {
    body: "# Título\n\nÁrbol.\n",
    onDoc: (file) => heard.docs.push(file),
    onOpen: (reference) => heard.opened.push(reference),
    onTag: (name) => heard.tags.push(name),
  };
  return { heard, reach };
};

beforeEach(() => {
  calls.links = [];
  calls.served = [];
  calls.shown = [];
  calls.released = [];
  calls.lent = [];
  calls.dropped = 0;
  calls.here = true;
  calls.refused = false;
  document.documentElement.removeAttribute("data-theme");
});

describe("dressing a drawn page", () => {
  it("sizes the page to the sheet picked and its zoom", () => {
    const drawn = page("<p>x</p>");
    fitted(drawn, 900, 1.25);
    expect(drawn.documentElement.style.getPropertyValue("--wide")).toBe("900px");
    expect(drawn.documentElement.style.getPropertyValue("zoom")).toBe("1.25");
    // What spans the window divides viewport units by the zoom it reads here.
    expect(drawn.documentElement.style.getPropertyValue("--text-zoom")).toBe("1.25");
    fitted(drawn);
    expect(drawn.documentElement.style.getPropertyValue("zoom")).toBe("1");
    expect(drawn.documentElement.style.getPropertyValue("--text-zoom")).toBe("1");
  });

  it("brings a kept picture in, keeps it alive while shown and lets it go after", async () => {
    const drawn = page(
      '<p><img src="attachments/a.png" alt="A"><img src="https://x.y/b.png" alt="B"></p>',
    );
    const held = pictures(drawn, () => true);
    expect(calls.shown).toEqual(["attachments/a.png"]);
    await vi.waitFor(() =>
      expect(drawn.querySelector('img[alt="A"]')?.getAttribute("src")).toBe(
        "http://asset.localhost/C:/kept/attachments/a.png",
      ),
    );
    expect(drawn.querySelector('img[alt="B"]')?.getAttribute("src")).toBe("https://x.y/b.png");
    for (const one of held) one();
    expect(calls.released).toEqual(["attachments/a.png"]);
  });

  it("shows a file alone in its paragraph as a card that opens it, and one in a sentence as a chip", () => {
    const drawn = page(
      '<p><img src="attachments/plan.pdf" alt=""></p><p>see <img src="attachments/acta.pdf" alt="Acta"> here</p>',
    );
    pictures(drawn, () => true);
    const card = drawn.querySelector("a.doc-card.is-file");
    expect(card?.getAttribute("href")).toBe("attachments/plan.pdf");
    expect(card?.querySelector(".card-name")?.textContent).toBe("plan.pdf");
    expect(card?.getAttribute("data-family")).toBe("pdf");
    const chip = drawn.querySelector("a.card");
    expect(chip?.getAttribute("href")).toBe("attachments/acta.pdf");
    expect(chip?.textContent).toBe("Acta");
    expect(calls.served).toEqual([]);
  });

  it("keeps a file's place on the card or the player drawn in its stead", () => {
    const drawn = page(
      '<p><img src="attachments/plan.pdf" alt="" data-src="0-27"></p><p>see <img src="attachments/acta.pdf" alt="Acta" data-src="33-61"> here</p><p><img src="attachments/bark-0006bf10.mp3" alt="Bark" data-src="70-110"></p>',
    );
    pictures(drawn, () => true);
    expect(
      Array.from(drawn.querySelectorAll<HTMLElement>("[data-placed]"), (one) => [
        one.className,
        one.dataset.placed,
      ]),
    ).toEqual([
      ["doc-card is-file", "0-27"],
      ["card", "33-61"],
      ["media is-audio", "70-110"],
    ]);
  });

  it("plays audio and video where they are written", async () => {
    const drawn = page(
      '<p><img src="attachments/walk-0006bf09.mp4" alt="A walk"></p><p><img src="attachments/bark-0006bf10.mp3" alt="Bark"></p>',
    );
    const held = pictures(drawn, () => true);
    const video = drawn.querySelector<HTMLVideoElement>(".media.is-video video");
    const audio = drawn.querySelector<HTMLAudioElement>(".media.is-audio audio");
    expect(video?.controls).toBe(true);
    expect(audio?.getAttribute("aria-label")).toBe("Bark");
    expect(drawn.querySelector(".media.is-audio .media-name")?.textContent).toBe("Bark");
    await vi.waitFor(() => expect(video?.getAttribute("src")).toContain("walk-0006bf09.mp4"));
    expect(held).toHaveLength(2);
  });

  it("keeps a player it drew when the core draws its paragraph again with the same file and name", () => {
    const drawn = page(
      '<p data-at="0-40">Ladra <img src="attachments/bark-0006bf10.mp3" alt="Bark" data-src="6-40"></p>',
    );
    pictures(drawn, () => true);
    const said = drawn.querySelector("p") as Element;
    const player = said.querySelector(".media.is-audio");
    const fresh = drawn.createElement("p");
    fresh.innerHTML = 'Ladrax <img src="attachments/bark-0006bf10.mp3" alt="Bark" data-src="7-41">';
    takenOver(said, fresh);
    expect(said.querySelector(".media.is-audio")).toBe(player);
    expect(said.querySelector("img")).toBeNull();
  });

  it("brings a film still in the cloud only when asked, saying so while it comes", async () => {
    calls.here = false;
    const drawn = page('<p><img src="attachments/walk-0006bf09.mp4" alt="A walk"></p>');
    const held = pictures(drawn, () => true);
    const box = drawn.querySelector<HTMLElement>(".media.is-video");
    await vi.waitFor(() => expect(box?.dataset.state).toBe("away"));
    expect(calls.served).toEqual([]);
    drawn.querySelector<HTMLButtonElement>(".media-bring")?.click();
    expect(box?.dataset.state).toBe("bringing");
    await vi.waitFor(() =>
      expect(box?.querySelector("video")?.getAttribute("src")).toContain("walk-0006bf09.mp4"),
    );
    expect(box?.dataset.state).toBeUndefined();
    expect(held).toHaveLength(0);
  });

  it("says why a film or a picture did not come, and tries again when asked", async () => {
    calls.refused = true;
    const drawn = page(
      '<p><img src="attachments/walk-0006bf09.mp4" alt="A walk"></p><p><img src="attachments/a.png" alt="A"></p>',
    );
    pictures(drawn, () => true);
    const box = drawn.querySelector<HTMLElement>(".media.is-video");
    await vi.waitFor(() => expect(box?.dataset.state).toBe("failed"));
    await vi.waitFor(() => expect(drawn.querySelector(".picture-away")).not.toBeNull());
    expect(drawn.querySelector<HTMLImageElement>('img[alt="A"]')?.hidden).toBe(true);
    expect(box?.querySelector(".media-state")?.textContent).toContain("walk-0006bf09.mp4");
    calls.refused = false;
    drawn.querySelector<HTMLButtonElement>(".picture-away .media-again")?.click();
    await vi.waitFor(() =>
      expect(drawn.querySelector('img[alt="A"]')?.getAttribute("src")).toContain("a.png"),
    );
    expect(drawn.querySelector(".picture-away")).toBeNull();
    expect(drawn.querySelector<HTMLImageElement>('img[alt="A"]')?.hidden).toBe(false);
    box?.querySelector<HTMLButtonElement>(".media-again")?.click();
    await vi.waitFor(() => expect(box?.dataset.state).toBeUndefined());
  });

  it("names the site of a web picture that does not come, and asks it again when told", () => {
    const drawn = page('<p><img src="https://pics.example.com/a/b.png?k=secret" alt="B"></p>');
    pictures(drawn, () => true);
    const img = drawn.querySelector<HTMLImageElement>('img[alt="B"]') as HTMLImageElement;
    img.dispatchEvent(new Event("error"));
    const note = drawn.querySelector(".picture-away");
    expect(note?.textContent).toContain("pics.example.com");
    expect(note?.textContent).not.toContain("secret");
    expect(img.hidden).toBe(true);
    let asked = 0;
    const set = img.setAttribute.bind(img);
    img.setAttribute = (name: string, value: string) => {
      if (name === "src") asked += 1;
      set(name, value);
    };
    note?.querySelector<HTMLButtonElement>(".media-again")?.click();
    expect(asked).toBe(1);
    expect(img.getAttribute("src")).toBe("https://pics.example.com/a/b.png?k=secret");
    img.dispatchEvent(new Event("error"));
    expect(drawn.querySelectorAll(".picture-away")).toHaveLength(1);
    img.dispatchEvent(new Event("load"));
    expect(drawn.querySelector(".picture-away")).toBeNull();
    expect(img.hidden).toBe(false);
  });

  it("leaves a web picture that comes without any note", () => {
    const drawn = page('<p><img src="https://pics.example.com/c.png" alt="C"></p>');
    pictures(drawn, () => true);
    drawn.querySelector('img[alt="C"]')?.dispatchEvent(new Event("load"));
    expect(drawn.querySelector(".picture-away")).toBeNull();
    expect(drawn.querySelector<HTMLImageElement>('img[alt="C"]')?.hidden).toBe(false);
  });

  it("shows an attached page as a file like any other, whatever it asks and wherever it comes from", () => {
    const drawn = page(
      '<p><img src="walks-0006bf09.html" alt="Walks"></p><p><img src="walks-0006bf09.html" alt="Walks" data-as="file"></p>',
    );
    pictures(drawn, () => true, { more: true });
    expect(drawn.querySelector("figure.widget, iframe")).toBeNull();
    expect(drawn.querySelectorAll("a.doc-card.is-file")).toHaveLength(2);
    expect(drawn.querySelector("a.doc-card.is-file")?.getAttribute("href")).toBe(
      "walks-0006bf09.html",
    );

    const outside = page('<p><img src="walks-0006bf09.html" alt="Walks"></p>');
    pictures(outside, () => true);
    expect(outside.querySelector("figure.widget, iframe")).toBeNull();
  });

  it("does not dress a picture once the page is gone", async () => {
    const drawn = page('<p><img src="attachments/a.png" alt="A"></p>');
    pictures(drawn, () => false);
    await Promise.resolve();
    await Promise.resolve();
    expect(drawn.querySelector("img")?.hasAttribute("src")).toBe(false);
  });

  it("draws a widget wherever it comes from, since nothing in it can run", () => {
    const code =
      '<figure class="code" data-at="4-40"><pre><code class="language-widget">&lt;p&gt;hi&lt;/p&gt;</code></pre></figure>';
    const own = page(code);
    const lent = widgets(own);
    expect(lent).toHaveLength(1);
    expect(calls.lent).toEqual(["<p>hi</p>"]);
    expect(own.querySelector<HTMLElement>("figure.widget")?.dataset.at).toBe("4-40");
  });

  it("leaves what is no widget as its code and says why, drawing none of it", () => {
    const written = page(
      '<figure class="code" data-at="4-40"><pre><code class="language-widget">&lt;script&gt;a&lt;/script&gt;</code></pre></figure>',
    );
    expect(widgets(written)).toHaveLength(0);
    expect(calls.lent).toEqual([]);
    expect(written.querySelector("figure.widget")).toBeNull();
    expect(written.querySelector("figure.code code")?.textContent).toBe("<script>a</script>");
    expect(written.querySelector(".lit-locked")?.textContent).toBe("no widget");
  });

  it("gives a widget a bar with its name, and ways to its code and apart only where they lead", () => {
    const code =
      '<figure class="code" data-at="4-40"><figcaption>Rina</figcaption><pre><code class="language-widget">&lt;b&gt;42&lt;/b&gt;</code></pre></figure>';
    const opened: unknown[] = [];
    const reach = { body: "", onDoc: () => {}, onPiece: (...said: unknown[]) => opened.push(said) };
    const own = page(code);
    widgets(own, reach);
    const bar = own.querySelector(".widget-bar");
    expect(bar?.querySelector(".widget-name")?.textContent).toBe("Rina");
    expect(
      Array.from(bar?.querySelectorAll<HTMLElement>("button") ?? []).map(
        (one) => one.dataset.asked,
      ),
    ).toEqual(["code", "apart"]);
    answered(own, { kind: "apart", at: [4, 40] }, reach);
    expect(opened).toEqual([["widget", { at: 4, nth: 0 }, "<b>42</b>", false]]);
    const read = page(code);
    widgets(read, { body: "", onDoc: () => {} });
    expect(read.querySelectorAll(".widget-bar button")).toHaveLength(0);
  });

  it("opens a widget's code in its own window, named by where its block starts", () => {
    const code =
      '<figure class="code" data-at="4-40"><figcaption>Rina</figcaption><pre><code class="language-widget">&lt;b&gt;42&lt;/b&gt;</code></pre></figure>';
    const opened: unknown[] = [];
    const written = page(code);
    const reach = {
      body: "Uno ```widget",
      onDoc: () => {},
      onPiece: (...said: unknown[]) => opened.push(said),
    };
    widgets(written, reach);
    answered(written, { kind: "code", at: [4, 40] }, reach);
    answered(written, { kind: "apart", at: [4, 40] }, reach);
    expect(opened).toEqual([
      ["widget", { at: 4, nth: 0 }, "<b>42</b>", true],
      ["widget", { at: 4, nth: 0 }, "<b>42</b>", false],
    ]);
  });

  it("gives a formula a way to its own window only where pieces can be opened", () => {
    const formula =
      '<p data-at="0-3">Uno</p><div class="math" data-at="5-12"><math></math></div><div class="math" data-at="14-30"><math></math></div>';
    const opened: unknown[] = [];
    const reach = { body: "Uno\n\n```math\na^2\n```\n", onDoc: () => {} };
    const written = page(formula);
    const opening = { ...reach, onPiece: (...said: unknown[]) => opened.push(said) };
    worn(written, () => true, opening);
    const button = written.querySelectorAll<HTMLElement>('.math-bar [data-asked="code"]')[1];
    expect(button?.textContent).toBe("");
    const asked = went(button as Element, false);
    expect(asked).toEqual({ kind: "code", at: [14, 30] });
    answered(written, asked, opening);
    expect(opened).toEqual([["formula", { at: 14, nth: 1 }]]);
    const read = page(formula);
    worn(read, () => true, reach);
    expect(read.querySelector(".math-bar")).toBeNull();
  });

  it("opens a formula written inline in its own window with a click", () => {
    const written = page(
      '<p data-at="0-20">Sea <span data-src="4-9" contenteditable="false"><math><mi>x</mi></math></span> y <code class="math" data-src="12-17" contenteditable="false">\\fr</code></p>',
    );
    const formulas = written.querySelectorAll("math, code.math");
    const second = went(formulas[1].firstChild?.parentElement as Element, false);
    expect(second).toEqual({ kind: "formula", at: [12, 17], nth: 1 });
    const first = went(written.querySelector("mi") as Element, false);
    expect(first).toEqual({ kind: "formula", at: [4, 9], nth: 0 });
    const holder = written.querySelector("math")?.parentElement as Element;
    expect(went(holder, false)).toEqual(first);
    expect(went(written.querySelector("mi") as Element, true)).toBeNull();
    const opened: unknown[] = [];
    answered(written, first, {
      body: "",
      onDoc: () => {},
      onPiece: (...said: unknown[]) => opened.push(said),
    });
    expect(opened).toEqual([["inlineFormula", { at: 4, nth: 0 }]]);
  });

  it("opens the properties in their own window when they are asked for", () => {
    const opened: unknown[] = [];
    const written = page('<dl class="front" data-at="0-14"></dl><p data-at="15-20">Pan.</p>');
    const reach = {
      body: "---\ntags: [a]\n---\n\nPan.\n",
      onDoc: () => {},
      onPiece: (...said: unknown[]) => opened.push(said),
    };
    answered(written, { kind: "block", at: [15, 20] }, reach);
    expect(opened).toEqual([]);
    answered(written, { kind: "block", at: [0, 14] }, reach);
    expect(opened).toEqual([["front", { at: 0, nth: 0 }]]);
  });

  it("dresses the whole page in one go", () => {
    const drawn = page(
      '<blockquote class="callout" data-callout="note"><p>x</p></blockquote><figure class="code" data-at="1-2"><pre><code class="language-widget">w</code></pre></figure><p><img src="attachments/a.png" alt=""></p>',
    );
    const done = worn(drawn, () => true);
    expect(done.lent).toHaveLength(1);
    expect(done.kept).toHaveLength(1);
    expect(drawn.querySelector("blockquote")?.dataset.said).toBeTruthy();
  });
});

describe("what a click on a drawn page does", () => {
  it("opens documents, the web, attachments and tags where each belongs", () => {
    const drawn = page('<h2 id="here">Here</h2><p data-at="11-19">Árbol.</p>');
    const { heard, reach } = reaching();
    answered(drawn, { kind: "doc", id: "ab12-0001" }, reach);
    answered(drawn, { kind: "web", href: "https://x.y" }, reach);
    answered(drawn, { kind: "attachment", reference: "attachments/a.pdf" }, reach);
    answered(drawn, { kind: "tag", name: "work" }, reach);
    answered(drawn, { kind: "here", id: "here" }, reach);
    answered(drawn, null, reach);
    expect(heard.docs).toEqual(["ab12-0001"]);
    expect(calls.links).toEqual(["https://x.y"]);
    expect(heard.opened).toEqual(["attachments/a.pdf"]);
    expect(heard.tags).toEqual(["work"]);
  });

  it("hands the address of a document of the store to the app, not to a reader of the page", () => {
    const drawn = page("<p>x</p>");
    const { heard, reach } = reaching();
    const href = "tisty://doc/a/b?id=dev_a-0002";

    answered(drawn, { kind: "web", href }, reach);

    expect(calls.links).toEqual([href]);
    expect(heard.docs).toEqual([]);
  });

  it("counts a block by characters, whatever the accents before it", () => {
    expect(charsAt("# Título\n\nÁrbol.\n", 11)).toBe(10);
    expect(charsAt("abc", 2)).toBe(2);
  });
});

describe("a drawn page wired to the window", () => {
  it("routes a click on a card and keeps the page from going anywhere", () => {
    const drawn = page('<p data-at="0-9"><a class="card" data-doc="ab12-0001">A</a></p>');
    const { heard, reach } = reaching();
    wired(drawn, () => reach);
    const click = new MouseEvent("click", { bubbles: true, cancelable: true, button: 0 });
    drawn.querySelector("a")?.dispatchEvent(click);
    expect(click.defaultPrevented).toBe(true);
    expect(heard.docs).toEqual(["ab12-0001"]);
  });

  it("opens a link among words being written only with Ctrl or Cmd held, and any link on a page only read", async () => {
    const drawn = page('<p data-at="0-9"><a href="https://x.y">enlace</a></p>');
    const { reach } = reaching();
    wired(drawn, () => reach);
    const sheet = drawn.querySelector(".page") as HTMLElement;
    const link = drawn.querySelector("a") as HTMLAnchorElement;
    const click = (more: MouseEventInit = {}) => {
      const event = new MouseEvent("click", {
        bubbles: true,
        cancelable: true,
        button: 0,
        ...more,
      });
      link.dispatchEvent(event);
      return event;
    };
    sheet.setAttribute("contenteditable", "true");
    expect(click().defaultPrevented).toBe(true);
    await Promise.resolve();
    expect(calls.links).toEqual([]);
    click({ ctrlKey: true });
    click({ metaKey: true });
    sheet.removeAttribute("contenteditable");
    click();
    await Promise.resolve();
    expect(calls.links).toEqual(["https://x.y", "https://x.y", "https://x.y"]);
  });

  it("jumps on a plain click to a place in the page, as a footnote call or a contents link", () => {
    const drawn = page('<h2 id="cap">Cap</h2><p data-at="0-9"><a href="#cap">ver</a></p>');
    const { reach } = reaching();
    wired(drawn, () => reach);
    (drawn.querySelector(".page") as HTMLElement).setAttribute("contenteditable", "true");
    const heading = drawn.getElementById("cap") as HTMLElement;
    const jumped = vi.fn();
    heading.scrollIntoView = jumped;
    drawn
      .querySelector("a")
      ?.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, button: 0 }));
    expect(jumped).toHaveBeenCalled();
  });

  it("puts a design on at a plain press, even among words being written, and never one it does not know", () => {
    const drawn = page(
      '<p data-at="0-9"><a href="tisty:design/coral">Coral</a> <a href="tisty:design/constructor">x</a> <a href="tisty:design/own/arena">y</a></p>',
    );
    const { reach } = reaching();
    const onDesign = vi.fn();
    wired(drawn, () => ({ ...reach, onDesign }));
    (drawn.querySelector(".page") as HTMLElement).setAttribute("contenteditable", "true");
    for (const link of drawn.querySelectorAll("a"))
      link.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, button: 0 }));
    expect(onDesign.mock.calls).toEqual([["coral"], ["own/arena/grafito/tinta/sans"]]);
  });

  it("ignores a click that is not the main button", () => {
    const drawn = page('<p data-at="0-9"><a class="card" data-doc="ab12-0001">A</a></p>');
    const { heard, reach } = reaching();
    wired(drawn, () => reach);
    drawn
      .querySelector("a")
      ?.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, button: 1 }));
    expect(heard.docs).toEqual([]);
  });

  it("holds the browser's own menu, drags, forms and middle clicks", () => {
    const drawn = page("<p>x</p>");
    const { reach } = reaching();
    wired(drawn, () => reach);
    for (const kind of ["contextmenu", "auxclick", "dragstart", "submit"]) {
      const event = new Event(kind, { bubbles: true, cancelable: true });
      drawn.querySelector("p")?.dispatchEvent(event);
      expect(event.defaultPrevented).toBe(true);
    }
  });

  it("passes a key pressed in the page to the window, and keeps what the window took", () => {
    const drawn = page("<p>x</p>");
    const { reach } = reaching();
    wired(drawn, () => reach);
    const took = (e: KeyboardEvent) => {
      if (e.key === "f" && e.ctrlKey) e.preventDefault();
    };
    window.addEventListener("keydown", took);
    const find = new KeyboardEvent("keydown", {
      key: "f",
      ctrlKey: true,
      bubbles: true,
      cancelable: true,
    });
    drawn.body.dispatchEvent(find);
    const copy = new KeyboardEvent("keydown", {
      key: "c",
      ctrlKey: true,
      bubbles: true,
      cancelable: true,
    });
    drawn.body.dispatchEvent(copy);
    window.removeEventListener("keydown", took);
    expect(find.defaultPrevented).toBe(true);
    expect(copy.defaultPrevented).toBe(false);
  });

  it("keeps the keys typed into a block to the block, bar the window's own shortcuts", () => {
    const drawn = page('<div class="editing"><p>x</p></div>');
    const { reach } = reaching();
    wired(drawn, () => reach);
    const heard: string[] = [];
    const listen = (e: KeyboardEvent) => heard.push(e.key);
    window.addEventListener("keydown", listen);
    const inside = drawn.querySelector(".editing p") as HTMLElement;
    for (const key of ["a", "Escape"]) {
      inside.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
    }
    const taken = new KeyboardEvent("keydown", {
      key: "z",
      ctrlKey: true,
      bubbles: true,
      cancelable: true,
    });
    taken.preventDefault();
    inside.dispatchEvent(taken);
    inside.dispatchEvent(
      new KeyboardEvent("keydown", { key: "w", ctrlKey: true, bubbles: true, cancelable: true }),
    );
    window.removeEventListener("keydown", listen);
    expect(heard).toEqual(["w"]);
  });

  it("keeps bold, italic and underline to the page written in place, and the rest for the window", () => {
    const drawn = page('<div class="page" contenteditable="true"><p>x</p></div>');
    const { reach } = reaching();
    wired(drawn, () => reach);
    const heard: string[] = [];
    const listen = (e: KeyboardEvent) => {
      heard.push(e.key);
      e.preventDefault();
    };
    window.addEventListener("keydown", listen);
    const inside = drawn.querySelector(".page p") as HTMLElement;
    const pressed = ["b", "I", "u", "e"].map((key) => {
      const one = new KeyboardEvent("keydown", {
        key,
        ctrlKey: true,
        bubbles: true,
        cancelable: true,
      });
      inside.dispatchEvent(one);
      return one.defaultPrevented;
    });
    window.removeEventListener("keydown", listen);
    expect(heard).toEqual(["e"]);
    expect(pressed).toEqual([false, false, false, true]);
  });

  it("keeps bold and the rest to the page by the key pressed when the layout writes no Latin letters", () => {
    const drawn = page('<div class="page" contenteditable="true"><p>x</p></div>');
    const { reach } = reaching();
    wired(drawn, () => reach);
    const heard: string[] = [];
    const listen = (e: KeyboardEvent) => heard.push(e.key);
    window.addEventListener("keydown", listen);
    const inside = drawn.querySelector(".page p") as HTMLElement;
    for (const [key, code] of [
      ["и", "KeyB"],
      ["ิ", "KeyB"],
      ["я", "KeyZ"],
      ["у", "KeyE"],
    ])
      inside.dispatchEvent(
        new KeyboardEvent("keydown", { key, code, ctrlKey: true, bubbles: true, cancelable: true }),
      );
    window.removeEventListener("keydown", listen);
    expect(heard).toEqual(["у"]);
  });
});

const writer = (body = "") => {
  const asked: { at: [number, number]; seed: string }[] = [];
  let away = 0;
  const reach: Reaching = {
    body,
    onDoc: () => {},
    onBegin: (at, seed) => asked.push({ at: [at, at], seed }),
    onAway: () => {
      away += 1;
    },
  };
  return { asked, reach, away: () => away };
};

const press = (on: Element | null, clientY = 900) =>
  on?.dispatchEvent(
    new MouseEvent("click", { bubbles: true, cancelable: true, button: 0, clientY }),
  );

describe("a sheet with nothing written yet", () => {
  it("shows where the title goes on an empty sheet, and nowhere else", () => {
    const empty = page("");
    worn(empty, () => true, writer().reach);
    expect(empty.querySelector(".page > h1[data-title]")).not.toBeNull();
    expect(empty.querySelector<HTMLElement>(".page")?.dataset.empty).toBeTruthy();

    const said = page('<p data-at="0-5">Leche</p>');
    worn(said, () => true, writer().reach);
    expect(said.querySelector("h1[data-title]")).toBeNull();

    const reading = page("");
    worn(reading, () => true, { body: "", onDoc: () => {} });
    expect(reading.querySelector("h1[data-title]")).toBeNull();
  });

  it("writes the title from its own slot, starting with its mark", () => {
    const empty = page("");
    const { asked, reach } = writer();
    worn(empty, () => true, reach);
    wired(empty, () => reach);
    press(empty.querySelector("h1[data-title]"), 0);
    expect(asked).toEqual([{ at: [0, 0], seed: "# " }]);
  });

  it("begins a new block past the last one, and leaves nothing behind when none is opened", () => {
    const drawn = page('<p data-at="0-5">Leche</p>');
    const { asked, reach } = writer("Leche");
    wired(drawn, () => reach);
    press(drawn.querySelector(".page"));
    expect(asked.map((one) => one.at)).toEqual([[5, 5]]);
    expect(drawn.querySelectorAll(".page > p")).toHaveLength(1);
  });

  it("begins past the block that is last on the page, whatever its kind", () => {
    const drawn = page('<h1 data-at="0-6">Hola</h1><p data-at="8-13">Leche</p>');
    const under: (Element | undefined)[] = [];
    const { reach } = writer("# Hola\n\nLeche");
    wired(drawn, () => ({ ...reach, onBegin: (_at, _seed, near) => under.push(near) }));
    press(drawn.querySelector(".page"));
    expect(under).toEqual([drawn.querySelector("p")]);
  });

  it("ends the block being written on a press in an empty spot, never on one inside it", () => {
    const drawn = page('<p data-at="0-5">Leche</p><div class="editing"><span>x</span></div>');
    const { reach, away } = writer("Leche");
    wired(drawn, () => reach);
    press(drawn.querySelector(".editing span"), 0);
    expect(away()).toBe(0);
    press(drawn.body, 0);
    expect(away()).toBe(1);
  });

  it("keeps the block being written when a selection is dragged out of it and let go", () => {
    const drawn = page('<p data-at="0-5">Leche</p><div class="editing"><span>x</span></div>');
    const { asked, reach, away } = writer("Leche");
    wired(drawn, () => reach);
    drawn
      .querySelector(".editing span")
      ?.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, button: 0 }));
    press(drawn.querySelector("p"), 0);
    expect(away()).toBe(0);
    expect(asked).toEqual([]);
    press(drawn.body, 0);
    expect(away()).toBe(1);
  });

  it("sends a press beside the whole document to its end instead of leaving it", () => {
    // A parsed page has no selection of its own, so the test window's document stands in.
    document.body.innerHTML =
      '<article class="page whole"><div class="editing"><div class="cm-content" contenteditable="true"><div>uno</div><div>dos</div></div></div><p data-at="0-5" hidden>Leche</p></article>';
    const drawn = document;
    const { asked, reach, away } = writer("Leche");
    wired(drawn, () => reach);
    press(drawn.querySelector(".page"));
    expect(away()).toBe(0);
    expect(asked).toEqual([]);
    const caret = drawn.getSelection();
    expect(caret?.isCollapsed).toBe(true);
    expect(drawn.querySelector(".cm-content")?.contains(caret?.anchorNode ?? null)).toBe(true);
    expect(caret?.toString()).toBe("");
    document.body.innerHTML = "";
  });
});

describe("a task's template hints", () => {
  const body =
    "## Steps\n<!-- One box per step. -->\n\n## Notes\n<!-- Anything. -->\n\nCall at nine.\n";
  const span = (said: string) => {
    const from = body.indexOf(said);
    return `${from}-${from + said.length}`;
  };
  const drawn = () => {
    const one = page(
      `<h2 data-at="${span("## Steps")}">Steps</h2>` +
        `<div data-at="${span("<!-- One box per step. -->")}"></div>` +
        `<h2 data-at="${span("## Notes")}">Notes</h2>` +
        `<div data-at="${span("<!-- Anything. -->")}"></div>` +
        `<p data-at="${span("Call at nine.")}">Call at nine.</p>`,
    );
    one.documentElement.classList.add("untitled");
    return one;
  };

  it("shows a hint while its section is empty, and hides one whose section has words", () => {
    const one = drawn();
    worn(one, () => true, writer(body).reach);

    const [first, second] = Array.from(one.querySelectorAll<HTMLElement>(".page > div[data-at]"));
    expect(first.classList.contains("hint")).toBe(true);
    expect(first.dataset.hint).toBe("One box per step.");
    expect(second.classList.contains("hint-gone")).toBe(true);
  });

  it("leaves a document's comments alone", () => {
    const one = drawn();
    one.documentElement.classList.remove("untitled");
    worn(one, () => true, writer(body).reach);

    expect(one.querySelector(".hint, .hint-gone")).toBeNull();
  });

  it("begins writing right after the hint, keeping the comment", () => {
    const one = drawn();
    const { asked, reach } = writer(body);
    worn(one, () => true, reach);
    wired(one, () => reach);
    press(one.querySelector(".hint"), 0);

    const end = body.indexOf("<!-- One box per step. -->") + "<!-- One box per step. -->".length;
    expect(asked).toEqual([{ at: [end, end], seed: "" }]);
  });
});

describe("a task's steps on its page", () => {
  it("shows a box hint as a ghost step that begins a box when pressed", () => {
    const body = "## Steps\n<!-- - [ ] The first step -->\n";
    const one = page(`<h2 data-at="0-8">Steps</h2><div data-at="9-${body.length - 1}"></div>`);
    one.documentElement.classList.add("untitled");
    const { asked, reach } = writer(body);
    worn(one, () => true, reach);
    wired(one, () => reach);

    const hint = one.querySelector<HTMLElement>(".hint");
    expect(hint?.classList.contains("step-hint")).toBe(true);
    expect(hint?.dataset.hint).toBe("The first step");
    press(hint, 0);
    expect(asked).toEqual([{ at: [body.length - 1, body.length - 1], seed: "- [ ] " }]);
  });

  it("fills a bar as far as the boxes are ticked, and offers to add one after the list", () => {
    const body = "- [x] one\n- [ ] two\n";
    const one = page(
      '<ul data-at="0-20"><li class="task" data-at="0-10"><span class="check" data-done="true"></span>one</li>' +
        '<li class="task" data-at="10-20"><span class="check" data-done="false"></span>two</li></ul>',
    );
    one.documentElement.classList.add("untitled");
    const { asked, reach } = writer(body);
    worn(one, () => true, reach);
    wired(one, () => reach);

    expect(one.querySelector<HTMLElement>("ul")?.style.getPropertyValue("--done")).toBe("50%");
    const add = one.querySelector<HTMLElement>(".page > .add-step");
    expect(add).not.toBeNull();
    press(add, 0);
    expect(asked).toEqual([{ at: [20, 20], seed: "- [ ] " }]);
  });

  it("adds a step with the list's own mark, so it joins that list", () => {
    const body = "* [ ] one\n";
    const one = page(
      '<ul data-at="0-10"><li class="task" data-at="0-10"><span class="check" data-done="false"></span>one</li></ul>',
    );
    one.documentElement.classList.add("untitled");
    const { asked, reach } = writer(body);
    worn(one, () => true, reach);
    wired(one, () => reach);

    press(one.querySelector<HTMLElement>(".page > .add-step"), 0);
    expect(asked).toEqual([{ at: [10, 10], seed: "* [ ] " }]);
  });

  it("adds nothing of the kind to a document", () => {
    const one = page(
      '<ul data-at="0-10"><li class="task" data-at="0-10"><span class="check" data-done="false"></span>one</li></ul>',
    );
    worn(one, () => true, writer("- [ ] one\n").reach);

    expect(one.querySelector(".add-step")).toBeNull();
  });
});

describe("a task page only read", () => {
  it("offers no hints and no way to add a step", () => {
    const body = "## Steps\n<!-- - [ ] The first step -->\n";
    const one = page(`<h2 data-at="0-8">Steps</h2><div data-at="9-${body.length - 1}"></div>`);
    one.documentElement.classList.add("untitled");
    worn(one, () => true, { body, onDoc: () => {} });

    expect(one.querySelector(".hint, .add-step")).toBeNull();
  });
});

describe("a task's section labels", () => {
  it("start writing past their section while the task is filled in, and open the block while its structure is edited", () => {
    const one = page(
      '<h2 data-at="0-8">Steps <a href="https://x.y">x</a></h2><hr data-at="10-13"><h2 data-at="15-22">Notes</h2>',
    );
    one.documentElement.classList.add("untitled");
    const label = one.querySelector("h2") as Element;

    expect(went(label, false)).toEqual({ kind: "section", at: [10, 13] });
    expect(went(one.querySelectorAll("h2")[1] as Element, false)).toEqual({
      kind: "section",
      at: [15, 22],
    });
    expect(went(one.querySelector("a") as Element, false)).toEqual({
      kind: "web",
      href: "https://x.y",
    });

    one.documentElement.classList.add("shaping");
    expect(went(label, false)).toEqual({ kind: "block", at: [0, 8] });
  });

  it("let an empty label be mended, so a stray mark never locks the section", () => {
    const one = page('<h1 data-at="0-2"></h1>');
    one.documentElement.classList.add("untitled");

    expect(went(one.querySelector("h1") as Element, false)).toEqual({ kind: "block", at: [0, 2] });
  });
});

describe("a step's dates", () => {
  it("show under the pointer on its box, by its words, and leave the others bare", () => {
    const one = page(
      '<ul data-at="0-20"><li class="task" data-at="0-10"><span class="check"></span>Call the vet</li>' +
        '<li class="task" data-at="10-20"><span class="check"></span>Other</li></ul>',
    );

    datedSteps(one, { said: { "Call the vet": "Added 18 Oct" }, steps: [] });

    const [first, second] = one.querySelectorAll<HTMLElement>("li.task");
    expect(first.title).toBe("Added 18 Oct");
    expect(second.hasAttribute("title")).toBe(false);
  });

  it("write nothing again when they did not change, and leave every box bare when there are none", () => {
    const one = page(
      '<ul data-at="0-20"><li class="task" data-at="0-10"><span class="check"></span>Call the vet</li></ul>',
    );
    datedSteps(one, { said: { "Call the vet": "Added 18 Oct" }, steps: [] });
    const watch = new MutationObserver(() => {});
    watch.observe(one.documentElement, { subtree: true, attributes: true });
    datedSteps(one, { said: { "Call the vet": "Added 18 Oct" }, steps: [] });
    expect(watch.takeRecords()).toEqual([]);
    watch.disconnect();
    datedSteps(one, { said: {}, steps: [] });
    expect(one.querySelector("li.task")?.hasAttribute("title")).toBe(false);
  });
});

describe("a discarded step", () => {
  const steps = () =>
    page(
      '<ul data-at="0-20"><li class="task dropped" data-at="0-10"><span class="check"></span>Call the vet</li>' +
        '<li class="task" data-at="10-20"><span class="check"></span>Other</li></ul>',
    );

  it("is struck through by its words, and the others lose the mark", () => {
    const one = steps();
    const [first, second] = one.querySelectorAll<HTMLElement>("li.task");
    first.classList.remove("dropped");
    second.classList.add("dropped");

    datedSteps(one, {
      said: {},
      steps: [
        { text: "Call the vet", dropped: true },
        { text: "Other", dropped: false },
      ],
    });

    expect(first.classList.contains("dropped")).toBe(true);
    expect(second.classList.contains("dropped")).toBe(false);
  });

  it("is told by a cut text that only starts the same way", () => {
    const one = steps();

    datedSteps(one, { said: {}, steps: [{ text: "Call the…", dropped: true }] });

    expect(one.querySelector("li.task")?.classList.contains("dropped")).toBe(true);
  });

  it("keeps its dates on the title while it is struck through", () => {
    const one = steps();

    datedSteps(one, {
      said: { "Call the vet": "Added 18 Oct · Discarded 20 Oct" },
      steps: [{ text: "Call the vet", dropped: true }],
    });

    expect(one.querySelector<HTMLElement>("li.task")?.title).toBe(
      "Added 18 Oct · Discarded 20 Oct",
    );
  });

  it("is told from an open step of the same words by order", () => {
    const one = page(
      '<ul data-at="0-30"><li class="task" data-at="0-10"><span class="check"></span>Call the vet<button class="to-part"></button></li>' +
        '<li class="task" data-at="10-20"><span class="check"></span>Call the vet<button class="to-part"></button></li></ul>',
    );

    datedSteps(one, {
      said: {},
      steps: [
        { text: "Call the vet", dropped: false },
        { text: "Call the vet", dropped: true },
      ],
    });

    const [first, second] = one.querySelectorAll<HTMLElement>("li.task");
    expect(first.classList.contains("dropped")).toBe(false);
    expect(second.classList.contains("dropped")).toBe(true);
    expect(first.querySelector(".to-part")).not.toBeNull();
    expect(second.querySelector(".to-part")).toBeNull();
  });

  it("is not ticked from its box, while a live step still is", () => {
    const one = steps();
    const [first, second] = one.querySelectorAll<HTMLElement>("li.task");

    expect(went(first.querySelector(".check") as Element, false)).toBeNull();
    expect(went(second.querySelector(".check") as Element, false)).toEqual({
      kind: "tick",
      at: [10, 20],
    });
  });
});

describe("a task's page written in place", () => {
  const body = "## Steps\n<!-- - [ ] The first step -->\n\n## Notes\n\nCall at nine.\n";
  const at = (said: string) => {
    const from = body.indexOf(said);
    return `${from}-${from + said.length}`;
  };
  const drawn = () => {
    const one = page(
      `<h2 data-at="${at("## Steps")}">Steps</h2>` +
        `<div data-at="${at("<!-- - [ ] The first step -->")}"></div>` +
        `<h2 data-at="${at("## Notes")}">Notes</h2>` +
        `<p data-at="${at("Call at nine.")}">Call at nine.</p>`,
    );
    one.documentElement.classList.add("untitled");
    return one;
  };
  const begun = () => {
    const asked: { at: number; seed: string }[] = [];
    const reach: Reaching = {
      body,
      onDoc: () => {},
      onBegin: (at, seed) => asked.push({ at, seed }),
    };
    return { asked, reach };
  };

  it("shows its hints and begins a step under one, with no block editor", () => {
    const one = drawn();
    const { asked, reach } = begun();
    worn(one, () => true, reach);
    wired(one, () => reach);
    press(one.querySelector(".hint"), 0);
    const end = body.indexOf("-->") + 3;
    expect(asked).toEqual([{ at: end, seed: "- [ ] " }]);
  });

  it("begins at the end of a section when its label is pressed", () => {
    const one = drawn();
    const { asked, reach } = begun();
    worn(one, () => true, reach);
    wired(one, () => reach);
    press(one.querySelectorAll("h2")[1] ?? null, 0);
    expect(asked).toEqual([
      { at: body.indexOf("Call at nine.") + "Call at nine.".length, seed: "" },
    ]);
  });

  it("mends a hint, not a block, while its sections are asked for", () => {
    const one = drawn();
    one.documentElement.classList.add("shaping");
    const hints: [number, number][] = [];
    const reach: Reaching = {
      body,
      onDoc: () => {},
      onBegin: () => {},
      onHintWords: (at) => hints.push(at),
    };
    worn(one, () => true, reach);
    wired(one, () => reach);
    press(one.querySelector(".hint"), 0);
    const from = body.indexOf("<!--");
    expect(hints).toEqual([[from, body.indexOf("-->") + 3]]);
  });
});
