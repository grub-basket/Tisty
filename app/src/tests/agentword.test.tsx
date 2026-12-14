import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import type { PartLayer, TaskRecord } from "../layered";
import { fill, perCount, t } from "../locales";
import AgentWord, {
  agentWords,
  confirmWord,
  discardedSaid,
  leftOpenOf,
  partLeftOpen,
} from "../ui/AgentWord";
import TaskList from "../ui/TaskList";
import { knowAgents } from "../who";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

const task = (said?: { drop?: boolean; via?: string }, more: Partial<Task> = {}): Task =>
  ({
    id: "1",
    title: "pasar biome",
    status: "open",
    priority: "unset",
    order: "a0",
    tags: [],
    reminders: [],
    resolved: said && { at: "2026-08-06T18:40:00Z", by: "dev_agent", entry: "e1", ...said },
    ...more,
  }) as unknown as Task;

const REPEATS = { every: 1, unit: "week" } as unknown as Task["repeat"];

let listening = new AbortController();

afterEach(() => {
  listening.abort();
  listening = new AbortController();
  knowAgents({}, { clients: {} });
});

describe("the words an agent's claim carries", () => {
  it("says nothing for a task nobody spoke about", () => {
    expect(agentWords(task(), "agent")).toBeUndefined();
  });

  it.each([
    [false, "saidMarkDone"],
    [true, "saidMarkNotDoing"],
  ] as const)("is short when the signing is a mark (drop %s)", (drop, key) => {
    expect(agentWords(task({ drop, via: "claude" }), "mark")).toBe(t(key));
  });

  it.each([
    [false, "agentSaidDone"],
    [true, "agentSaidNotDoing"],
  ] as const)("is anonymous when the signing is an agent (drop %s)", (drop, key) => {
    expect(agentWords(task({ drop, via: "claude" }), "agent")).toBe(t(key));
  });

  it.each([
    [false, "agentNamedSaidDone"],
    [true, "agentNamedSaidNotDoing"],
  ] as const)("names the client when the signing is named (drop %s)", (drop, key) => {
    knowAgents({}, { clients: { claude: "Claude Code" } });

    expect(agentWords(task({ drop, via: "claude" }), "named")).toBe(fill(key, "Claude Code"));
  });

  it.each([
    [false, "agentSaidDone"],
    [true, "agentSaidNotDoing"],
  ] as const)("falls back to an agent when no client is known (drop %s)", (drop, key) => {
    expect(agentWords(task({ drop }), "named")).toBe(t(key));
  });
});

describe("the word that confirms", () => {
  it("completes what was said done", () => {
    expect(confirmWord(task({}))).toBe(t("markDone"));
  });

  it("discards what was said not to be done", () => {
    expect(confirmWord(task({ drop: true }))).toBe(t("discardIt"));
  });

  it("ends the repeat of a repeating task said not to be done", () => {
    const repeating = task({ drop: true }, { repeat: REPEATS });

    expect(confirmWord(repeating)).toBe(t("endRepeat"));
  });
});

describe("the card under a task an agent spoke about", () => {
  const show = (one: Task) => {
    const onConfirm = vi.fn();
    const onKeepOpen = vi.fn();
    const clicked = vi.fn();
    const { container } = render(
      <div>
        <AgentWord task={one} signing="agent" onConfirm={onConfirm} onKeepOpen={onKeepOpen} />
      </div>,
    );
    document.body.addEventListener("click", clicked, { signal: listening.signal });
    return { container, onConfirm, onKeepOpen, clicked };
  };

  it("renders nothing without a word from an agent", () => {
    const { container } = show(task());

    expect(container.querySelector("button")).toBeNull();
  });

  it.each(["done", "dropped"] as const)("renders nothing once the task is %s", (status) => {
    const { container } = show(task({}, { status }));

    expect(container.querySelector("button")).toBeNull();
  });

  it("shows the words and both buttons", () => {
    show(task({}));

    expect(screen.getByText(t("agentSaidDone"))).toBeTruthy();
    expect(screen.getByRole("button", { name: new RegExp(t("markDone")) })).toBeTruthy();
    expect(screen.getByRole("button", { name: new RegExp(t("stillOpen")) })).toBeTruthy();
  });

  it("confirms with the task, without clicking the row", async () => {
    const one = task({});
    const { onConfirm, onKeepOpen, clicked } = show(one);

    await userEvent.click(screen.getByRole("button", { name: new RegExp(t("markDone")) }));

    expect(onConfirm).toHaveBeenCalledWith(one);
    expect(onKeepOpen).not.toHaveBeenCalled();
    expect(clicked).not.toHaveBeenCalled();
  });

  it("keeps the task open with the task, without clicking the row", async () => {
    const one = task({ drop: true });
    const { onConfirm, onKeepOpen, clicked } = show(one);

    await userEvent.click(screen.getByRole("button", { name: new RegExp(t("stillOpen")) }));

    expect(onKeepOpen).toHaveBeenCalledWith(one);
    expect(onConfirm).not.toHaveBeenCalled();
    expect(clicked).not.toHaveBeenCalled();
  });

  it("keeps keys pressed on its buttons from reaching the row", async () => {
    const reached = vi.fn();
    document.body.addEventListener("keydown", reached, { signal: listening.signal });
    show(task({}));

    screen.getByRole("button", { name: new RegExp(t("markDone")) }).focus();
    await userEvent.keyboard("{Enter}");
    screen.getByRole("button", { name: new RegExp(t("stillOpen")) }).focus();
    await userEvent.keyboard("x");

    expect(reached).not.toHaveBeenCalled();
  });

  it("marks the signing as a mark with a diamond and the full words on hover", () => {
    render(<AgentWord task={task({})} signing="mark" onConfirm={vi.fn()} onKeepOpen={vi.fn()} />);

    const words = screen.getByText(t("saidMarkDone"));

    expect(words.textContent).toBe(`◆ ${t("saidMarkDone")}`);
    expect(words.getAttribute("title")).toBe(t("agentSaidDone"));
  });

  it("explains why ending a repeat is not like the other discards", () => {
    const repeating = task({ drop: true }, { repeat: REPEATS });
    render(<AgentWord task={repeating} signing="agent" onConfirm={vi.fn()} onKeepOpen={vi.fn()} />);

    expect(
      screen.getByRole("button", { name: new RegExp(t("endRepeat")) }).getAttribute("title"),
    ).toBe(t("endRepeatWhy"));
  });
});

