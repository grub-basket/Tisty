import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import { dayOf } from "../format";
import type {
  FinishedLayer,
  Layers,
  PartLayer,
  RecordStage,
  TaskRecord,
  TurnsLayer,
} from "../layered";
import { readsInLayers } from "../layered";
import { fill, perCount, t } from "../locales";
import Belongs from "../ui/Belongs";
import Detail from "../ui/Detail";
import { aheadOf, Finished, PrSection, UpNext } from "../ui/LayerMother";
import { PartsSection, partFacts, StateNote, TurnsLine } from "../ui/LayerWhole";

const ipc = vi.hoisted(() => ({
  answers: {} as Record<string, unknown>,
}));

vi.mock("@tauri-apps/api/core", () => ({
  convertFileSrc: (path: string) => path,
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    const answer = ipc.answers[cmd];
    return Promise.resolve(typeof answer === "function" ? answer(args) : (answer ?? null));
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: () => Promise.resolve(null),
  save: () => Promise.resolve(null),
  ask: () => Promise.resolve(true),
}));

vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({ onDragDropEvent: () => Promise.resolve(() => {}) }),
}));

beforeEach(() => {
  ipc.answers = {};
});

afterEach(cleanup);

const rec = (id: string, stage: RecordStage, more: Partial<TaskRecord> = {}): TaskRecord => ({
  id,
  kind: "pr",
  stage,
  title: `title-${id}`,
  at: "2026-08-01T10:00:00Z",
  by: "dev_a",
  ...more,
});

const base = (more: Partial<Task> = {}): Task => ({
  id: "01A",
  title: "ship it",
  status: "open",
  priority: "unset",
  order: "a0",
  layered: true,
  steps: [
    { id: "s1", text: "step one text", done: false, order: "a0" },
    { id: "s2", text: "step two text", done: true, order: "a1" },
  ],
  ...more,
});

const part = (id: string, more: Partial<PartLayer> = {}): PartLayer => ({
  id,
  title: `part-${id}`,
  stage: "todo",
  done: 0,
  all: 0,
  failed: 0,
  issues: 0,
  important: 0,
  alert: false,
  forPerson: false,
  prs: [],
  ...more,
});

const turns = (more: Partial<TurnsLayer> = {}): TurnsLayer => ({
  at: 2,
  of: 2,
  kept: 0,
  skipped: 0,
  dropped: 0,
  streak: 0,
  ...more,
});

const finished = (more: Partial<FinishedLayer> = {}): FinishedLayer => ({
  dropped: false,
  unticked: [],
  openPrs: 0,
  openBranches: 0,
  openIssues: 0,
  ...more,
});

const go = vi.fn();

describe("UpNext naming a part", () => {
  const layers: Layers = {
    steps: [],
    upNext: [
      { part: "p1", why: "failedPr" },
      { step: "s1", why: "todo" },
      { part: "gone", why: "todo" },
    ],
    parts: [part("p1", { title: "Docs" })],
  };

  it("tells the part by its title, before the own step the core put after it, and leaves out a part it no longer holds", () => {
    expect(aheadOf(base(), layers)).toEqual([
      { part: "p1", text: "Docs", why: "failedPr" },
      { step: "s1", text: "step one text", why: "todo", markedBy: undefined },
    ]);
  });

  it("opens the part it names", async () => {
    const onPart = vi.fn();
    render(<UpNext task={base()} items={aheadOf(base(), layers)} onGo={go} onPart={onPart} />);

    await userEvent.click(screen.getByRole("button", { name: fill("layerPrsOfPart", "Docs") }));

    expect(onPart).toHaveBeenCalledWith("p1");
  });
});

