import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Carrying, Wired } from "../core";
import { adopt, t } from "../locales";
import type { RelayRow } from "../relaying";
import PickUp from "../ui/PickUp";

const bus = vi.hoisted(() => ({
  heard: new Map<string, () => void>(),
  once: new Map<string, () => void>(),
}));
vi.mock("@tauri-apps/api/event", () => ({
  once: (named: string, fn: () => void) => {
    bus.once.set(named, fn);
    return Promise.resolve(() => bus.once.delete(named));
  },
  listen: (named: string, fn: () => void) => {
    bus.heard.set(named, fn);
    return Promise.resolve(() => bus.heard.delete(named));
  },
  emit: () => Promise.resolve(),
}));

const order = vi.hoisted(() => ({
  seen: [] as string[],
  handOverFails: false,
}));
const core = vi.hoisted(() => ({
  rows: [] as unknown[],
  older: 0,
  passFails: false,
  relayPass: vi.fn(),
  relayShow: vi.fn(),
  hand: null as unknown,
  handFails: false,
  sync: {} as unknown,
  watched: null as unknown,
  copyFails: false as false | "left" | "plain",
  copiedFails: false,
  syncFails: false,
  queue: [] as Promise<unknown>[],
  relayCard: vi.fn(),
  relayCopy: vi.fn(),
  copied: vi.fn(),
  watchedAgents: vi.fn(),
  taskOf: vi.fn(),
  taskFails: false,
}));

vi.mock("../relaying", async (real) => ({
  ...(await real<typeof import("../relaying")>()),
  relayCard: (older?: boolean) => {
    core.relayCard(older);
    return (
      core.queue.shift() ??
      Promise.resolve(core.rows == null ? core.rows : { rows: core.rows, older: core.older })
    );
  },
  relayPass: (task: string, seen: string) => {
    core.relayPass(task, seen);
    return core.passFails ? Promise.reject({ code: "relayPassGone" }) : Promise.resolve();
  },
  relayShow: (task: string) => {
    core.relayShow(task);
    return Promise.resolve();
  },
  relayCopy: (task: string) => {
    core.relayCopy(task);
    return core.copyFails === "left"
      ? Promise.reject({ code: "relayNotLeft" })
      : core.copyFails
        ? Promise.reject(new Error("nope"))
        : Promise.resolve(`BLOCK ${task}`);
  },
  relayHandLines: () =>
    core.handFails ? Promise.reject(new Error("nope")) : Promise.resolve(core.hand),
  handOverRecord: () => {
    order.seen.push("relay_hand_over");
    return order.handOverFails ? Promise.reject(new Error("other branch")) : Promise.resolve();
  },
}));

vi.mock("../core", async (real) => ({
  ...(await real<typeof import("../core")>()),
  copied: (text: string) => {
    core.copied(text);
    return core.copiedFails ? Promise.reject(new Error("clip")) : Promise.resolve();
  },
  syncState: () =>
    core.syncFails ? Promise.reject(new Error("boom")) : Promise.resolve(core.sync),
  watchedAgents: () => {
    core.watchedAgents();
    return Promise.resolve(core.watched);
  },
  taskOf: (id: string) => {
    core.taskOf(id);
    return core.taskFails ? Promise.reject({ code: "gone" }) : Promise.resolve({ id });
  },
}));

const desk = vi.hoisted(() => ({
  carries: { current: { now: vi.fn() } as { now: () => Promise<unknown> } | undefined },
  setChosen: vi.fn(),
  setSelected: vi.fn(),
  opening: vi.fn(),
  setError: vi.fn(),
}));
vi.mock("../desk", () => ({ useDesk: () => desk, useDeskActs: () => desk }));

const row = (more: Partial<RelayRow> = {}): RelayRow => ({
  task: "01TASK",
  title: "Ship the relay",
  list: "Launch",
  at: "2026-06-10T08:00:00Z",
  client: "Claude Code",
  place: { kind: "here" },
  done: 1,
  all: 3,
  next: "Open the PR",
  stale: false,
  git: null,
  pending: false,
  old: false,
  passed: false,
  ...more,
});

const far = { kind: "named", name: "Studio" } as const;

const agent = (more: Partial<Wired> = {}): Wired => ({
  id: "claude",
  name: "Claude Code",
  at: "",
  wired: false,
  astray: false,
  maybe: false,
  byHand: false,
  manual: { file: "", snippet: "" },
  ...more,
});

const syncing = (more: Partial<Carrying> = {}) =>
  ({ chosen: "G:/Drive/tisty", asked: true, open: 0, archived: 0, ...more }) as Carrying;

