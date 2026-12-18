import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { type Awry, carrying } from "../carrying";
import { t } from "../locales";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return ipc.answer(cmd, args ?? {});
  },
}));

const bus = vi.hoisted(() => ({ heard: new Map<string, () => void>() }));

vi.mock("@tauri-apps/api/event", () => ({
  listen: (named: string, fn: () => void) => {
    bus.heard.set(named, fn);
    return Promise.resolve(() => bus.heard.delete(named));
  },
}));

const state = {
  chosen: undefined as string | undefined,
  asked: true,
  mode: "folder",
  cloud: null as string | null,
};
let carried: ReturnType<typeof carrying> | undefined;

beforeEach(() => {
  vi.useFakeTimers();
  vi.spyOn(document, "hasFocus").mockReturnValue(false);
  ipc.calls = [];
  state.chosen = "G:/My Drive/tisty";
  state.mode = "folder";
  state.cloud = null;
  ipc.answer = (cmd) =>
    cmd === "sync_state"
      ? Promise.resolve({ ...state })
      : Promise.resolve({ carried: "came", undecided: [] });
});

afterEach(() => {
  vi.restoreAllMocks();
  carried?.stop();
  carried = undefined;
  vi.useRealTimers();
});

const settle = () => vi.advanceTimersByTimeAsync(0);
const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

