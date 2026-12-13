import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Page, Story } from "../core";
import Trail from "../ui/Trail";
import { plainly } from "../ui/trailWords";

const ipc = vi.hoisted(() => ({ told: { id: "01A", pages: [] } as Story }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: () => Promise.resolve(ipc.told),
}));

const day = (at: string) => ({ at, tz: "UTC", floating: true, has_time: false });

type Drop<T> = T extends unknown ? Omit<T, "n"> : never;
type Draft = Drop<Page>;

const pages = (...some: Draft[]): Page[] => some.map((one, n) => ({ ...one, n }) as Page);

beforeEach(() => {
  ipc.told = { id: "01A", pages: [] };
});

const shown = async (some: Draft[]) => {
  ipc.told = { id: "01A", pages: pages(...some) };
  render(<Trail task="01A" lists={[{ id: "01L", name: "Work", order: "a0" }]} />);
  await screen.findByRole("list");
};

describe("the trail", () => {
  it("keeps a deadline that moved, which the task itself no longer remembers", async () => {
    await shown([
      { at: "2026-07-30T11:02:00Z", by: "dev_a", chapter: "bounded", to: day("2026-08-12") },
      {
        at: "2026-08-12T08:55:00Z",
        by: "dev_a",
        chapter: "bounded",
        from: day("2026-08-12"),
        to: day("2026-08-19"),
      },
    ]);

    expect(screen.getAllByRole("listitem")).toHaveLength(2);
    expect(screen.getByText(/moves:/i)).toBeTruthy();
  });

  it("says a move was undone instead of hiding it", async () => {
    await shown([
      { at: "2026-08-19T21:14:00Z", by: "dev_a", chapter: "closed" },
      { at: "2026-08-19T21:20:00Z", by: "dev_a", undoing: true, chapter: "reopened" },
    ]);

    expect(screen.getAllByRole("listitem")).toHaveLength(2);
    expect(screen.getByText(/undone/i)).toBeTruthy();
  });

  it("keeps the opening line of a note taken back, which the page no longer shows", async () => {
    await shown([
      {
        at: "2026-08-05T22:05:00Z",
        by: "dev_a",
        chapter: "wrote",
        body: "see [the minutes](tisty:doc/abc) first",
        undoing: true,
      },
    ]);

    const said = screen.getByText("see the minutes first");
    expect(said.className).toContain("line-clamp-1");
  });

  it("quotes what was written, not just that something was", async () => {
    await shown([
      {
        at: "2026-08-05T22:05:00Z",
        by: "dev_a",
        chapter: "wrote",
        body: "the certificate took nine days to issue",
      },
    ]);

    expect(screen.getByText("the certificate took nine days to issue")).toBeTruthy();
  });

  it("has a phrase for every kind of chapter the core can emit", async () => {
    await shown([
      { at: "2026-07-27T09:12:00Z", by: "d", chapter: "born", title: "ship it" },
      { at: "2026-07-27T09:13:00Z", by: "d", chapter: "retitled", from: "ship it", to: "ship 0.3" },
      { at: "2026-07-28T09:00:00Z", by: "d", chapter: "dated", to: day("2026-08-01") },
      { at: "2026-07-28T10:00:00Z", by: "d", chapter: "dated" },
      { at: "2026-07-29T09:00:00Z", by: "d", chapter: "bounded" },
      { at: "2026-07-30T09:00:00Z", by: "d", chapter: "placed", from: "unset", to: "do" },
      { at: "2026-07-31T09:00:00Z", by: "d", chapter: "filed" },
      { at: "2026-08-01T09:00:00Z", by: "d", chapter: "tagged", added: ["release"], gone: [] },
      { at: "2026-08-02T09:00:00Z", by: "d", chapter: "tagged", added: [], gone: ["release"] },
      {
        at: "2026-08-03T09:00:00Z",
        by: "d",
        chapter: "cadenced",
        to: { from: "due", each: { every: 1, unit: "day" } },
      },
      { at: "2026-08-04T09:00:00Z", by: "d", chapter: "cadenced" },
      { at: "2026-08-05T09:00:00Z", by: "d", chapter: "described", emptied: false },
      { at: "2026-08-06T09:00:00Z", by: "d", chapter: "described", emptied: true },
      { at: "2026-08-07T09:00:00Z", by: "d", chapter: "rewrote", body: "again" },
      { at: "2026-08-08T09:00:00Z", by: "d", chapter: "planned", text: "sign it" },
      { at: "2026-08-09T09:00:00Z", by: "d", chapter: "ticked", text: "sign it" },
      { at: "2026-08-10T09:00:00Z", by: "d", chapter: "unticked", text: "sign it" },
      { at: "2026-08-10T10:00:00Z", by: "d", chapter: "said", text: "sign it" },
      { at: "2026-08-10T11:00:00Z", by: "d", chapter: "unsaid", text: "sign it" },
      { at: "2026-08-10T12:00:00Z", by: "d", chapter: "stepwritten", text: "sign it" },
      {
        at: "2026-08-11T09:00:00Z",
        by: "d",
        chapter: "reworded",
        from: "sign it",
        to: "sign msix",
      },
      { at: "2026-08-12T09:00:00Z", by: "d", chapter: "unplanned", text: "sign msix" },
      { at: "2026-08-13T09:00:00Z", by: "d", chapter: "dropped" },
      { at: "2026-08-14T09:00:00Z", by: "d", chapter: "saiddone" },
      { at: "2026-08-14T10:00:00Z", by: "d", chapter: "saidnotdoing" },
      { at: "2026-08-14T11:00:00Z", by: "d", chapter: "withdrew" },
      { at: "2026-08-14T12:00:00Z", by: "d", chapter: "withdrew", drop: true },
    ]);

    const said = screen
      .getAllByRole("listitem")
      .map((one) => one.textContent?.replace(/^\s*\S+\s+\d+:\d+\s*/, "").trim() ?? "");

    expect(said).toHaveLength(27);
    for (const one of said) {
      expect(one.length, `a chapter rendered with no words: ${said.join(" | ")}`).toBeGreaterThan(
        1,
      );
    }
  });

  it("keeps its footing on a chapter it does not know, as an older window reading a newer core", async () => {
    await shown([
      { at: "2026-08-14T09:00:00Z", by: "d", chapter: "closed" },
      { at: "2026-08-14T10:00:00Z", by: "d", chapter: "a-chapter-from-later" } as unknown as Draft,
      { at: "2026-08-14T11:00:00Z", by: "d", chapter: "reopened" },
    ]);

    expect(screen.getAllByRole("listitem")).toHaveLength(3);
    expect(screen.getByText(/closed/i)).toBeTruthy();
    expect(screen.getByText(/reopened/i)).toBeTruthy();
  });

  it("keeps its footing when a list it names is no longer there", async () => {
    await shown([{ at: "2026-07-28T18:40:00Z", by: "d", chapter: "filed", to: "01GONE" }]);

    expect(screen.getAllByRole("listitem")).toHaveLength(1);
  });

  it("names the list a task moved into", async () => {
    await shown([{ at: "2026-07-28T18:40:00Z", by: "dev_a", chapter: "filed", to: "01L" }]);

    expect(screen.getByText(/Work/)).toBeTruthy();
  });

  it("reads a written reference by its name, not by the syntax it was written with", async () => {
    await shown([
      {
        at: "2026-08-27T01:24:00Z",
        by: "dev_a",
        chapter: "wrote",
        body: "![Minuta del lunes](tisty:doc/yve6v7mz-0001)",
      } as Draft,
    ]);

    expect(screen.getByText("Minuta del lunes")).toBeTruthy();
    expect(screen.queryByText(/tisty:doc/)).toBeNull();
  });

  it("quotes a reference by its title, whichever way its address was written", async () => {
    await shown([
      {
        at: "2026-08-27T01:24:00Z",
        by: "dev_a",
        chapter: "wrote",
        body: "[Rust \\[lang\\]](<https://en.wikipedia.org/wiki/Rust_(programming_language)>)",
      } as Draft,
      {
        at: "2026-08-27T01:25:00Z",
        by: "dev_a",
        chapter: "wrote",
        body: "<https://gl.example/mr/7>",
      } as Draft,
    ]);

    expect(screen.getByText("Rust [lang]")).toBeTruthy();
    expect(screen.getByText("https://gl.example/mr/7")).toBeTruthy();
  });

  it("names an icon written into the entry rather than showing its markup", async () => {
    await shown([
      {
        at: "2026-08-27T01:24:00Z",
        by: "dev_a",
        chapter: "wrote",
        body: 'listo <span data-ico="rocket" data-hue="teal">:rocket:</span>',
      } as Draft,
    ]);

    expect(screen.getByText(/listo :rocket:/)).toBeTruthy();
    expect(screen.queryByText(/data-ico/)).toBeNull();
  });

  it("names an icon written in Tisty's own words, as it does one from before them", async () => {
    await shown([
      {
        at: "2026-08-27T01:24:00Z",
        by: "dev_a",
        chapter: "wrote",
        body: "listo ::rocket teal::",
      } as Draft,
    ]);

    expect(screen.getByText(/listo :rocket:/)).toBeTruthy();
  });

  it("names an icon wrapped in another span, instead of leaking what it held", async () => {
    await shown([
      {
        at: "2026-08-27T01:24:00Z",
        by: "dev_a",
        chapter: "wrote",
        body: 'listo <span class="a"><span data-ico="rocket">x</span></span>',
      } as Draft,
    ]);

    expect(screen.getByText(/listo :rocket:/)).toBeTruthy();
  });

  it("keeps what a span without an icon was wrapping, and names no icon for it", async () => {
    await shown([
      {
        at: "2026-08-27T01:24:00Z",
        by: "dev_a",
        chapter: "wrote",
        body: 'listo <span class="whatever" data-hue="teal">del todo</span>',
      } as Draft,
    ]);

    expect(screen.getByText(/listo del todo/)).toBeTruthy();
    expect(screen.queryByText(/::/)).toBeNull();
    expect(screen.queryByText(/span/)).toBeNull();
  });
});

