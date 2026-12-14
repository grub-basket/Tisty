import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import { fill, perCount } from "../locales";
import Detail from "../ui/Detail";
import { knowAgents } from "../who";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: () => Promise.resolve() }));

const task = (extra: Partial<Task> = {}): Task =>
  ({
    id: "01T",
    title: "write the report",
    status: "open",
    priority: "do",
    order: "a0",
    steps: [],
    log: [],
    tags: [],
    ...extra,
  }) as unknown as Task;

const open = (one: Task) => {
  const done = vi.fn();
  render(
    <Detail
      task={one}
      lists={[]}
      known={[]}
      onCollapse={() => {}}
      onPatch={() => {}}
      onComplete={done}
      onDiscard={() => {}}
      onReopen={() => {}}
      onStillOpen={() => {}}
      onErase={() => {}}
      onFold={() => {}}
      onReadAs={() => {}}
      onClose={() => {}}
    />,
  );
  return done;
};

describe("finishing a task from a narrow card", () => {
  it("keeps the way to close in sight and folds the rest into the menu", async () => {
    const discard = vi.fn();
    render(
      <Detail
        task={task()}
        lists={[]}
        known={[]}
        expanded={false}
        onCollapse={() => {}}
        onPatch={() => {}}
        onComplete={() => {}}
        onDiscard={discard}
        onReopen={() => {}}
        onStillOpen={() => {}}
        onErase={() => {}}
        onFold={() => {}}
        onReadAs={() => {}}
        onClose={() => {}}
      />,
    );

    expect(screen.getByRole("button", { name: /complete/i })).toBeTruthy();
    expect(screen.queryByRole("button", { name: /not doing it/i })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "More" }));
    await userEvent.click(await screen.findByRole("menuitem", { name: /not doing it/i }));

    expect(discard).toHaveBeenCalled();
  });
});

describe("finishing a task from the panel", () => {
  it("completes it from the column", async () => {
    const done = open(task());

    await userEvent.click(screen.getByRole("button", { name: /complete/i }));

    expect(done).toHaveBeenCalled();
  });

  it("keeps the way out of a task it will not do", () => {
    open(task());

    expect(screen.getByRole("button", { name: /not doing it/i })).toBeTruthy();
  });

  it("offers to reopen instead once the task is settled", () => {
    open(task({ status: "done" }));

    expect(screen.queryByRole("button", { name: /complete/i })).toBeNull();
    expect(screen.getByRole("button", { name: /reopen/i })).toBeTruthy();
  });
});

describe("what an agent says is done", () => {
  afterEach(() => knowAgents({}));

  const marked = { at: "2026-08-06T18:40:00Z", by: "dev_agent", entry: "e1" };

  const shown = (one: Task) => {
    const back = vi.fn();
    render(
      <Detail
        task={one}
        lists={[]}
        known={[]}
        onCollapse={() => {}}
        onPatch={() => {}}
        onComplete={() => {}}
        onDiscard={() => {}}
        onReopen={() => {}}
        onStillOpen={back}
        onErase={() => {}}
        onFold={() => {}}
        onReadAs={() => {}}
        onClose={() => {}}
      />,
    );
    return back;
  };

  it("is said on the task itself, not only in the list", () => {
    shown(task({ resolved: marked } as Partial<Task>));

    expect(screen.getByText("An agent says this is done")).toBeTruthy();
  });

  it("can be sent back without finishing it", async () => {
    const back = shown(task({ resolved: marked } as Partial<Task>));

    await userEvent.click(screen.getByRole("button", { name: /still to do/i }));

    expect(back).toHaveBeenCalled();
    expect(
      screen.getByRole("button", { name: /complete/i }),
      "finishing it is still there, and still the person's",
    ).toBeTruthy();
  });

  // The mark names the client that spoke — what the person recognises — never the device's
  // tree-and-number nickname, which names nothing to them.
  it("calls the agent by the client it spoke through", () => {
    knowAgents(
      { dev_agent: "peral 76" },
      { clients: { "claude-code": "Claude Code", codex: "Codex" } },
    );
    shown(task({ resolved: { ...marked, by: "dev_agent", via: "claude-code" } } as Partial<Task>));

    expect(screen.getByText("Claude Code says this is done")).toBeTruthy();
    expect(screen.queryByText(/peral 76/)).toBeNull();
  });

  it("falls back to saying it was an agent when the name is not known here", () => {
    knowAgents({});
    shown(task({ resolved: { ...marked, by: "dev_gone" } } as Partial<Task>));

    expect(screen.getByText("An agent says this is done")).toBeTruthy();
  });

  it("signs each journal entry an agent wrote, and leaves the person's unsigned", () => {
    knowAgents(
      { dev_agent: "peral 76" },
      { clients: { "claude-code": "Claude Code", codex: "Codex" } },
    );
    shown(
      task({
        resolved: marked,
        log: [
          {
            id: "l1",
            at: "2026-08-06T18:40:00Z",
            body: "0 errores",
            by: "dev_agent",
            via: "codex",
          },
          { id: "l0", at: "2026-08-05T18:40:00Z", body: "de antes", by: "dev_agent" },
          { id: "l2", at: "2026-08-06T19:00:00Z", body: "lo apunto yo", by: "dev_laptop" },
        ],
      } as Partial<Task>),
    );

    expect(screen.getByText("by Codex")).toBeTruthy();
    expect(screen.getByText("by an agent")).toBeTruthy();
    expect(screen.queryByText("by dev_laptop")).toBeNull();
    expect(screen.queryByText(/peral 76/)).toBeNull();
  });

  it("says nothing on a task no agent spoke for", () => {
    shown(task());

    expect(screen.queryByText("An agent says this is done")).toBeNull();
    expect(screen.queryByRole("button", { name: /still to do/i })).toBeNull();
  });
});