describe("carrying on its own", () => {
  it("brings the other side home when its provider says it changed, and not for its own upload", async () => {
    let mark = "one";
    ipc.answer = (cmd) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (cmd === "folder_astir") return Promise.resolve(mark);
      return Promise.resolve({ carried: "came", undecided: [] });
    };
    carried = carrying(() => {});
    await settle();
    bus.heard.get("told")?.();
    await settle();
    const before = sent("sync_now").length;

    bus.heard.get("told")?.();
    await settle();
    expect(sent("sync_now")).toHaveLength(before);

    mark = "two";
    bus.heard.get("told")?.();
    await settle();

    const rounds = sent("sync_now");
    expect(rounds.length).toBe(before + 1);
    expect(rounds[rounds.length - 1].args.way).toBe("pull");
  });

  it("hears every stir while out of sight, not one of each two", async () => {
    const seen = vi.spyOn(document, "visibilityState", "get").mockReturnValue("hidden");
    let mark = "one";
    ipc.answer = (cmd) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (cmd === "folder_astir") return Promise.resolve(mark);
      return Promise.resolve({ carried: "came", undecided: [] });
    };
    carried = carrying(() => {});
    await settle();
    bus.heard.get("told")?.();
    await settle();
    const before = sent("sync_now").length;

    mark = "two";
    bus.heard.get("told")?.();
    await settle();
    mark = "three";
    bus.heard.get("told")?.();
    await settle();

    expect(sent("sync_now")).toHaveLength(before + 2);
    seen.mockRestore();
  });

  it("stops listening once it stops", async () => {
    carried = carrying(() => {});
    await settle();

    carried.stop();
    carried = undefined;
    await settle();

    expect(bus.heard.has("told")).toBe(false);
  });

  it("does not ask again and again while a round waits on the person's choice, and still retries what broke", async () => {
    for (const [code, again] of [
      ["otherStore", false],
      ["cloudNotNow", true],
    ] as const) {
      let mark = "one";
      ipc.calls = [];
      ipc.answer = (cmd) => {
        if (cmd === "sync_state") return Promise.resolve({ ...state });
        if (cmd === "folder_astir") return Promise.resolve(mark);
        return Promise.reject({ code });
      };
      carried = carrying(() => {});
      await settle();
      await vi.advanceTimersByTimeAsync(30_000);
      mark = "two";
      await vi.advanceTimersByTimeAsync(30_000);
      await settle();
      const asked = sent("sync_now").length;

      await vi.advanceTimersByTimeAsync(30_000);
      await vi.advanceTimersByTimeAsync(30_000);
      await settle();

      expect(sent("sync_now").length > asked, code).toBe(again);
      carried.stop();
    }
  });

  it("glances at the folder and brings it home only when something stirred", async () => {
    let mark = "one";
    ipc.answer = (cmd) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (cmd === "folder_astir") return Promise.resolve(mark);
      return Promise.resolve({ carried: "came", undecided: [] });
    };
    carried = carrying(() => {});
    await settle();
    const before = sent("sync_now").length;

    await vi.advanceTimersByTimeAsync(30_000);
    await vi.advanceTimersByTimeAsync(30_000);

    expect(sent("folder_astir").length).toBeGreaterThan(1);
    expect(sent("sync_now")).toHaveLength(before);

    mark = "two";
    await vi.advanceTimersByTimeAsync(30_000);
    await settle();

    const rounds = sent("sync_now");
    expect(rounds.length).toBe(before + 1);
    expect(rounds[rounds.length - 1].args.way).toBe("pull");
  });

  it("does not swallow a push when the round it met was busy", async () => {
    let hung = true;
    ipc.answer = (cmd) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (hung) return new Promise(() => {});
      return Promise.resolve({ carried: "busy", undecided: [] });
    };
    carried = carrying(() => {});
    await settle();

    hung = false;
    carried.changed();
    await vi.advanceTimersByTimeAsync(5_000);
    await vi.advanceTimersByTimeAsync(60_000);
    ipc.calls = [];

    window.dispatchEvent(new Event("focus"));
    await settle();
    await vi.advanceTimersByTimeAsync(5_000);

    const ways = sent("sync_now").map((one) => one.args.way);
    expect(ways.some((one) => one === "push" || one === undefined)).toBe(true);
  });

  it("tries again soon when the cloud was held by another round of this computer's", async () => {
    let first = true;
    ipc.answer = (cmd) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (!first || cmd !== "sync_now") return Promise.resolve({ carried: "none", undecided: [] });
      first = false;
      return Promise.resolve({
        carried: "none",
        undecided: [],
        deferred: { reason: "busy", left: 0 },
      });
    };
    carried = carrying(() => {});
    await settle();
    expect(sent("sync_now").length).toBe(1);

    await vi.advanceTimersByTimeAsync(5_000);

    expect(sent("sync_now").length).toBe(2);
  });

  it("brings it home the moment the window is seen again, focus or no focus", async () => {
    let shown = "hidden";
    const seen = vi
      .spyOn(document, "visibilityState", "get")
      .mockImplementation(() => shown as DocumentVisibilityState);
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ ...state })
        : Promise.resolve({ carried: "came", undecided: [] });
    carried = carrying(() => {});
    await settle();
    const before = sent("sync_now").length;

    shown = "visible";
    document.dispatchEvent(new Event("visibilitychange"));
    await settle();

    expect(sent("sync_now").length).toBe(before + 1);
    seen.mockRestore();
  });

  it("answers a window that comes back with one round, though it is seen again and then focused", async () => {
    let shown = "hidden";
    const seen = vi
      .spyOn(document, "visibilityState", "get")
      .mockImplementation(() => shown as DocumentVisibilityState);
    carried = carrying(() => {});
    await settle();
    const before = sent("sync_now").length;
    let release: (answer: string) => void = () => {};
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ ...state })
        : new Promise((resolve) => {
            release = resolve;
          });

    shown = "visible";
    document.dispatchEvent(new Event("visibilitychange"));
    window.dispatchEvent(new Event("focus"));
    await settle();
    release("same");
    await settle();

    expect(sent("sync_now").length).toBe(before + 1);
    seen.mockRestore();
  });

  it("answers it with one round too when the focus comes before it is seen", async () => {
    let shown = "hidden";
    const seen = vi
      .spyOn(document, "visibilityState", "get")
      .mockImplementation(() => shown as DocumentVisibilityState);
    carried = carrying(() => {});
    await settle();
    const before = sent("sync_now").length;
    let release: (answer: string) => void = () => {};
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ ...state })
        : new Promise((resolve) => {
            release = resolve;
          });

    shown = "visible";
    window.dispatchEvent(new Event("focus"));
    document.dispatchEvent(new Event("visibilitychange"));
    await settle();
    release("same");
    await settle();

    expect(sent("sync_now").length).toBe(before + 1);
    seen.mockRestore();
  });

  it("takes the first word from its provider after starting out of sight, when no glance set the mark", async () => {
    const seen = vi.spyOn(document, "visibilityState", "get").mockReturnValue("hidden");
    let mark = "one";
    ipc.answer = (cmd) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (cmd === "folder_astir") return Promise.resolve(mark);
      return Promise.resolve({ carried: "came", undecided: [] });
    };
    carried = carrying(() => {});
    await settle();
    const before = sent("sync_now").length;

    mark = "two";
    bus.heard.get("told")?.();
    await settle();

    expect(sent("sync_now")).toHaveLength(before + 1);
    seen.mockRestore();
  });

  it("answers it with one round though the first is already over when the focus comes", async () => {
    let shown = "hidden";
    const seen = vi
      .spyOn(document, "visibilityState", "get")
      .mockImplementation(() => shown as DocumentVisibilityState);
    carried = carrying(() => {});
    await settle();
    const before = sent("sync_now").length;

    shown = "visible";
    document.dispatchEvent(new Event("visibilitychange"));
    await vi.advanceTimersByTimeAsync(200);
    window.dispatchEvent(new Event("focus"));
    await settle();

    expect(sent("sync_now").length).toBe(before + 1);
    seen.mockRestore();
  });

  it("pulls again for a focus that comes a while after the window came back", async () => {
    let shown = "hidden";
    const seen = vi
      .spyOn(document, "visibilityState", "get")
      .mockImplementation(() => shown as DocumentVisibilityState);
    carried = carrying(() => {});
    await settle();
    const before = sent("sync_now").length;

    shown = "visible";
    document.dispatchEvent(new Event("visibilitychange"));
    await vi.advanceTimersByTimeAsync(1_000);
    window.dispatchEvent(new Event("focus"));
    await settle();

    expect(sent("sync_now").length).toBe(before + 2);
    seen.mockRestore();
  });

  it("goes on glancing while the window is out of sight, and brings home what stirred", async () => {
    const seen = vi.spyOn(document, "visibilityState", "get").mockReturnValue("hidden");
    let mark = "one";
    ipc.answer = (cmd) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (cmd === "folder_astir") return Promise.resolve(mark);
      return Promise.resolve({ carried: "came", undecided: [] });
    };
    carried = carrying(() => {});
    await settle();
    await vi.advanceTimersByTimeAsync(30_000);
    const before = sent("sync_now").length;

    mark = "two";
    await vi.advanceTimersByTimeAsync(30_000);
    await settle();

    expect(sent("folder_astir").length).toBeGreaterThan(1);
    expect(sent("sync_now")).toHaveLength(before + 1);
    seen.mockRestore();
  });

  it("says nothing is wrong when the round met this computer's own encrypting", async () => {
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ ...state })
        : Promise.reject({ code: "cloudSealingHere" });
    const awry: unknown[] = [];

    carried = carrying(
      () => {},
      () => {},
      (why) => awry.push(why),
    );
    await settle();

    expect(awry).toEqual([null]);
  });

  it("says out loud that a round broke instead of swallowing it", async () => {
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ ...state })
        : Promise.reject(new Error("noMeetingPlace"));
    const awry: unknown[] = [];

    carried = carrying(
      () => {},
      () => {},
      (why) => awry.push(why),
    );
    await settle();

    expect(awry).toEqual([{ why: "broke", said: expect.any(String) }]);
  });

  it("calls a round that is taking too long slow, never nothing new", async () => {
    ipc.answer = (cmd) =>
      cmd === "sync_state" ? Promise.resolve({ ...state }) : new Promise(() => {});
    const awry: unknown[] = [];
    const came: string[] = [];

    carried = carrying(
      () => came.push("brought"),
      () => {},
      (why) => awry.push(why),
    );
    await settle();
    await vi.advanceTimersByTimeAsync(60_000);

    expect(awry).toEqual([{ why: "slow" }]);
    expect(came).toEqual([]);
  });

  it("clears the alarm when the next round comes back fine", async () => {
    const awry: unknown[] = [];

    carried = carrying(
      () => {},
      () => {},
      (why) => awry.push(why),
    );
    await settle();

    expect(awry).toEqual([null]);
  });

  it("says a log of its own it cannot read instead of blaming the documents", async () => {
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ ...state })
        : Promise.resolve({
            carried: "same",
            undecided: [],
            astray: ["dev_a-0001"],
            unprojected: true,
          });
    const awry: Awry[] = [];

    carried = carrying(
      () => {},
      () => {},
      (why) => why && awry.push(why),
    );
    await settle();

    expect(awry).toEqual([{ why: "amiss", said: t("ownLogUnreadable") }]);
  });

  it("hands over the documents at odds instead of dropping them", async () => {
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ ...state })
        : Promise.resolve({ carried: "came", undecided: ["dev_a-0001", "dev_b-0002"] });
    const said: string[][] = [];

    carried = carrying(
      () => {},
      (ids) => said.push(ids),
    );
    await settle();

    expect(said).toEqual([["dev_a-0001", "dev_b-0002"]]);
  });

  it("says nothing about documents when none of them are at odds", async () => {
    const said: string[][] = [];

    carried = carrying(
      () => {},
      (ids) => said.push(ids),
    );
    await settle();

    expect(said).toEqual([]);
  });

  it("brings the others home as soon as the window opens", async () => {
    carried = carrying(() => {});
    await settle();

    expect(sent("sync_now").length).toBe(1);
    expect(sent("sync_now")[0].args.way).toBe("pull");
  });

  it("carries a cloud reached through its API on its own, though it names no folder", async () => {
    state.chosen = undefined;
    state.mode = "cloud";
    state.cloud = "ana@example.com";
    carried = carrying(() => {});
    await settle();

    expect(sent("sync_now").length).toBe(1);
    expect(sent("sync_now")[0].args.way).toBe("pull");

    ipc.calls = [];
    carried.changed();
    await vi.advanceTimersByTimeAsync(5_000);
    expect(sent("sync_now").map((one) => one.args.way)).toEqual(["push"]);
  });

  it("stays put when no folder was ever chosen", async () => {
    state.chosen = undefined;
    carried = carrying(() => {});
    await settle();
    window.dispatchEvent(new Event("focus"));
    await settle();

    expect(sent("sync_now").length).toBe(0);
  });

  it("waits for the typing to stop before pushing", async () => {
    carried = carrying(() => {});
    await settle();
    ipc.calls = [];

    carried.changed();
    carried.changed();
    carried.changed();
    await vi.advanceTimersByTimeAsync(1_000);
    expect(sent("sync_now").length).toBe(0);

    await vi.advanceTimersByTimeAsync(5_000);
    expect(sent("sync_now").length).toBe(1);
    expect(sent("sync_now")[0].args.way).toBe("push");
  });

  it("does not pile one run on top of another", async () => {
    let release: (came: boolean) => void = () => {};
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ ...state })
        : new Promise((resolve) => {
            release = resolve;
          });

    carried = carrying(() => {});
    await settle();
    window.dispatchEvent(new Event("focus"));
    window.dispatchEvent(new Event("focus"));
    await settle();

    expect(sent("sync_now").length).toBe(1);
    release(false);
  });

  it("reloads only when something came back", async () => {
    const brought = vi.fn();
    ipc.answer = (cmd) =>
      cmd === "sync_state" ? Promise.resolve({ ...state }) : Promise.resolve("same");

    carried = carrying(brought);
    await settle();

    expect(sent("sync_now").length).toBe(1);
    expect(brought).not.toHaveBeenCalled();
  });

  it("swallows a folder that is not there", async () => {
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ ...state })
        : Promise.reject(new Error("noMeetingPlace"));

    carried = carrying(() => {});
    await settle();
    window.dispatchEvent(new Event("focus"));
    await settle();

    expect(sent("sync_now").length).toBe(2);
  });

  it("stops carrying once the folder is turned off", async () => {
    carried = carrying(() => {});
    await settle();
    state.chosen = undefined;
    carried.recheck();
    await settle();
    ipc.calls = [];

    window.dispatchEvent(new Event("focus"));
    await settle();

    expect(sent("sync_now").length).toBe(0);
  });

  it("remembers which direction it owed, not just that it owed one", async () => {
    let release: (answer: string) => void = () => {};
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ ...state })
        : new Promise((resolve) => {
            release = resolve;
          });

    carried = carrying(() => {});
    await settle();
    expect(sent("sync_now").length).toBe(1);

    window.dispatchEvent(new Event("focus"));
    await settle();
    release("same");
    await settle();

    expect(sent("sync_now").length).toBe(2);
    expect(sent("sync_now")[1].args.way).toBe("pull");
  });

  it("pushes once, at once, what this computer wrote after its round had carried", async () => {
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ ...state })
        : Promise.resolve({ carried: "same", undecided: [], owed: true });

    carried = carrying(() => {});
    await settle();
    await vi.advanceTimersByTimeAsync(10_000);

    expect(sent("sync_now").map((one) => one.args.way)).toEqual(["pull", "push"]);
  });

  it("does not chase its own writes into a place it could not reach", async () => {
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ ...state })
        : Promise.resolve({
            carried: "same",
            undecided: [],
            owed: true,
            deferred: { reason: "offline", left: 0, names: [] },
          });

    carried = carrying(() => {});
    await settle();

    expect(sent("sync_now")).toHaveLength(1);
  });

  it("brings the folder in the moment it is switched for another", async () => {
    carried = carrying(() => {});
    await settle();
    ipc.calls = [];

    state.chosen = "D:/another/folder";
    carried.recheck();
    await settle();

    expect(sent("sync_now").length).toBe(1);
  });

  it("leaves no timer behind when it is stopped mid-carry", async () => {
    ipc.answer = (cmd) =>
      cmd === "sync_state" ? Promise.resolve({ ...state }) : new Promise(() => {});

    carried = carrying(() => {});
    await settle();
    carried.stop();
    carried = undefined;

    expect(vi.getTimerCount()).toBe(0);
  });

  it("does not treat a busy backend as a finished sync", async () => {
    const brought = vi.fn();
    ipc.answer = (cmd) =>
      cmd === "sync_state" ? Promise.resolve({ ...state }) : Promise.resolve("busy");

    carried = carrying(brought);
    await settle();

    expect(brought).not.toHaveBeenCalled();
  });
});