describe("PartsSection", () => {
  const layers: Layers = {
    steps: [],
    parts: [
      part("p1", { stage: "doing" }),
      part("p2", { stage: "done" }),
      part("p3", { stage: "todo" }),
      part("p4", { stage: "discarded" }),
    ],
  };

  it("draws nothing without parts", () => {
    const { container } = render(<PartsSection layers={{ steps: [] }} />);

    expect(container.textContent).toBe("");
  });

  it("lists the open parts in the order given and keeps the finished ones behind a toggle", async () => {
    render(<PartsSection layers={layers} />);
    const rows = screen.getAllByRole("listitem").map((one) => one.textContent ?? "");

    expect(rows).toHaveLength(2);
    expect(rows[0]).toContain("part-p1");
    expect(rows[1]).toContain("part-p3");
    expect(screen.getByText(fill("layerPartsDone", "1", "4"))).toBeTruthy();
    const toggle = screen.getByRole("button", { name: perCount("layerPartsFinished", 2) });
    expect(toggle.getAttribute("aria-expanded")).toBe("false");

    await userEvent.click(toggle);

    expect(screen.getAllByRole("listitem")).toHaveLength(4);
    expect(screen.getByText("part-p2")).toBeTruthy();
    expect(toggle.getAttribute("aria-expanded")).toBe("true");
  });

  it("offers no toggle when no part is finished", () => {
    render(<PartsSection layers={{ steps: [], parts: [part("p1")] }} />);

    expect(screen.queryByRole("button", { name: /finished part/ })).toBeNull();
  });

  it("puts a complete button on an open part only when told how to complete it", async () => {
    const onComplete = vi.fn();
    const { unmount } = render(<PartsSection layers={layers} />);
    expect(screen.queryByRole("button", { name: fill("completeIt", "part-p1") })).toBeNull();
    unmount();

    render(<PartsSection layers={layers} onComplete={onComplete} />);
    await userEvent.click(screen.getByRole("button", { name: fill("completeIt", "part-p1") }));

    expect(onComplete).toHaveBeenCalledWith("p1", "part-p1");
    expect(screen.getByRole("button", { name: fill("completeIt", "part-p3") })).toBeTruthy();
    expect(screen.getAllByTestId("part-done")[0]).toBe(
      screen.getByRole("button", { name: fill("completeIt", "part-p1") }),
    );
  });

  it("gives a finished part no complete button even once shown", async () => {
    render(<PartsSection layers={layers} onComplete={vi.fn()} />);
    await userEvent.click(screen.getByRole("button", { name: perCount("layerPartsFinished", 2) }));

    expect(screen.queryByRole("button", { name: fill("completeIt", "part-p2") })).toBeNull();
    expect(screen.queryByRole("button", { name: fill("completeIt", "part-p4") })).toBeNull();
  });

  it("opens the part from its title", async () => {
    const onOpen = vi.fn();
    render(<PartsSection layers={layers} onOpen={onOpen} />);
    await userEvent.click(screen.getByRole("button", { name: "part-p3" }));

    expect(onOpen).toHaveBeenCalledWith("p3");
  });
});