describe("erasing what is already archived", () => {
  const shown = (one: Task, onErase = vi.fn()) => {
    render(
      <Detail
        task={one}
        lists={[]}
        known={[]}
        onCollapse={() => {}}
        onPatch={() => {}}
        onComplete={() => {}}
        onDiscard={() => {}}
        onReopen={() => {}}
        onStillOpen={() => {}}
        onErase={onErase}
        onFold={() => {}}
        onReadAs={() => {}}
        onClose={() => {}}
      />,
    );
    return onErase;
  };

  // The pair that moves the task sits in the footer; what is left waits behind «More».
  const behindMore = async () => {
    await userEvent.click(screen.getByRole("button", { name: /^more$/i }));
    return screen.getByRole("menu");
  };
  const noMore = () => screen.queryByRole("button", { name: /^more$/i });

  it("is offered on a dropped task, behind «more»", async () => {
    const erased = shown(task({ status: "dropped" }));
    await behindMore();

    await userEvent.click(screen.getByRole("menuitem", { name: /^erase$/i }));

    expect(erased).toHaveBeenCalled();
  });

  it("is offered on a completed task that was put away", async () => {
    shown(task({ status: "done", hidden: true }));
    await behindMore();

    expect(screen.getByRole("menuitem", { name: /^erase$/i })).toBeTruthy();
  });

  // A trace goes directly: the person closed it and nothing was written on it. Hiding it
  // first is no longer the step that makes it erasable.
  it("is offered on a completed trace still in plain sight", async () => {
    shown(task({ status: "done" }));
    await behindMore();

    expect(screen.getByRole("menuitem", { name: /^erase$/i })).toBeTruthy();
  });

  it("is never offered on a story, hidden or not, until it is moved to the trace", async () => {
    const story = { status: "done" as const, volume: { prose: 3, journal: 3 } };
    shown(task(story));
    await behindMore();
    expect(screen.queryByRole("menuitem", { name: /^erase$/i })).toBeNull();
    expect(screen.getByRole("menuitem", { name: /move to the trace/i })).toBeTruthy();
    cleanup();

    shown(task({ ...story, hidden: true }));
    await behindMore();
    expect(screen.queryByRole("menuitem", { name: /^erase$/i })).toBeNull();
    cleanup();

    shown(task({ ...story, read_as: "trace" }));
    await behindMore();
    expect(screen.getByRole("menuitem", { name: /^erase$/i })).toBeTruthy();
    expect(screen.getByRole("menuitem", { name: /move to the stories/i })).toBeTruthy();
  });

  it("is never offered on a trace kept as a story, nor on a turn of a routine", async () => {
    shown(task({ status: "done", read_as: "story" }));
    await behindMore();
    expect(screen.queryByRole("menuitem", { name: /^erase$/i })).toBeNull();
    cleanup();

    shown(task({ status: "done", after: "01S" }));
    expect(noMore()).toBeNull();
  });

  it("is never offered while the task is open", async () => {
    shown(task({ status: "open" }));
    const more = screen.queryByRole("button", { name: /^more$/i });
    if (more) await userEvent.click(more);

    expect(screen.queryByRole("menuitem", { name: /^erase$/i })).toBeNull();
    expect(screen.queryByRole("menuitem", { name: /move to the/i })).toBeNull();
  });

  it("converts through the handler and hides or shows through the other", async () => {
    const readAs = vi.fn();
    const folds = vi.fn();
    render(
      <Detail
        task={task({ status: "done" })}
        lists={[]}
        known={[]}
        onCollapse={() => {}}
        onPatch={() => {}}
        onComplete={() => {}}
        onDiscard={() => {}}
        onReopen={() => {}}
        onStillOpen={() => {}}
        onErase={() => {}}
        onFold={folds}
        onReadAs={readAs}
        onClose={() => {}}
      />,
    );

    await userEvent.click(screen.getByRole("button", { name: /^more$/i }));
    await userEvent.click(screen.getByRole("menuitem", { name: /move to the stories/i }));
    expect(readAs).toHaveBeenCalledWith("story");

    await userEvent.click(screen.getByRole("button", { name: /^hide it$/i }));
    expect(folds).toHaveBeenCalledWith(true);
  });
});