describe("a machine waiting to be confirmed", () => {
  const mac = {
    id: "dev_mac",
    called: "pino 17",
    name: "MacBook",
    when: 0,
    mine: false,
    signs: "ab",
    confirmed: null,
    confirmedWhen: 0,
    turnedAway: "unconfirmed",
  };

  afterEach(async () => (await import("../knocking")).settled());

  it("stays on the card through a round that only sent, and other troubles are still said", async () => {
    const { knocking } = await import("../knocking");
    const said: (Awry | null)[] = [];
    ipc.answer = (cmd, args) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (cmd === "waiting_machines") return Promise.resolve([mac]);
      if (cmd === "sync_now" && args.way === "push")
        return Promise.resolve({ carried: "sent", undecided: [], unconfirmed: [] });
      return Promise.resolve({
        carried: "came",
        undecided: [],
        unconfirmed: ["dev_mac"],
        unreadable: ["dev_other"],
      });
    };
    carried = carrying(
      () => {},
      () => {},
      (why) => said.push(why),
    );
    await settle();
    await settle();
    expect(knocking().waiting.map((one) => one.id)).toEqual(["dev_mac"]);
    expect(said[said.length - 1]).toEqual({ why: "amiss", said: t("someoneUnreadable") });

    carried.changed();
    await vi.advanceTimersByTimeAsync(5_000);

    expect(sent("sync_now").some((one) => one.args.way === "push")).toBe(true);
    expect(knocking().waiting.map((one) => one.id)).toEqual(["dev_mac"]);
  });

  it("goes away once a round that read the folder finds nobody waiting", async () => {
    const { knock, knocking } = await import("../knocking");
    ipc.answer = (cmd) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (cmd === "waiting_machines") return Promise.resolve([mac]);
      return Promise.resolve({ carried: "same", undecided: [], unconfirmed: [] });
    };
    await knock();
    expect(knocking().waiting).toHaveLength(1);

    carried = carrying(() => {});
    await settle();
    await settle();

    expect(knocking().waiting).toHaveLength(0);
  });
});