describe("the trail of a settled task", () => {
  const wrote: Draft[] = [
    { at: "2026-08-05T22:05:00Z", by: "dev_a", chapter: "wrote", body: "nine days to issue" },
    { at: "2026-08-06T09:00:00Z", by: "dev_a", chapter: "closed" },
  ];

  it("counts the journal instead of quoting it, since the body shows it whole", async () => {
    ipc.told = { id: "01A", pages: pages(...wrote) };
    render(<Trail task="01A" lists={[]} summed={{ count: 3, last: "6 Aug" }} />);
    await screen.findByRole("list");

    expect(screen.queryByText("nine days to issue")).toBeNull();
    expect(screen.getAllByRole("listitem")).toHaveLength(1);
    expect(screen.getByText(/Journal — 3 · the last 6 Aug/)).toBeTruthy();
  });

  it("reads an entry written empty as one taken out", async () => {
    await shown([{ at: "2026-08-07T09:00:00Z", by: "dev_a", chapter: "rewrote", body: "" }]);

    expect(screen.getByText("An entry is taken out")).toBeTruthy();
  });
});

describe("a body read plainly", () => {
  it.each([
    [
      "names an icon span by its icon",
      'listo <span data-ico="rocket">:rocket:</span>',
      "listo :rocket:",
    ],
    ["keeps a link's label and drops its address", "[label](https://x.example)", "label"],
    ["keeps an autolink as its address", "<https://x>", "https://x"],
    ["drops the tags around plain text", "<b>bold</b>", "bold"],
    ["leaves a lone angle bracket alone", "a < b", "a < b"],
    ["leaves an arrow alone", "x -> y", "x -> y"],
    ["leaves an empty pair of brackets alone", "a<>b<i>c", "a<>bc"],
  ])("%s", (_, body, plain) => {
    expect(plainly(body)).toBe(plain);
  });

  it.each([
    ["a tag split by another", "<scr<script>ipt>", "ipt>"],
    ["a tag opened inside another", "<<script>script>", "script>"],
    ["an empty pair around a tag", "<><a>x>", "<>x>"],
  ])("never lets %s join into a whole tag again", (_, body, plain) => {
    expect(plainly(body)).toBe(plain);
  });
});

describe("the trail asked again", () => {
  it("stays on screen while the story is read again after the task moved", async () => {
    ipc.told = {
      id: "01A",
      pages: pages({ at: "2026-08-19T21:14:00Z", by: "dev_a", chapter: "closed" }),
    };
    const lists = [{ id: "01L", name: "Work", order: "a0" }];
    const { rerender } = render(<Trail task="01A" moved="1" lists={lists} />);
    await screen.findByRole("list");
    let answer: (told: Story) => void = () => {};
    ipc.told = new Promise<Story>((done) => {
      answer = done;
    }) as unknown as Story;
    rerender(<Trail task="01A" moved="2" lists={lists} />);
    expect(screen.getByRole("list")).toBeTruthy();
    answer({ id: "01A", pages: [] });
  });
});