const record = (kind: TaskRecord["kind"], stage: TaskRecord["stage"], url?: string) =>
  ({ id: `${kind}${stage}${url ?? ""}`, kind, stage, title: "x", url }) as TaskRecord;

describe("what a done word leaves open", () => {
  const PR = "https://github.com/o/r/pull/1";
  const left = (said: Parameters<typeof task>[0], records: TaskRecord[]) =>
    render(
      <AgentWord
        task={task(said, { records })}
        signing="agent"
        onConfirm={vi.fn()}
        onKeepOpen={vi.fn()}
      />,
    ).container.querySelector("[data-left-open]");

  it("shows a branch with no PR and an open PR beside the buttons", () => {
    const line = left({}, [record("pr", "open"), record("pr", "open", PR)]);

    expect(line?.textContent).toBe(
      fill("leftOpen", `${perCount("leftOpenBranches", 1)}, ${perCount("layerOpenPrs", 1)}`),
    );
    expect(line?.textContent).toBe("Still open: 1 branch with no PR, 1 open PR");
  });

  it("is absent with every record merged, solved or set aside", () => {
    const line = left({}, [
      record("pr", "merged", PR),
      record("issue", "solved"),
      record("pending", "discarded"),
    ]);

    expect(line).toBeNull();
    expect(leftOpenOf(task({}, { records: [record("pr", "merged", PR)] }))).toBeUndefined();
  });

  it("is absent for a word that says it will not be done", () => {
    expect(left({ drop: true }, [record("pr", "open"), record("pr", "open", PR)])).toBeNull();
  });

  it("is absent with no records at all", () => {
    expect(left({}, [])).toBeNull();
    expect(leftOpenOf(task({}))).toBeUndefined();
  });
});

describe("the steps an agent's done set aside", () => {
  const aside = (said: Parameters<typeof task>[0], discarded?: number) =>
    render(
      <AgentWord
        task={task(said, { volume: { steps_discarded: discarded } as Task["volume"] })}
        signing="agent"
        onConfirm={vi.fn()}
        onKeepOpen={vi.fn()}
      />,
    ).container.querySelector("[data-set-aside]");

  it("says how many beside the done word", () => {
    expect(aside({}, 2)?.textContent).toBe(perCount("saidStepsDiscarded", 2));
    expect(aside({}, 2)?.textContent).toBe("2 steps discarded");
  });

  it("says nothing with none set aside, or beside a word that will not be done", () => {
    expect(aside({}, 0)).toBeNull();
    expect(aside({}, undefined)).toBeNull();
    expect(aside({ drop: true }, 2)).toBeNull();
  });

  it("words one and none", () => {
    expect(discardedSaid(1)).toBe(perCount("saidStepsDiscarded", 1));
    expect(discardedSaid(0)).toBeUndefined();
    expect(discardedSaid(undefined)).toBeUndefined();
  });
});

describe("what a part leaves open", () => {
  const PR = "https://github.com/o/r/pull/1";
  const part = (more: Partial<PartLayer>) =>
    ({ id: "p", title: "p", stage: "open", prs: [], issues: 0, ...more }) as unknown as PartLayer;

  it("counts its pull requests, issues and pending items", () => {
    const said = partLeftOpen(
      part({
        prs: [record("pr", "open"), record("pr", "open", PR), record("pr", "merged", PR)],
        issues: 2,
        pending: 1,
      }),
    );

    expect(said).toBe(
      fill(
        "leftOpen",
        [
          perCount("leftOpenBranches", 1),
          perCount("layerOpenPrs", 1),
          perCount("layerOpenIssues", 2),
          perCount("layerOpenPending", 1),
        ].join(", "),
      ),
    );
  });

  it("counts pending and issues with no pull request, and nothing with nothing open", () => {
    expect(partLeftOpen(part({ issues: 1, pending: 2 }))).toBe(
      fill("leftOpen", `${perCount("layerOpenIssues", 1)}, ${perCount("layerOpenPending", 2)}`),
    );
    expect(partLeftOpen(part({}))).toBeUndefined();
    expect(partLeftOpen(part({ prs: [record("pr", "merged", PR)] }))).toBeUndefined();
  });
});

describe("the list of tasks", () => {
  const list = (props: { onConfirm?: () => void; onKeepOpen?: () => void }) =>
    render(
      <TaskList
        tasks={[task({})]}
        lists={[]}
        title="Open"
        confirming
        onSelect={() => {}}
        {...props}
      />,
    );

  it("shows the card when both answers are wired", () => {
    list({ onConfirm: vi.fn(), onKeepOpen: vi.fn() });

    expect(screen.getByText(t("agentSaidDone"))).toBeTruthy();
  });

  it.each([[{ onConfirm: vi.fn() }], [{ onKeepOpen: vi.fn() }], [{}]])(
    "keeps the card away unless both answers are wired",
    (props) => {
      list(props);

      expect(screen.queryByText(t("agentSaidDone"))).toBeNull();
    },
  );
});