describe("the mark the glance weighs", () => {
  const carriedAnswer = { carried: "same", undecided: [] };

  const folderAt = (
    marks: { now: string },
    round: (nth: number, way: unknown) => Promise<unknown> = () => Promise.resolve(carriedAnswer),
  ) => {
    let rounds = 0;
    ipc.answer = (cmd, args) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (cmd === "folder_astir") return Promise.resolve(marks.now);
      if (cmd === "sync_now") return round(++rounds, args.way);
      return Promise.resolve(carriedAnswer);
    };
  };

  it("pulls at the first glance what landed after the startup pull", async () => {
    const marks = { now: "m1" };
    folderAt(marks);
    carried = carrying(() => {});
    await settle();
    const before = sent("sync_now").length;

    marks.now = "m2";
    await vi.advanceTimersByTimeAsync(30_000);
    await settle();

    const rounds = sent("sync_now");
    expect(rounds).toHaveLength(before + 1);
    expect(rounds[rounds.length - 1].args.way).toBe("pull");
  });

  it("sends no round while the mark stays as the last round found it", async () => {
    const marks = { now: "m1" };
    folderAt(marks);
    carried = carrying(() => {});
    await settle();
    const before = sent("sync_now").length;

    await vi.advanceTimersByTimeAsync(30_000);
    await vi.advanceTimersByTimeAsync(30_000);
    await settle();

    expect(sent("folder_astir").length).toBeGreaterThan(1);
    expect(sent("sync_now")).toHaveLength(before);
  });

  it("does not move the mark on a round that met a busy cloud, so the glance still pulls", async () => {
    const marks = { now: "m1" };
    const busy = { carried: "none", undecided: [], deferred: { reason: "busy", left: 0 } };
    folderAt(marks, (nth) =>
      nth === 1
        ? Promise.resolve(carriedAnswer)
        : nth === 2
          ? Promise.resolve(busy)
          : new Promise(() => {}),
    );
    carried = carrying(() => {});
    await settle();

    marks.now = "m2";
    window.dispatchEvent(new Event("focus"));
    await settle();
    // The retry after the busy round hangs until it is called slow at 64 s, so only a glance after that can pull.
    await vi.advanceTimersByTimeAsync(80_000);
    const before = sent("sync_now").length;

    await vi.advanceTimersByTimeAsync(30_000);
    await settle();

    const rounds = sent("sync_now");
    expect(rounds).toHaveLength(before + 1);
    expect(rounds[rounds.length - 1].args.way).toBe("pull");
  });

  it("does not read the mark for a push, which leaves the glance to find what stirred", async () => {
    const marks = { now: "m1" };
    folderAt(marks);
    carried = carrying(() => {});
    await settle();
    ipc.calls = [];

    marks.now = "m2";
    carried.changed();
    await vi.advanceTimersByTimeAsync(5_000);

    expect(sent("sync_now").map((one) => one.args.way)).toEqual(["push"]);
    expect(sent("folder_astir")).toHaveLength(0);

    await vi.advanceTimersByTimeAsync(30_000);
    await settle();

    expect(sent("sync_now").map((one) => one.args.way)).toEqual(["push", "pull"]);
  });
});