describe("what an open part leaves open, beside its complete button", () => {
  const branches = (n: number) =>
    Array.from({ length: n }, (_, i) => rec(`b${i}`, "open", { branch: `feat/b${i}` }));
  const said = perCount("leftOpenBranches", 3);

  it("says 3 branches with no PR beside the button, with no agent word", () => {
    const layers: Layers = { steps: [], parts: [part("p1", { stage: "doing", prs: branches(3) })] };
    const { container } = render(<PartsSection layers={layers} onComplete={vi.fn()} />);

    const line = container.querySelector("[data-left-open]");
    expect(line?.textContent).toContain(fill("leftOpen", said));
    expect(line?.textContent?.endsWith("Still open: 3 branches with no PR")).toBe(true);
    expect(screen.getByRole("button", { name: fill("completeIt", "part-p1") })).toBeTruthy();
  });

  it("shows nothing with no open records", () => {
    const layers: Layers = {
      steps: [],
      parts: [
        part("p1", { stage: "doing", prs: [rec("m", "merged", { url: "https://x.test/p/1" })] }),
      ],
    };
    const { container } = render(<PartsSection layers={layers} onComplete={vi.fn()} />);

    expect(container.querySelector("[data-left-open]")).toBeNull();
  });

  it("shows nothing when the part cannot be completed from here", () => {
    const layers: Layers = { steps: [], parts: [part("p1", { stage: "doing", prs: branches(3) })] };
    const { container } = render(<PartsSection layers={layers} />);

    expect(container.querySelector("[data-left-open]")).toBeNull();
  });

  it("does not count a failed PR twice in the same row", () => {
    const layers: Layers = {
      steps: [],
      parts: [
        part("p1", {
          stage: "doing",
          failed: 1,
          issues: 1,
          prs: [rec("f", "failed"), rec("b", "open", { branch: "x" })],
        }),
      ],
    };
    const { container } = render(<PartsSection layers={layers} onComplete={vi.fn()} />);

    const row = container.querySelector("[data-left-open]")?.parentElement?.textContent ?? "";
    expect(row).toContain(perCount("leftOpenFailed", 1));
    expect(row).not.toContain(perCount("layerPartFailed", 1));
    expect(row.split(perCount("layerOpenIssues", 1))).toHaveLength(2);
  });
});

describe("a part's discarded steps", () => {
  it("are said beside an agent's done word", () => {
    expect(partFacts(part("p", { waiting: "saidDone", discarded: 2 }))).toBe(
      [t("layerPartTodo"), t("layerPartSaidDone"), perCount("saidStepsDiscarded", 2)].join(" · "),
    );
    expect(partFacts(part("p", { waiting: "saidDone", discarded: 2 }))).toContain(
      "2 steps discarded",
    );
  });

  it("are left out of a drop word, and when there is no word", () => {
    expect(partFacts(part("p", { waiting: "saidNotDoing", discarded: 2 }))).not.toContain(
      perCount("saidStepsDiscarded", 2),
    );
    expect(partFacts(part("p", { discarded: 2 }))).toBe(t("layerPartTodo"));
  });

  it("leaves failed and issues to the line beside the button when it says them", () => {
    const one = part("p", { failed: 1, issues: 1 });

    expect(partFacts(one)).toContain(perCount("layerPartFailed", 1));
    expect(partFacts(one, true)).toBe(t("layerPartTodo"));
  });
});

describe("partFacts", () => {
  it("tells only the stage of a part with nothing else to say", () => {
    expect(partFacts(part("p"))).toBe(t("layerPartTodo"));
  });

  it("joins the stage, the steps, the failed pull requests, the issues, who it is for and what it waits on", () => {
    const told = partFacts(
      part("p", {
        stage: "doing",
        done: 1,
        all: 3,
        failed: 2,
        issues: 1,
        forPerson: true,
        waiting: "saidDone",
      }),
    );

    expect(told).toBe(
      [
        t("layerPartDoing"),
        fill("layerPartSteps", "1", "3"),
        perCount("layerPartFailed", 2),
        perCount("layerOpenIssues", 1),
        t("layerPartForYou"),
        t("layerPartSaidDone"),
      ].join(" · "),
    );
  });

  it("tells a part that said it will not do it", () => {
    const told = partFacts(part("p", { stage: "said", waiting: "saidNotDoing" }));

    expect(told).toContain(t("layerPartSaidNotDoing"));
    expect(told).not.toContain(t("layerPartSaidDone"));
  });

  it("leaves the steps out when the part has none", () => {
    expect(partFacts(part("p", { done: 0, all: 0 }))).not.toContain(
      fill("layerPartSteps", "0", "0"),
    );
  });
});