describe("what an agent says should not be done", () => {
  const marked = { at: "2026-08-06T18:40:00Z", by: "dev_agent", entry: "e1", drop: true };

  const shown = (one: Task) => {
    const on = { complete: vi.fn(), discard: vi.fn(), back: vi.fn() };
    render(
      <Detail
        task={one}
        lists={[]}
        known={[]}
        onCollapse={() => {}}
        onPatch={() => {}}
        onComplete={on.complete}
        onDiscard={on.discard}
        onReopen={() => {}}
        onStillOpen={on.back}
        onErase={() => {}}
        onFold={() => {}}
        onReadAs={() => {}}
        onClose={() => {}}
      />,
    );
    return on;
  };

  it("says so, and not that it is done", () => {
    shown(task({ resolved: marked } as Partial<Task>));

    expect(screen.getByText("An agent says this should not be done")).toBeTruthy();
    expect(screen.queryByText("An agent says this is done")).toBeNull();
  });

  it("puts dropping it first, which is what confirming the word means", async () => {
    const on = shown(task({ resolved: marked } as Partial<Task>));

    await userEvent.click(screen.getByRole("button", { name: /not doing it/i }));

    expect(on.discard).toHaveBeenCalled();
    expect(on.complete).not.toHaveBeenCalled();
  });

  it("can be sent back like any other word", async () => {
    const on = shown(task({ resolved: marked } as Partial<Task>));

    await userEvent.click(screen.getByRole("button", { name: /still to do/i }));

    expect(on.back).toHaveBeenCalled();
  });
});

describe("what a task leaves open beside its close", () => {
  const branches = Array.from({ length: 2 }, (_, i) => ({
    id: `r${i}`,
    kind: "pr",
    stage: "open",
    title: `b${i}`,
  }));
  const marked = { at: "2026-08-06T18:40:00Z", by: "dev_agent", entry: "e1" };

  it("is said beside the Done button of an open task with open records", () => {
    open(task({ records: branches } as Partial<Task>));

    const line = document.querySelector("[data-left-open]");
    expect(line?.textContent).toBe(fill("leftOpen", perCount("leftOpenBranches", 2)));
    expect(line?.nextElementSibling).toBe(screen.getByTestId("task-done"));
  });

  it("is absent with no open records", () => {
    open(task({ records: [] } as Partial<Task>));

    expect(document.querySelector("[data-left-open]")).toBeNull();
  });

  it("is absent when the agent's word is that it will not be done", () => {
    open(task({ records: branches, resolved: { ...marked, drop: true } } as Partial<Task>));

    expect(document.querySelector("[data-left-open]")).toBeNull();
  });

  it("says the steps an agent's done set aside in its banner, and not for a drop", () => {
    open(
      task({
        resolved: marked,
        volume: { steps_discarded: 2 },
      } as unknown as Partial<Task>),
    );

    expect(document.querySelector("[data-set-aside]")?.textContent).toContain(
      perCount("saidStepsDiscarded", 2),
    );
    cleanup();
    open(
      task({
        resolved: { ...marked, drop: true },
        volume: { steps_discarded: 2 },
      } as unknown as Partial<Task>),
    );

    expect(document.querySelector("[data-set-aside]")).toBeNull();
  });
});