describe("the pace of the glance", () => {
  const front = (on: boolean) => vi.spyOn(document, "hasFocus").mockReturnValue(on);
  const astir = () => sent("folder_astir").length;

  const folderAt = (marks: { now: string }) => {
    ipc.answer = (cmd) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (cmd === "folder_astir") return Promise.resolve(marks.now);
      return Promise.resolve({ carried: "same", undecided: [] });
    };
  };

  const pulls = () => sent("sync_now").filter((one) => one.args.way === "pull").length;

  it("pulls within five seconds what moved while the window is in front", async () => {
    front(true);
    const marks = { now: "one" };
    folderAt(marks);
    carried = carrying(() => {});
    await settle();
    await vi.advanceTimersByTimeAsync(5_100);
    ipc.calls = [];

    marks.now = "two";
    await vi.advanceTimersByTimeAsync(5_100);

    expect(pulls()).toBe(1);
  });

  it("waits the thirty seconds for what moved while the window is behind", async () => {
    front(false);
    const marks = { now: "one" };
    folderAt(marks);
    carried = carrying(() => {});
    await settle();
    await vi.advanceTimersByTimeAsync(30_100);
    ipc.calls = [];

    marks.now = "two";
    await vi.advanceTimersByTimeAsync(28_000);
    expect(pulls()).toBe(0);

    await vi.advanceTimersByTimeAsync(2_500);
    expect(pulls()).toBe(1);
  });

  it("glances about twelve times a minute and pulls nothing while the mark stands still in front", async () => {
    front(true);
    folderAt({ now: "one" });
    carried = carrying(() => {});
    await settle();
    await vi.advanceTimersByTimeAsync(5_100);
    ipc.calls = [];

    await vi.advanceTimersByTimeAsync(60_000);

    expect(astir()).toBeGreaterThanOrEqual(11);
    expect(astir()).toBeLessThanOrEqual(12);
    expect(sent("sync_now")).toHaveLength(0);
  });

  it("shortens the wait at once when the window comes to the front, and goes back to thirty seconds when it leaves", async () => {
    front(false);
    folderAt({ now: "one" });
    carried = carrying(() => {});
    await settle();
    await vi.advanceTimersByTimeAsync(10_000);
    ipc.calls = [];

    front(true);
    window.dispatchEvent(new Event("focus"));
    await vi.advanceTimersByTimeAsync(5_100);
    expect(astir()).toBeGreaterThanOrEqual(1);

    front(false);
    window.dispatchEvent(new Event("blur"));
    await settle();
    ipc.calls = [];
    await vi.advanceTimersByTimeAsync(28_000);
    expect(astir()).toBe(0);

    await vi.advanceTimersByTimeAsync(2_500);
    expect(astir()).toBe(1);
  });

  it("does not glance again while a glance waits for its answer, until it is given up at sixty seconds", async () => {
    front(true);
    let asked = 0;
    ipc.answer = (cmd) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (cmd === "folder_astir")
        return ++asked === 1 ? Promise.resolve("one") : new Promise(() => {});
      return Promise.resolve({ carried: "same", undecided: [] });
    };
    carried = carrying(() => {});
    await settle();
    await vi.advanceTimersByTimeAsync(5_100);
    const first = astir();
    expect(first).toBe(2);

    await vi.advanceTimersByTimeAsync(55_000);
    expect(astir()).toBe(first);

    await vi.advanceTimersByTimeAsync(15_000);
    expect(astir()).toBe(first + 1);
  });

  it("does not glance while a round is running", async () => {
    front(true);
    ipc.answer = (cmd) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (cmd === "folder_astir") return Promise.resolve("one");
      return new Promise(() => {});
    };
    carried = carrying(() => {});
    await settle();
    const during = astir();

    await vi.advanceTimersByTimeAsync(55_000);

    expect(sent("sync_now").length).toBeGreaterThanOrEqual(1);
    expect(astir()).toBe(during);
  });

  it("sends no glance once it was stopped", async () => {
    front(true);
    folderAt({ now: "one" });
    carried = carrying(() => {});
    await settle();
    await vi.advanceTimersByTimeAsync(5_100);

    carried.stop();
    carried = undefined;
    ipc.calls = [];
    await vi.advanceTimersByTimeAsync(60_000);

    expect(astir()).toBe(0);
  });
});