describe("TurnsLine", () => {
  it("draws nothing without turns", () => {
    const { container } = render(<TurnsLine layers={{ steps: [] }} />);

    expect(container.textContent).toBe("");
  });

  it("tells the round, how many were kept, skipped and dropped, and a streak worth telling", () => {
    render(
      <TurnsLine
        layers={{
          steps: [],
          turns: turns({ at: 3, of: 5, kept: 2, skipped: 1, dropped: 1, streak: 2 }),
        }}
      />,
    );

    expect(
      screen.getByText(
        [
          fill("layerTurnAt", "3", "5"),
          perCount("layerTurnsKept", 2),
          perCount("layerTurnsSkipped", 1),
          perCount("layerTurnsDropped", 1),
          perCount("layerTurnStreak", 2),
        ].join(" · "),
      ),
    ).toBeTruthy();
  });

  it("tells no streak of one", () => {
    render(<TurnsLine layers={{ steps: [], turns: turns({ streak: 1 }) }} />);

    expect(screen.getByText(fill("layerTurnAt", "2", "2"))).toBeTruthy();
  });

  it("opens the round before from its button", async () => {
    const onTask = vi.fn();
    const previous = {
      id: "prev",
      dropped: true,
      closed: "2026-08-01T10:00:00Z",
      done: 1,
      of: 2,
      openPrs: 0,
      openBranches: 0,
      openIssues: 0,
    };
    render(<TurnsLine layers={{ steps: [], turns: turns({ previous }) }} onTask={onTask} />);

    expect(screen.getByText(new RegExp(t("layerTurnWasDropped")))).toBeTruthy();
    expect(screen.getByText(new RegExp(dayOf(previous.closed)))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("layerTurnBefore") }));

    expect(onTask).toHaveBeenCalledWith("prev");
  });

  it("warns of what the round before left open only when something was left", () => {
    const previous = {
      id: "prev",
      dropped: false,
      done: 1,
      of: 1,
      openPrs: 2,
      openBranches: 0,
      openIssues: 1,
    };
    const { unmount } = render(<TurnsLine layers={{ steps: [], turns: turns({ previous }) }} />);

    expect(screen.getByRole("note").textContent).toBe(
      fill(
        "layerTurnLeft",
        [perCount("layerTurnLeftPrs", 2), perCount("layerTurnLeftIssues", 1)].join(", "),
      ),
    );
    unmount();

    render(
      <TurnsLine
        layers={{
          steps: [],
          turns: turns({ previous: { ...previous, openPrs: 0, openIssues: 0 } }),
        }}
      />,
    );

    expect(screen.queryByRole("note")).toBeNull();
  });
});

describe("StateNote", () => {
  it("draws nothing without a state to tell", () => {
    const { container } = render(<StateNote layers={{ steps: [] }} />);

    expect(container.textContent).toBe("");
  });

  it("says the state is from an earlier round, with the day when it is known", () => {
    const { unmount } = render(
      <StateNote layers={{ steps: [], state: { of: "earlier", at: "2026-08-01T10:00:00Z" } }} />,
    );
    expect(screen.getByRole("note").textContent).toBe(
      fill("layerStateEarlierOn", dayOf("2026-08-01T10:00:00Z")),
    );
    unmount();

    render(<StateNote layers={{ steps: [], state: { of: "earlier" } }} />);

    expect(screen.getByRole("note").textContent).toBe(t("layerStateEarlier"));
  });

  it("says the state of a closed round is the whole routine's and may be another round's", () => {
    render(<StateNote layers={{ steps: [], state: { of: "hidden" } }} />);

    expect(screen.getByRole("note").textContent).toBe(t("layerStateOtherTurn"));
  });
});