const settle = () => act(() => Promise.resolve());

beforeEach(() => {
  adopt("en");
  localStorage.clear();
  sessionStorage.clear();
  bus.heard.clear();
  bus.once.clear();
  order.seen = [];
  order.handOverFails = false;
  desk.setError.mockClear();
  for (const one of [
    core.relayCard,
    core.relayPass,
    core.relayCopy,
    core.copied,
    core.watchedAgents,
  ]) {
    one.mockClear();
  }
  core.rows = [];
  core.older = 0;
  core.passFails = false;
  core.hand = null;
  core.handFails = false;
  core.queue = [];
  core.sync = syncing({ last: "2026-06-10T08:30:00Z" });
  core.watched = null;
  core.copyFails = false;
  core.copiedFails = false;
  core.syncFails = false;
  desk.setChosen.mockClear();
  desk.setSelected.mockClear();
  desk.opening.mockClear();
  core.taskOf.mockClear();
  core.taskFails = false;
  desk.carries.current = { now: vi.fn(() => Promise.resolve("came")) };
});

const mount = async () => {
  const view = render(<PickUp />);
  await settle();
  await settle();
  return view;
};

describe("the Pick up view", () => {
  it("is a page of its own: title, lead and what it is for", async () => {
    core.rows = [row()];
    await mount();

    expect(screen.getByRole("heading", { level: 1, name: "Pick up" })).toBeTruthy();
    expect(screen.getByText(t("pickupLead"))).toBeTruthy();
    expect(screen.getByText(t("pickupWhat"))).toBeTruthy();
    expect(screen.getByText(t("pickupWhen"))).toBeTruthy();
    for (const key of ["pickupHandDoes", "pickupCopyDoes", "pickupConnectDoes", "pickupSyncDoes"]) {
      expect(screen.getByText(t(key as "pickupHandDoes")), key).toBeTruthy();
    }
  });

  it("says what each of the four buttons does even with nothing to pick up", async () => {
    core.rows = [];
    await mount();

    expect(screen.getByText(t("pickupHandDoes"))).toBeTruthy();
    expect(screen.getByText(t("pickupSyncDoes"))).toBeTruthy();
  });

  it("says nothing is waiting when no agent left an open task", async () => {
    core.rows = [];
    await mount();

    expect(screen.getByText(t("pickupEmpty"))).toBeTruthy();
    expect(screen.queryByRole("list")?.children.length ?? 0).toBe(0);
    expect(screen.queryByText(/ tasks? · /)).toBeNull();
  });

  it("does not say it is empty while the rows are still loading", async () => {
    core.queue = [new Promise<unknown>(() => {})];
    render(<PickUp />);
    await settle();

    expect(screen.queryByText(t("pickupEmpty"))).toBeNull();
    expect(screen.queryByText(/ tasks? · /)).toBeNull();
    expect(screen.getByRole("heading", { level: 1, name: "Pick up" })).toBeTruthy();
  });

  it("says empty, not a crash, when the rows come back null or undefined", async () => {
    for (const got of [null, undefined]) {
      core.rows = got as unknown as unknown[];
      const { unmount } = await mount();

      expect(screen.getByText(t("pickupEmpty"))).toBeTruthy();
      unmount();
    }
  });

  it("says empty when asking for the rows fails", async () => {
    core.queue = [Promise.reject(new Error("nope"))];
    await mount();

    expect(screen.getByText(t("pickupEmpty"))).toBeTruthy();
  });

  it("counts one task in the singular with the time of the newest", async () => {
    core.rows = [row()];
    await mount();

    expect(screen.getByText(/^1 task · /)).toBeTruthy();
    expect(screen.queryByText(/^1 tasks/)).toBeNull();
  });

  it("counts many tasks in the plural, naming the newest time", async () => {
    core.rows = [row(), row({ task: "02", title: "Other", at: "2026-06-10T09:00:00Z" })];
    await mount();

    expect(screen.getByText(/^2 tasks · the newest, /)).toBeTruthy();
  });

  it("has no Hide button, and nothing to hide in the storage", async () => {
    core.rows = [row()];
    await mount();

    expect(screen.queryByRole("button", { name: "Hide" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Ocultar" })).toBeNull();
    expect(localStorage.getItem("tisty.relayHidden")).toBeNull();
  });

  it("keeps showing the rows after an agent writes nothing newer", async () => {
    core.rows = [row()];
    localStorage.setItem("tisty.relaySeen", "2026-06-10T08:00:00Z");

    await mount();

    expect(screen.getByText("Ship the relay")).toBeTruthy();
  });

  it("shows each row with its list, who left it, how far it got and what is next", async () => {
    core.rows = [
      row(),
      row({ task: "02", title: "Pay the rent", list: null, client: null, all: 0, next: null }),
    ];

    await mount();

    expect(screen.getByRole("heading", { name: "Pick up" })).toBeTruthy();
    expect(screen.getByText("Ship the relay")).toBeTruthy();
    expect(screen.getByText("Launch")).toBeTruthy();
    expect(screen.getByText(/^Claude Code on this computer · /)).toBeTruthy();
    expect(screen.getByText("1 of 3 steps · next: «Open the PR»")).toBeTruthy();
    expect(screen.getByText("Pay the rent")).toBeTruthy();
    expect(screen.getByText(/^An agent on this computer · /)).toBeTruthy();
    expect(screen.getAllByRole("button", { name: "Copy for another agent" })).toHaveLength(2);
  });

  it("shows every row the agents left, not only a few", async () => {
    core.rows = [1, 2, 3, 4, 5].map((n) => row({ task: `0${n}`, title: `Task ${n}` }));

    await mount();

    for (const n of [1, 2, 3, 4, 5]) {
      expect(screen.getByText(`Task ${n}`)).toBeTruthy();
    }
    expect(screen.getAllByRole("button", { name: "Copy for another agent" })).toHaveLength(5);
  });

  it("says when a state is older than its steps", async () => {
    core.rows = [row({ stale: true })];

    await mount();

    expect(screen.getByText("Its state is older than its steps or notes.")).toBeTruthy();
  });

  it("asks for the task and opens it when its title is clicked", async () => {
    core.rows = [row()];
    await mount();

    await userEvent.click(screen.getByRole("button", { name: "Ship the relay" }));
    await settle();

    expect(core.taskOf).toHaveBeenCalledWith("01TASK");
    expect(desk.opening).toHaveBeenCalledWith({ id: "01TASK" });
    expect(desk.setError).not.toHaveBeenCalled();
  });

  it("says why and reads the rows again when the task cannot be opened", async () => {
    core.rows = [row()];
    core.taskFails = true;
    await mount();
    const before = core.relayCard.mock.calls.length;

    await userEvent.click(screen.getByRole("button", { name: "Ship the relay" }));
    await settle();

    expect(desk.opening).not.toHaveBeenCalled();
    expect(desk.setError).toHaveBeenCalledTimes(1);
    expect(core.relayCard.mock.calls.length).toBeGreaterThan(before);
  });

  it("refreshes when something stirred, was carried, was brought or was relayed", async () => {
    core.rows = [row()];
    await mount();

    for (const name of ["stirred", "carried", "brought", "relayed"]) {
      const before = core.relayCard.mock.calls.length;
      expect(bus.heard.has(name), name).toBe(true);
      await act(async () => bus.heard.get(name)?.());
      expect(core.relayCard.mock.calls.length, name).toBe(before + 1);
    }
  });

  it("shows the latest answer when an older refresh resolves after a newer one", async () => {
    await mount();
    let older: (rows: unknown) => void = () => {};
    let newer: (rows: unknown) => void = () => {};
    core.queue = [
      new Promise<unknown>((done) => (older = done)),
      new Promise<unknown>((done) => (newer = done)),
    ];

    await act(async () => bus.heard.get("stirred")?.());
    await act(async () => bus.heard.get("stirred")?.());
    await act(async () => newer({ rows: [row({ task: "02", title: "Newer list" })], older: 0 }));
    expect(screen.getByText("Newer list")).toBeTruthy();

    await act(async () => older({ rows: [row({ task: "01", title: "Older list" })], older: 0 }));

    expect(screen.getByText("Newer list")).toBeTruthy();
    expect(screen.queryByText("Older list")).toBeNull();
  });

  it("stops listening when it leaves", async () => {
    core.rows = [row()];
    const { unmount } = await mount();
    expect(bus.heard.size).toBeGreaterThan(0);

    unmount();
    await settle();

    expect(bus.heard.size).toBe(0);
  });
});

describe("copying a task for another agent", () => {
  it("asks for the block, copies it and says Copied for a second and a half", async () => {
    core.rows = [row()];
    await mount();

    await userEvent.click(screen.getByRole("button", { name: "Copy for another agent" }));
    await settle();

    expect(core.relayCopy).toHaveBeenCalledWith("01TASK");
    expect(core.copied).toHaveBeenCalledWith("BLOCK 01TASK");
    expect(screen.getByRole("button", { name: "Copied" })).toBeTruthy();

    await act(() => vi.advanceTimersByTimeAsync(1_400));
    expect(screen.getByRole("button", { name: "Copied" })).toBeTruthy();
    await act(() => vi.advanceTimersByTimeAsync(200));
    expect(screen.getByRole("button", { name: "Copy for another agent" })).toBeTruthy();
  });

  it("marks only the row that was copied", async () => {
    core.rows = [row(), row({ task: "02", title: "Other" })];
    await mount();

    await userEvent.click(screen.getAllByRole("button", { name: "Copy for another agent" })[1]);
    await settle();

    expect(core.relayCopy).toHaveBeenCalledWith("02");
    expect(screen.getAllByRole("button", { name: "Copy for another agent" })).toHaveLength(1);
    expect(screen.getAllByRole("button", { name: "Copied" })).toHaveLength(1);
  });

  it("says nothing and copies nothing when the block cannot be made", async () => {
    core.rows = [row()];
    core.copyFails = "plain";
    await mount();

    await userEvent.click(screen.getByRole("button", { name: "Copy for another agent" }));
    await settle();

    expect(core.copied).not.toHaveBeenCalled();
    expect(screen.queryByRole("button", { name: "Copied" })).toBeNull();
  });
});

describe("when copying fails", () => {
  it("says the task is no longer open and reads the rows again", async () => {
    core.rows = [row()];
    core.copyFails = "left";
    await mount();
    const before = core.relayCard.mock.calls.length;

    await userEvent.click(screen.getByRole("button", { name: "Copy for another agent" }));
    await settle();

    expect(desk.setError).toHaveBeenCalledWith(
      "That task is no longer open, so there is nothing to copy.",
    );
    expect(core.copied).not.toHaveBeenCalled();
    expect(core.relayCard.mock.calls.length).toBeGreaterThan(before);
  });

  it("says it could not reach the clipboard and reads the rows again", async () => {
    core.rows = [row()];
    core.copiedFails = true;
    await mount();
    const before = core.relayCard.mock.calls.length;

    await userEvent.click(screen.getByRole("button", { name: "Copy for another agent" }));
    await settle();

    expect(desk.setError).toHaveBeenCalledWith("It could not be copied to the clipboard.");
    expect(screen.queryByRole("button", { name: "Copied" })).toBeNull();
    expect(core.relayCard.mock.calls.length).toBeGreaterThan(before);
  });
});

describe("handing over, in order", () => {
  it("records the hand over first and only then syncs", async () => {
    core.rows = [row()];
    const now = vi.fn(() => {
      order.seen.push("now");
      return Promise.resolve("came");
    });
    desk.carries.current = { now };
    await mount();

    await userEvent.click(
      screen.getByRole("button", { name: "Get it ready for another computer" }),
    );
    await settle();

    expect(order.seen).toEqual(["relay_hand_over", "now"]);
    expect(screen.getByText("Done: your tasks travel now.")).toBeTruthy();
  });

  it("still syncs when recording the hand over is refused", async () => {
    core.rows = [row()];
    order.handOverFails = true;
    const now = vi.fn(() => {
      order.seen.push("now");
      return Promise.resolve("came");
    });
    desk.carries.current = { now };
    await mount();

    await userEvent.click(
      screen.getByRole("button", { name: "Get it ready for another computer" }),
    );
    await settle();

    expect(order.seen).toEqual(["relay_hand_over", "now"]);
    expect(screen.getByText("Done: your tasks travel now.")).toBeTruthy();
  });
});

describe("handing over", () => {
  it("asks again every two seconds while the round is busy and shows the success", async () => {
    core.rows = [row()];
    const now = vi
      .fn<() => Promise<unknown>>()
      .mockResolvedValueOnce("busy")
      .mockResolvedValueOnce("busy")
      .mockResolvedValueOnce("came");
    desk.carries.current = { now };
    await mount();

    await userEvent.click(
      screen.getByRole("button", { name: "Get it ready for another computer" }),
    );
    await settle();
    expect(now).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("button", { name: "Syncing…" })).toBeTruthy();

    await act(() => vi.advanceTimersByTimeAsync(1_900));
    expect(now).toHaveBeenCalledTimes(1);
    await act(() => vi.advanceTimersByTimeAsync(200));
    expect(now).toHaveBeenCalledTimes(2);
    expect(screen.queryByText("Done: your tasks travel now.")).toBeNull();

    await act(() => vi.advanceTimersByTimeAsync(2_000));
    expect(now).toHaveBeenCalledTimes(3);
    expect(screen.getByText("Done: your tasks travel now.")).toBeTruthy();
  });

  it("gives up as a failure when it stays busy for more than ninety seconds", async () => {
    core.rows = [row()];
    const now = vi.fn(() => Promise.resolve("busy"));
    desk.carries.current = { now };
    await mount();

    await userEvent.click(
      screen.getByRole("button", { name: "Get it ready for another computer" }),
    );
    await act(() => vi.advanceTimersByTimeAsync(80_000));
    expect(screen.getByRole("button", { name: "Syncing…" })).toBeTruthy();

    await act(() => vi.advanceTimersByTimeAsync(12_000));

    expect(screen.getByText(/^It did not sync;/)).toBeTruthy();
    const calls = now.mock.calls.length;
    await act(() => vi.advanceTimersByTimeAsync(10_000));
    expect(now.mock.calls.length).toBe(calls);
  });

  it("does not ask again when the card is gone after the busy retry was scheduled", async () => {
    core.rows = [row()];
    const now = vi.fn(() => Promise.resolve("busy"));
    desk.carries.current = { now };
    const { unmount } = await mount();

    await userEvent.click(
      screen.getByRole("button", { name: "Get it ready for another computer" }),
    );
    await settle();
    expect(now).toHaveBeenCalledTimes(1);

    unmount();
    await act(() => vi.advanceTimersByTimeAsync(10_000));

    expect(now).toHaveBeenCalledTimes(1);
  });

  it("does not ask again when the card is gone before the busy answer arrives", async () => {
    core.rows = [row()];
    let answer: (said: string) => void = () => {};
    const now = vi.fn(() => new Promise<unknown>((done) => (answer = done)));
    desk.carries.current = { now };
    const { unmount } = await mount();

    await userEvent.click(
      screen.getByRole("button", { name: "Get it ready for another computer" }),
    );
    expect(now).toHaveBeenCalledTimes(1);

    unmount();
    await act(async () => answer("busy"));
    await act(() => vi.advanceTimersByTimeAsync(10_000));

    expect(now).toHaveBeenCalledTimes(1);
  });

  it("syncs now, shows it running, then the success and what to check in git", async () => {
    core.rows = [row()];
    let finish: (said: string) => void = () => {};
    const now = vi.fn(() => new Promise<unknown>((done) => (finish = done)));
    desk.carries.current = { now };
    await mount();

    await userEvent.click(
      screen.getByRole("button", { name: "Get it ready for another computer" }),
    );

    expect(now).toHaveBeenCalledTimes(1);
    expect((screen.getByRole("button", { name: "Syncing…" }) as HTMLButtonElement).disabled).toBe(
      true,
    );

    await act(async () => finish("came"));

    expect(screen.getByText("Done: your tasks travel now.")).toBeTruthy();
    expect(screen.getByText("git status")).toBeTruthy();
    expect(
      (
        screen.getByRole("button", {
          name: "Get it ready for another computer",
        }) as HTMLButtonElement
      ).disabled,
    ).toBe(false);
  });

  it("says it did not sync, and still shows git status, when the round gave nothing", async () => {
    core.rows = [row()];
    desk.carries.current = { now: vi.fn(() => Promise.resolve(undefined)) };
    await mount();

    await userEvent.click(
      screen.getByRole("button", { name: "Get it ready for another computer" }),
    );
    await settle();

    expect(screen.getByText(/^It did not sync;/)).toBeTruthy();
    expect(screen.getByText("git status")).toBeTruthy();
    expect(screen.queryByText("Done: your tasks travel now.")).toBeNull();
  });

  it("reads the rows again once the round ends", async () => {
    core.rows = [row()];
    await mount();
    const before = core.relayCard.mock.calls.length;

    await userEvent.click(
      screen.getByRole("button", { name: "Get it ready for another computer" }),
    );
    await settle();

    expect(core.relayCard.mock.calls.length).toBeGreaterThan(before);
  });

  it("is a failure when there is no sync to run", async () => {
    core.rows = [row()];
    desk.carries.current = undefined;
    await mount();

    await userEvent.click(
      screen.getByRole("button", { name: "Get it ready for another computer" }),
    );
    await settle();

    expect(screen.getByText(/^It did not sync;/)).toBeTruthy();
  });
});

describe("connecting an agent here", () => {
  it("offers it only for rows from another computer and an agent that can be connected", async () => {
    core.rows = [row({ place: far })];
    core.watched = { agent: { on: true }, seen: [agent()] };

    await mount();

    expect(screen.getByText(/^These tasks come from another computer/)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Connect and continue" }));

    const chosen = desk.setChosen.mock.calls[0][0];
    expect(chosen).toMatchObject({ named: "keeping", tab: "agents", shelf: "wired" });
  });

  it("does not offer it when every row is from this computer", async () => {
    core.rows = [row()];
    core.watched = { agent: { on: true }, seen: [agent()] };

    await mount();

    expect(screen.queryByRole("button", { name: "Connect and continue" })).toBeNull();
    expect(core.watchedAgents).not.toHaveBeenCalled();
  });

  it("does not offer it when no agent could be connected", async () => {
    core.rows = [row({ place: far })];
    core.watched = { agent: { on: true }, seen: [agent({ byHand: true })] };

    await mount();

    expect(screen.queryByRole("button", { name: "Connect and continue" })).toBeNull();
  });

  it("does not offer it when one agent is already connected", async () => {
    core.rows = [row({ place: far })];
    core.watched = { agent: { on: true }, seen: [agent({ wired: true })] };

    await mount();

    expect(screen.queryByRole("button", { name: "Connect and continue" })).toBeNull();
    expect(screen.queryByText(/is connected:/)).toBeNull();
  });

  it("keeps offering it after the click while no agent is connected", async () => {
    core.rows = [row({ place: far })];
    core.watched = { agent: { on: true }, seen: [agent()] };
    await mount();

    await userEvent.click(screen.getByRole("button", { name: "Connect and continue" }));

    expect(sessionStorage.getItem("tisty.relayWent")).toBe("yes");
    expect(screen.getByRole("button", { name: "Connect and continue" })).toBeTruthy();
    expect(screen.queryByText(/^Claude Code is connected:/)).toBeNull();
  });

  it("drops the button and says what to do once the agent is connected after the click", async () => {
    core.rows = [row({ place: far })];
    core.watched = { agent: { on: true }, seen: [agent()] };
    const { unmount } = await mount();
    await userEvent.click(screen.getByRole("button", { name: "Connect and continue" }));
    unmount();

    core.watched = { agent: { on: true }, seen: [agent({ wired: true })] };
    await mount();

    expect(screen.getByText(/^Claude Code is connected:/)).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Connect and continue" })).toBeNull();
  });

  it("shows the connected notice here, forgets the flag, and does not repeat it on a new card", async () => {
    core.rows = [row({ place: far })];
    core.watched = { agent: { on: true }, seen: [agent({ wired: true })] };
    sessionStorage.setItem("tisty.relayWent", "yes");

    const { unmount } = await mount();

    expect(screen.getByText(/^Claude Code is connected:/)).toBeTruthy();
    expect(sessionStorage.getItem("tisty.relayWent")).toBeNull();
    await settle();
    expect(screen.getByText(/^Claude Code is connected:/)).toBeTruthy();
    unmount();

    await mount();

    expect(screen.queryByText(/is connected:/)).toBeNull();
  });

  it("still offers it when the watch of agents is off", async () => {
    core.rows = [row({ place: far })];
    core.watched = { agent: { on: false }, seen: [agent({ wired: true })] };

    await mount();

    expect(screen.getByRole("button", { name: "Connect and continue" })).toBeTruthy();
  });
});

describe("the foot of the card", () => {
  it("says when it last synced", async () => {
    core.rows = [row()];

    await mount();

    expect(screen.getByText(/^Synced /)).toBeTruthy();
  });

  it("says it never synced when a place is chosen but nothing went yet", async () => {
    core.rows = [row()];
    core.sync = syncing({ last: undefined });

    await mount();

    expect(screen.getByText("Not synced yet")).toBeTruthy();
  });

  it("counts a cloud as a place to sync with", async () => {
    core.rows = [row()];
    core.sync = syncing({
      chosen: undefined,
      mode: "cloud",
      cloud: "drive",
      last: "2026-06-10T08:30:00Z",
    });

    await mount();

    expect(screen.getByText(/^Synced /)).toBeTruthy();
  });

  it("warns that this computer does not sync and leads to the setup", async () => {
    core.rows = [row()];
    core.sync = syncing({ chosen: undefined, mode: "folder" });

    await mount();

    expect(
      screen.getByText("This computer does not sync, so another one won't see these tasks."),
    ).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Set up sync" }));
    expect(desk.setChosen.mock.calls[0][0]).toMatchObject({ named: "keeping", tab: "sync" });
  });

  it("says nothing at the foot while the state of the sync is unknown", async () => {
    core.rows = [row()];
    core.syncFails = true;

    await mount();

    expect(screen.queryByText(/^Synced /)).toBeNull();
    expect(screen.queryByRole("button", { name: "Set up sync" })).toBeNull();
  });
});

describe("in Spanish", () => {
  it("speaks the whole view", async () => {
    adopt("es");
    core.rows = [row({ stale: true })];

    await mount();

    expect(screen.getByRole("heading", { level: 1, name: "Retomar" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Dejar listo para otro equipo" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Ocultar" })).toBeNull();
    expect(screen.getByText("Su estado es anterior a sus pasos o notas.")).toBeTruthy();
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Copiar para otro agente" })).toBeTruthy(),
    );
  });
});

const gitRow = (more: Partial<NonNullable<RelayRow["git"]>> = {}): RelayRow["git"] => ({
  branch: "feat/x",
  uncommitted: 0,
  ahead: 0,
  upstream: "set",
  checked: "2026-06-10T08:00:00Z",
  cut: null,
  ...more,
});

describe("the git line of a row", () => {
  it("shows what the record says under the row", async () => {
    core.rows = [row({ git: gitRow({ uncommitted: 2, ahead: 1 }) })];

    await mount();

    expect(screen.getByText("feat/x · Not committed: 2 · Not pushed: 1")).toBeTruthy();
    expect(screen.queryByText(/The turn was cut at/)).toBeNull();
  });

  it("shows all pushed for a clean branch and nothing for a row with no record", async () => {
    core.rows = [row({ git: gitRow() }), row({ task: "02", title: "Other", git: null })];

    await mount();

    expect(screen.getAllByText("feat/x · All pushed")).toHaveLength(1);
    expect(
      screen.getAllByText(/ · /).filter((one) => one.className.includes("font-mono")),
    ).toHaveLength(1);
  });

  it("says when the turn was cut", async () => {
    core.rows = [row({ git: gitRow({ cut: "2026-06-10T08:05:00Z" }) })];

    await mount();

    expect(screen.getByText(/^The turn was cut at .+\.$/)).toBeTruthy();
  });
});

describe("the steps after handing over", () => {
  const handOver = async () => {
    core.rows = [row()];
    await mount();
    await userEvent.click(
      screen.getByRole("button", { name: "Get it ready for another computer" }),
    );
    await settle();
    await settle();
  };

  it("falls back to git status when the lines are unknown", async () => {
    core.hand = null;
    await handOver();

    expect(screen.getByText("git status")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Copy the commands" })).toBeNull();
  });

  it("falls back to git status when asking for the lines fails", async () => {
    core.handFails = true;
    await handOver();

    expect(screen.getByText("git status")).toBeTruthy();
  });

  it("says nothing was left when the lines are empty", async () => {
    core.hand = [];
    await handOver();

    expect(screen.getByText("Nothing was left in git.")).toBeTruthy();
    expect(screen.queryByText("git status")).toBeNull();
    expect(screen.queryByRole("button", { name: "Copy the commands" })).toBeNull();
  });

  it("lists each repo with its commands and marks the main branch", async () => {
    core.hand = [
      { folder: "/a", branch: "feat/x", main: false, commands: ["git -C '/a' push"] },
      { folder: "/b", branch: "main", main: true, commands: ["git -C '/b' status"] },
    ];
    await handOver();

    expect(screen.getByText("Before you leave, run this in a terminal:")).toBeTruthy();
    expect(screen.getByText("git -C '/a' push")).toBeTruthy();
    expect(screen.getByText("git -C '/b' status")).toBeTruthy();
    expect(screen.getAllByText(/^This is the main branch/)).toHaveLength(1);
    expect(screen.getByText("Tisty never runs them.")).toBeTruthy();
  });

  it("copies the exact commands joined by new lines and says Copied", async () => {
    core.hand = [
      {
        folder: "/a",
        branch: "feat/x",
        main: false,
        commands: ["git -C '/a' add -A", "git -C '/a' commit -m 'wip: relay'"],
      },
      { folder: "/b", branch: "feat/y", main: false, commands: ["git -C '/b' push"] },
    ];
    await handOver();

    await userEvent.click(screen.getByRole("button", { name: "Copy the commands" }));
    await settle();

    expect(core.copied).toHaveBeenCalledWith(
      ["git -C '/a' add -A", "git -C '/a' commit -m 'wip: relay'", "git -C '/b' push"].join("\n"),
    );
    expect(screen.getByRole("button", { name: "Copied" })).toBeTruthy();
  });

  it("shows no steps before handing over", async () => {
    core.hand = [];
    core.rows = [row()];
    await mount();

    expect(screen.queryByText("Nothing was left in git.")).toBeNull();
  });
});

describe("taking a task out of Pick up", () => {
  it("calls relay_pass with the task of its row and what it saw, and reads the card again", async () => {
    core.rows = [row(), row({ task: "02", title: "Other", at: "2026-06-10T09:00:00Z" })];
    await mount();
    const before = core.relayCard.mock.calls.length;

    const buttons = screen.getAllByRole("button", { name: t("relayPass") });
    expect(buttons.length).toBe(2);
    await userEvent.click(buttons[1]);
    await settle();

    expect(core.relayPass).toHaveBeenCalledTimes(1);
    expect(core.relayPass).toHaveBeenCalledWith("02", "2026-06-10T09:00:00Z");
    expect(core.relayCard.mock.calls.length).toBeGreaterThan(before);
  });

  it("says what went wrong and still reads the card again when the pass is refused", async () => {
    core.rows = [row()];
    core.passFails = true;
    await mount();
    const before = core.relayCard.mock.calls.length;

    await userEvent.click(screen.getByRole("button", { name: t("relayPass") }));
    await settle();

    expect(desk.setError).toHaveBeenCalled();
    expect(core.relayCard.mock.calls.length).toBeGreaterThan(before);
  });

  it("explains the button in the legend", async () => {
    core.rows = [];
    await mount();

    expect(screen.getByText(t("pickupPassDoes"))).toBeTruthy();
  });
});

describe("showing a removed task again", () => {
  const passed = (more: Partial<RelayRow> = {}) =>
    row({ task: "09", title: "Removed one", old: true, passed: true, ...more });

  it("heads the removed rows and offers Show again instead of Remove", async () => {
    core.rows = [row(), passed()];
    core.older = 1;
    await mount();
    await userEvent.click(screen.getByRole("button", { name: "Show 1 older" }));
    await settle();

    expect(screen.getAllByText(t("pickupPassedIs")).length).toBe(1);
    expect(screen.getAllByRole("button", { name: t("relayShow") }).length).toBe(1);
    expect(screen.getAllByRole("button", { name: t("relayPass") }).length).toBe(1);
  });

  it("calls relay_show with the task and reads the card again, never relay_pass", async () => {
    core.rows = [passed()];
    await mount();
    const before = core.relayCard.mock.calls.length;

    await userEvent.click(screen.getByRole("button", { name: t("relayShow") }));
    await settle();

    expect(core.relayShow).toHaveBeenCalledWith("09");
    expect(core.relayPass).not.toHaveBeenCalled();
    expect(core.relayCard.mock.calls.length).toBeGreaterThan(before);
  });

  it("heads the older rows and the removed ones apart", async () => {
    core.rows = [row(), row({ task: "05", title: "Quiet", old: true }), passed()];
    await mount();

    expect(screen.getAllByText(t("pickupOlderIs")).length).toBe(1);
    expect(screen.getAllByText(t("pickupPassedIs")).length).toBe(1);
  });
});

describe("the older rows of Pick up", () => {
  it("asks for the recent rows first and offers to show the older ones", async () => {
    core.rows = [row()];
    core.older = 3;
    await mount();

    expect(core.relayCard).toHaveBeenLastCalledWith(false);
    expect(screen.getByRole("button", { name: "Show 3 older" })).toBeTruthy();
  });

  it("offers the singular for one older row", async () => {
    core.rows = [row()];
    core.older = 1;
    await mount();

    expect(screen.getByRole("button", { name: "Show 1 older" })).toBeTruthy();
  });

  it("offers nothing when no older row waits", async () => {
    core.rows = [row()];
    await mount();

    expect(screen.queryByRole("button", { name: /older/ })).toBeNull();
  });

  it("reads the card again asking for the older ones, heads them and drops the button", async () => {
    core.rows = [row()];
    core.older = 1;
    await mount();
    core.rows = [row(), row({ task: "02", title: "Weeks ago", old: true })];

    await userEvent.click(screen.getByRole("button", { name: "Show 1 older" }));
    await settle();
    await settle();

    expect(core.relayCard).toHaveBeenLastCalledWith(true);
    expect(screen.getByText("Weeks ago")).toBeTruthy();
    expect(screen.getAllByText(t("pickupOlderIs")).length).toBe(1);
    expect(screen.queryByRole("button", { name: /older/ })).toBeNull();
  });

  it("counts in the header only the rows shown, not the older ones waiting", async () => {
    core.rows = [row(), row({ task: "02", title: "Other" })];
    core.older = 5;
    await mount();

    expect(screen.getByText(/^2 tasks · /)).toBeTruthy();
    expect(screen.getAllByRole("button", { name: t("relayPass") }).length).toBe(2);
  });
});