describe("who asks for a round", () => {
  const askedBy = () => sent("sync_now").map((one) => one.args.by);

  it("sends the startup pull, the timer and a change as Tisty's own", async () => {
    carried = carrying(() => {});
    await settle();
    expect(askedBy()).toEqual(["tisty"]);

    await vi.advanceTimersByTimeAsync(15 * 60_000);
    carried.changed();
    await vi.advanceTimersByTimeAsync(5_000);

    expect(askedBy().length).toBeGreaterThan(1);
    expect(new Set(askedBy())).toEqual(new Set(["tisty"]));
  });

  it("sends a round the glance sets out as Tisty's own", async () => {
    let mark = "one";
    ipc.answer = (cmd) => {
      if (cmd === "sync_state") return Promise.resolve({ ...state });
      if (cmd === "folder_astir") return Promise.resolve(mark);
      return Promise.resolve({ carried: "came", undecided: [] });
    };
    carried = carrying(() => {});
    await settle();
    await vi.advanceTimersByTimeAsync(30_000);
    ipc.calls = [];
    mark = "two";
    await vi.advanceTimersByTimeAsync(30_000);
    await settle();

    expect(sent("sync_now").map((one) => one.args.way)).toEqual(["pull"]);
    expect(askedBy()).toEqual(["tisty"]);
  });

  it("sends the round an agent's ring asks for as Tisty's own", async () => {
    carried = carrying(() => {});
    await settle();
    ipc.calls = [];

    carried.rung();
    await vi.advanceTimersByTimeAsync(20_000);

    expect(sent("sync_now").map((one) => one.args.way)).toEqual(["push"]);
    expect(askedBy()).toEqual(["tisty"]);
  });

  it("sends the foot's Sync button as the person's", async () => {
    carried = carrying(() => {});
    await settle();
    ipc.calls = [];

    await carried.now();

    expect(sent("sync_now")).toHaveLength(1);
    expect(sent("sync_now")[0].args.by).toBe("person");
  });

  it("sends the round the person's ask left owed as theirs, and the next one as Tisty's", async () => {
    let release: (answer: unknown) => void = () => {};
    let held = true;
    ipc.answer = (cmd) =>
      cmd === "sync_state"
        ? Promise.resolve({ ...state })
        : held
          ? new Promise((resolve) => {
              release = resolve;
            })
          : Promise.resolve({ carried: "same", undecided: [] });
    carried = carrying(() => {});
    await settle();
    ipc.calls = [];

    const pressed = carried.now();
    await settle();
    expect(await pressed).toBe("busy");
    held = false;
    release({ carried: "same", undecided: [] });
    await settle();
    await vi.advanceTimersByTimeAsync(5_000);

    expect(askedBy()).toEqual(["person"]);

    carried.changed();
    await vi.advanceTimersByTimeAsync(5_000);

    expect(askedBy()).toEqual(["person", "tisty"]);
  });
});