describe("PrSection with parts", () => {
  const task = base({
    records: [
      rec("own", "open", { url: "https://x.test/o/r/pull/1" }),
      rec("shared", "failed", { url: "https://x.test/o/r/pull/2" }),
    ],
  });
  const layers: Layers = {
    steps: [],
    onParts: ["shared"],
    parts: [
      part("p1", {
        title: "First part",
        prs: [
          rec("shared-on-part", "failed", { url: "https://x.test/o/r/pull/2" }),
          rec("merged-on-part", "merged", { url: "https://x.test/o/r/pull/3" }),
        ],
      }),
      part("p2", { title: "Empty part" }),
    ],
  };

  it("leaves out a record of the whole that a part holds and shows the part's own", () => {
    render(<PrSection task={task} layers={layers} onGo={go} />);

    expect(screen.getByText(/^title-own/)).toBeTruthy();
    expect(screen.queryByText(/^title-shared(?!-on)/)).toBeNull();
    expect(screen.getByText("title-shared-on-part")).toBeTruthy();
  });

  it("groups a part's pull requests under its title and leaves out a part with none", () => {
    render(<PrSection task={task} layers={layers} onGo={go} />);

    expect(screen.getByRole("button", { name: fill("layerPrsOfPart", "First part") })).toBeTruthy();
    expect(screen.queryByText(fill("layerPrsOfPart", "Empty part"))).toBeNull();
  });

  it("opens the part from its group title or from one of its pull requests", async () => {
    const onPart = vi.fn();
    render(<PrSection task={task} layers={layers} onGo={go} onPart={onPart} />);

    await userEvent.click(
      screen.getByRole("button", { name: fill("layerPrsOfPart", "First part") }),
    );
    await userEvent.click(screen.getByRole("button", { name: /^#3/ }));

    expect(onPart).toHaveBeenCalledTimes(2);
    expect(onPart).toHaveBeenNthCalledWith(1, "p1");
    expect(onPart).toHaveBeenNthCalledWith(2, "p1");
  });

  it("counts the open ones among its own and its parts' pull requests", () => {
    render(<PrSection task={task} layers={layers} onGo={go} />);

    expect(screen.getByText(perCount("layerOpenOf", 2, { other: "3" }))).toBeTruthy();
  });

  it("draws only the parts' groups when asked, as a closed whole whose own are under Work finished", () => {
    render(<PrSection task={task} layers={layers} onGo={go} partsOnly />);

    expect(screen.queryByText(/^title-own/)).toBeNull();
    expect(screen.getByText("title-shared-on-part")).toBeTruthy();
    expect(screen.getByText(perCount("layerOpenOf", 1, { other: "2" }))).toBeTruthy();
  });

  it("says a part's branch apart from the pull requests", () => {
    const branching: Layers = {
      steps: [],
      parts: [
        part("p1", {
          title: "First part",
          prs: [
            rec("branch-on-part", "open", { branch: "feat/x" }),
            rec("merged-on-part", "merged", { url: "https://x.test/o/r/pull/3" }),
          ],
        }),
      ],
    };
    render(<PrSection task={base()} layers={branching} onGo={go} />);

    expect(
      screen.getByText(
        `${perCount("layerOpenOf", 0, { other: "1" })} · ${perCount("leftOpenBranches", 1)}`,
      ),
    ).toBeTruthy();
  });

  it("is drawn for a whole that holds pull requests only through its parts", () => {
    render(<PrSection task={base()} layers={layers} onGo={go} />);

    expect(screen.getByText("title-merged-on-part")).toBeTruthy();
    expect(screen.getByText(perCount("layerOpenOf", 1, { other: "2" }))).toBeTruthy();
  });
});

describe("Finished, how it ended", () => {
  const closed = (more: Partial<Task> = {}) => base({ status: "done", records: [], ...more });

  it("never gives the page's closing words as the why of a dropped task", async () => {
    render(
      <Finished
        task={closed({ status: "dropped" })}
        layers={{
          steps: [],
          closedWith: "Shipped the form.",
          finished: finished({ dropped: true }),
        }}
        onGo={go}
      />,
    );

    expect(await screen.findByText(t("layerDroppedNoWhy"))).toBeTruthy();
    expect(screen.queryByText(/Shipped the form\./)).toBeNull();
  });

  it("leaves out a pull request of the whole that a part holds", async () => {
    const task = closed({ records: [rec("own", "merged"), rec("shared", "merged")] });
    render(
      <Finished
        task={task}
        layers={{ steps: [], onParts: ["shared"], finished: finished() }}
        onGo={go}
      />,
    );

    expect(await screen.findByText(/^title-own/)).toBeTruthy();
    expect(screen.queryByText(/^title-shared/)).toBeNull();
  });

  it("titles a dropped task and tells why", async () => {
    render(
      <Finished
        task={closed({ status: "dropped" })}
        layers={{
          steps: [],
          finished: finished({ dropped: true, word: "Overtaken by the rewrite." }),
        }}
        onGo={go}
      />,
    );

    expect(await screen.findByText(t("layerDropped"))).toBeTruthy();
    expect(screen.getByText(t("layerDroppedWhy"))).toBeTruthy();
    expect(screen.getByText(/Overtaken by the rewrite\./)).toBeTruthy();
    expect(screen.queryByText(t("layerFinished"))).toBeNull();
  });

  it("says no reason was given for a dropped task without a word", async () => {
    render(
      <Finished
        task={closed({ status: "dropped" })}
        layers={{ steps: [], finished: finished({ dropped: true }) }}
        onGo={go}
      />,
    );

    expect(await screen.findByText(t("layerDroppedNoWhy"))).toBeTruthy();
  });

  it("says no reason was given for a dropped task even before its layers come", async () => {
    render(<Finished task={closed({ status: "dropped" })} onGo={go} />);

    expect(await screen.findByText(t("layerDroppedNoWhy"))).toBeTruthy();
  });

  it("lists the steps left unticked at the close, and only those", async () => {
    render(
      <Finished
        task={closed()}
        layers={{ steps: [], finished: finished({ unticked: ["s1"] }) }}
        onGo={go}
      />,
    );

    expect(await screen.findByText(t("layerStepsUnticked"))).toBeTruthy();
    expect(screen.getByText("step one text")).toBeTruthy();
    expect(screen.queryByText("step two text")).toBeNull();
  });

  it("leaves out the unticked list when none were left", async () => {
    render(<Finished task={closed()} layers={{ steps: [], finished: finished() }} onGo={go} />);
    await screen.findByText(t("layerFinished"));

    expect(screen.queryByText(t("layerStepsUnticked"))).toBeNull();
  });

  it("warns of the pull requests and issues left open at the close", async () => {
    render(
      <Finished
        task={closed()}
        layers={{ steps: [], finished: finished({ openPrs: 1, openIssues: 2 }) }}
        onGo={go}
      />,
    );

    expect(await screen.findByRole("note")).toHaveProperty(
      "textContent",
      fill(
        "layerLeftOpen",
        [perCount("layerLeftOpenPrs", 1), perCount("layerLeftOpenIssues", 2)].join(", "),
      ),
    );
  });

  it("says nothing was left open when nothing was", async () => {
    render(<Finished task={closed()} layers={{ steps: [], finished: finished() }} onGo={go} />);
    await screen.findByText(t("layerFinished"));

    expect(screen.queryByRole("note")).toBeNull();
  });

  it("takes the word from the core's finished layer and falls back to the page's closing words", async () => {
    const { unmount } = render(
      <Finished
        task={closed()}
        layers={{
          steps: [],
          closedWith: "From the page.",
          finished: finished({ word: "From the core." }),
        }}
        onGo={go}
      />,
    );
    expect(await screen.findByText(/From the core\./)).toBeTruthy();
    expect(screen.queryByText(/From the page\./)).toBeNull();
    unmount();

    render(
      <Finished
        task={closed()}
        layers={{ steps: [], closedWith: "From the page.", finished: finished() }}
        onGo={go}
      />,
    );

    expect(await screen.findByText(/From the page\./)).toBeTruthy();
  });
});

describe("readsInLayers", () => {
  it("is true for a layered task, open or not", () => {
    expect(readsInLayers(base())).toBe(true);
    expect(readsInLayers(base({ status: "done" }))).toBe(true);
  });

  it("is true for a closed task that was never layered", () => {
    expect(readsInLayers(base({ layered: undefined, status: "done" }))).toBe(true);
    expect(readsInLayers(base({ layered: false, status: "dropped" }))).toBe(true);
  });

  it("is false for an open task that was never layered", () => {
    expect(readsInLayers(base({ layered: undefined }))).toBe(false);
    expect(readsInLayers(base({ layered: false }))).toBe(false);
  });
});

describe("Belongs, on a task read in layers", () => {
  const whole = { title: "ship it", open: 1, closed: 0 };

  it("lists its parts like any other task and keeps the field to add one", async () => {
    ipc.answers.parts_of = [{ ...base({ id: "p1", title: "a part row" }), status: "open" }];
    render(<Belongs task={base()} whole={whole} holding onAddPart={vi.fn()} />);

    expect(screen.getByTestId("part-add")).toBeTruthy();
    expect(await screen.findByText("a part row")).toBeTruthy();
    expect(screen.getAllByTestId("part-done")).toHaveLength(1);
  });

  it("lists its parts even when it cannot add one", async () => {
    ipc.answers.parts_of = [{ ...base({ id: "p1", title: "a part row" }), status: "open" }];
    render(<Belongs task={base()} whole={whole} holding={false} />);

    expect(await screen.findByText("a part row")).toBeTruthy();
    expect(screen.queryByTestId("part-add")).toBeNull();
  });

  it("draws nothing for a task that holds no parts and cannot add one", () => {
    const { container } = render(<Belongs task={base()} holding={false} />);

    expect(container.textContent).toBe("");
  });
});

describe("Detail, parts and the closed task's log", () => {
  const shown = (task: Task) =>
    render(
      <Detail
        task={task}
        lists={[]}
        known={[]}
        onCollapse={vi.fn()}
        onPatch={vi.fn()}
        onComplete={vi.fn()}
        onDiscard={vi.fn()}
        onReopen={vi.fn()}
        onStillOpen={vi.fn()}
        onErase={vi.fn()}
        onFold={vi.fn()}
        onReadAs={vi.fn()}
        onClose={vi.fn()}
        onOpenPart={vi.fn()}
        onCompletePart={vi.fn()}
      />,
    );

  it("shows the parts of an open layered task when its layers tell them", async () => {
    ipc.answers.task_layers = {
      steps: [],
      parts: [part("p1", { title: "A part to do", stage: "doing" })],
    };
    ipc.answers.task_story = { id: "01A", pages: [] };
    shown(base());

    expect(await screen.findByRole("button", { name: "A part to do" })).toBeTruthy();
    expect(screen.getByText(t("layerParts"))).toBeTruthy();
    expect(screen.getByRole("button", { name: fill("completeIt", "A part to do") })).toBeTruthy();
  });

  it("shows no parts when the layers hold none", async () => {
    ipc.answers.task_layers = { steps: [] };
    ipc.answers.task_story = { id: "01A", pages: [] };
    shown(base());
    await screen.findByText(t("layerPages"));

    expect(screen.queryByText(t("layerParts"))).toBeNull();
  });

  it("shows a closed task that was never layered with its journal through the task log", async () => {
    ipc.answers.task_layers = { steps: [] };
    ipc.answers.task_story = { id: "01A", pages: [] };
    ipc.answers.docs_with_task = [];
    shown(
      base({
        layered: undefined,
        status: "done",
        completed_at: "2026-08-12T10:00:00Z",
        log: [{ id: "01J", at: "2026-08-10T09:00:00Z", body: "the form was the slow part" }],
      }),
    );

    await waitFor(() => expect(screen.getByRole("button", { name: /Task log/ })).toBeTruthy());
    await userEvent.click(screen.getByRole("button", { name: /Task log/ }));

    expect(await screen.findByText(/the form was the slow part/)).toBeTruthy();
  });
});
