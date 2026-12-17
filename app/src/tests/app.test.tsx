import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import type { Snapshot, Task } from "../core";
import { every, unlisted } from "../examples";
import { filledTo, focusTo, focusWay } from "../focusing";
import { adopt, t } from "../locales";

Object.defineProperty(window, "innerWidth", { configurable: true, value: 1440 });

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

const bus = vi.hoisted(() => ({
  heard: new Map<string, ((said: { payload: unknown }) => void)[]>(),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: (named: string, fn: (said: { payload: unknown }) => void) => {
    bus.heard.set(named, [...(bus.heard.get(named) ?? []), fn]);
    return Promise.resolve(() => {});
  },
  emit: () => Promise.resolve(),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: () => Promise.resolve(null),
  save: () => Promise.resolve(null),
  ask: () => Promise.resolve(true),
}));

vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({
    onDragDropEvent: () => Promise.resolve(() => {}),
  }),
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize: () => Promise.resolve(),
    toggleMaximize: () => Promise.resolve(),
    close: () => Promise.resolve(),
  }),
}));

const report: Task = {
  id: "01A",
  title: "write the report",
  status: "open",
  priority: "unset",
  order: "a0",
  steps: [{ id: "01S", text: "collect the figures", done: false, order: "a0" }],
  log: [],
  volume: { steps: 1, steps_done: 0 },
};

const bank: Task = {
  id: "01B",
  title: "call the bank",
  status: "open",
  priority: "unset",
  order: "a1",
  steps: [],
  log: [],
  volume: {},
};

const filed: Task = {
  id: "01C",
  title: "filed last month",
  status: "done",
  priority: "unset",
  order: "a2",
  completed_at: "2026-07-04 10:00:00",
  volume: {},
};

let tasks: Task[];
let counts: Record<string, number>;

const shot = (view: { archive?: boolean } | undefined): Snapshot => ({
  tasks: tasks.filter((one) => (view?.archive ? one.status !== "open" : one.status === "open")),
  total: tasks.filter((one) => (view?.archive ? one.status !== "open" : one.status === "open"))
    .length,
  soonest: {},
  ahead: [],
  routines: [],
  lists: [],
  tags: [],
  counts,
  locale: "en",
  agents: {},
});

beforeEach(() => {
  localStorage.clear();
  ipc.calls = [];
  tasks = structuredClone([report, bank, filed]);
  counts = {};
  ipc.answer = (cmd, args) => {
    const held = tasks.find((one) => one.id === args.id);
    switch (cmd) {
      case "settle_in":
        return Promise.resolve({ ran: false, brought: false, agrees: true });
      case "docs":
        return Promise.resolve({ folders: [], docs: [] });
      case "sync_state":
        return Promise.resolve({ asked: true });
      case "snapshot":
        return Promise.resolve(shot(args.view as { archive?: boolean } | undefined));
      case "docs_with_task":
        return Promise.resolve([]);
      case "task_story":
        return Promise.resolve({ id: String(args.id ?? ""), pages: [] });
      case "read":
        return Promise.resolve({ title: String(args.text ?? ""), tags: [], spans: [], offers: [] });
      case "complete":
        if (held) held.status = "done";
        return Promise.resolve(held);
      case "discard":
        if (held) {
          held.status = "dropped";
          held.hidden = true;
        }
        return Promise.resolve(held);
      default:
        return Promise.resolve(held);
    }
  };
});

const started = async () => {
  render(<App />);
  await screen.findByText("write the report");
};

describe("a round landing while the window is open", () => {
  const untitled = [
    {
      id: "01D",
      file: "a3f1-0001",
      title: "",
      told: false,
      folder: null,
      archived: false,
      away: false,
    },
  ];

  beforeEach(() => {
    bus.heard.clear();
    ipc.calls = [];
    const answered = ipc.answer;
    ipc.answer = (cmd, args) => {
      if (cmd === "docs") return Promise.resolve({ folders: [], docs: untitled });
      if (cmd === "docs_catch_up") return Promise.resolve(untitled);
      return answered(cmd, args);
    };
  });

  const landed = (what: string) => {
    for (const fn of bus.heard.get("carried") ?? []) fn({ payload: what });
  };

  it("stops asking about a document whose body is not here at all", async () => {
    const astray = [
      {
        id: "01E",
        file: "a3f1-0009",
        title: "",
        told: false,
        gone: true,
        folder: null,
        archived: false,
        away: false,
      },
    ];
    const answered = ipc.answer;
    ipc.answer = (cmd, args) => {
      if (cmd === "docs") return Promise.resolve({ folders: [], docs: astray });
      if (cmd === "docs_catch_up") return Promise.resolve(astray);
      return answered(cmd, args);
    };
    render(<App />);
    await waitFor(() => expect(bus.heard.get("carried")?.length).toBeGreaterThan(0));
    await waitFor(() => expect(ipc.calls.some((one) => one.cmd === "docs_catch_up")).toBe(true));
    const first = ipc.calls.filter((one) => one.cmd === "docs_catch_up").length;

    landed("log");
    landed("papers");

    await waitFor(() => expect(ipc.calls.some((one) => one.cmd === "docs")).toBe(true));
    expect(ipc.calls.filter((one) => one.cmd === "docs_catch_up").length).toBe(first);
  });

  it("reads the titles once the bodies are here, not when the log lands", async () => {
    render(<App />);
    await waitFor(() => expect(bus.heard.get("carried")?.length).toBeGreaterThan(0));
    await waitFor(() => expect(ipc.calls.some((one) => one.cmd === "docs_catch_up")).toBe(true));
    const first = ipc.calls.filter((one) => one.cmd === "docs_catch_up").length;

    landed("log");
    await waitFor(() => expect(ipc.calls.some((one) => one.cmd === "snapshot")).toBe(true));
    expect(ipc.calls.filter((one) => one.cmd === "docs_catch_up").length).toBe(first);

    landed("papers");

    await waitFor(() =>
      expect(ipc.calls.filter((one) => one.cmd === "docs_catch_up").length).toBeGreaterThan(first),
    );
  });
});

describe("an open task", () => {
  it("lets go of the task once it is completed from its page", async () => {
    const user = userEvent.setup();
    await started();

    await user.click(screen.getByText("write the report"));
    await screen.findByRole("textbox", { name: "Title" });

    await user.click(await screen.findByRole("button", { name: /^Complete$/ }));

    await waitFor(() => expect(screen.queryByRole("textbox", { name: "Title" })).toBeNull());
  });

  it("does not leave the panel showing a task settled after it was reopened", async () => {
    const user = userEvent.setup();
    const quick = ipc.answer;
    ipc.answer = (cmd, args) => {
      if (cmd === "snapshot") {
        return new Promise((go) =>
          setTimeout(() => go(shot(args.view as { archive?: boolean })), 30),
        );
      }
      if (cmd === "reopen") {
        const at = tasks.findIndex((one) => one.id === args.id);
        if (at < 0) return Promise.resolve(null);
        const back: Task = { ...tasks[at], status: "open" };
        tasks[at] = back;
        return Promise.resolve(back);
      }
      return quick(cmd, args);
    };
    await started();

    await user.click(screen.getByRole("button", { name: /Archive/ }));
    await user.click(await screen.findByText("filed last month"));

    await user.click(await screen.findByRole("button", { name: /Reopen/ }));

    expect(await screen.findByRole("button", { name: /^Complete$/ })).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Reopen/ })).toBeNull();
  });
});

describe("saying a task will not be done", () => {
  it("lets go of a task once you say you will not do it", async () => {
    const user = userEvent.setup();
    await started();

    await user.click(screen.getByText("write the report"));
    await user.click(await screen.findByRole("button", { name: "More" }));
    await user.click(await screen.findByRole("menuitem", { name: /Not doing it/ }));

    await waitFor(() => expect(screen.queryByRole("textbox", { name: "Title" })).toBeNull());
    expect(await screen.findByText("call the bank")).toBeTruthy();
  });
});

describe("the archive", () => {
  it("draws no completing circle, where a click would rewrite history", async () => {
    const user = userEvent.setup();
    await started();

    await user.click(screen.getByRole("button", { name: /Archive/ }));
    await screen.findByText("filed last month");

    expect(screen.queryByRole("button", { name: "filed last month" })).toBeNull();
    expect(screen.queryByText("write the report")).toBeNull();
  });
});

describe("a refusal", () => {
  it("reaches the window instead of failing silently", async () => {
    const user = userEvent.setup();
    await started();

    ipc.answer = (cmd, args) =>
      cmd === "snapshot"
        ? Promise.resolve(shot(args.view as { archive?: boolean } | undefined))
        : Promise.reject({ code: "notATaskId" });

    await user.click(screen.getByRole("button", { name: "Complete write the report" }));

    expect(await screen.findByText("That is not a task")).toBeTruthy();
  });
});

describe("what the numbers on screen refer to", () => {
  it("puts each count on its own chip, and none beside the title", async () => {
    counts = { tasks: 2, upcoming: 5, repeating: 1, all: 8 };
    await started();

    expect(screen.getByRole("button", { name: /^today/i }).textContent).toContain("2");
    expect(screen.getByRole("button", { name: /upcoming/i }).textContent).toContain("5");
    expect(screen.getByRole("button", { name: /^all/i, pressed: false }).textContent).toContain(
      "8",
    );
    expect(screen.getByRole("heading", { level: 1 }).parentElement?.textContent).toBe("Tasks");
  });

  it("keeps the count beside a title that names one list", async () => {
    await started();

    await userEvent.click(screen.getByRole("button", { name: /Archive/ }));
    await screen.findByText("filed last month");

    expect(screen.getByRole("heading", { level: 1 }).parentElement?.textContent).toBe("Archive1");
  });
});

describe("closing an open task", () => {
  it("hands the keyboard back to the row it was opened from", async () => {
    const user = userEvent.setup();
    await started();

    await user.click(screen.getByText("write the report"));
    await screen.findByRole("textbox", { name: "Title" });

    await user.click(screen.getByRole("button", { name: t("closePanel") }));

    await waitFor(() => expect(screen.queryByRole("textbox", { name: "Title" })).toBeNull());
    expect(document.activeElement).toBe(document.querySelector('[data-row="01A"]'));
  });
});

describe("what a sync brings in", () => {
  it("puts a document that arrived from another machine on the list", async () => {
    const plain = ipc.answer;
    ipc.answer = (cmd, args) => {
      switch (cmd) {
        case "sync_state":
          return Promise.resolve({
            chosen: "G:/My Drive/tisty",
            asked: true,
          });
        case "sync_now":
          return Promise.resolve({ carried: "came", undecided: [], unreadable: [] });
        default:
          return plain(cmd, args);
      }
    };
    await started();

    await waitFor(() =>
      expect(ipc.calls.filter((one) => one.cmd === "sync_now").length).toBeGreaterThan(0),
    );

    await waitFor(() =>
      expect(ipc.calls.filter((one) => one.cmd === "docs").length).toBeGreaterThan(1),
    );
  });
});

describe("what the computers list writes", () => {
  const withMachines = () => {
    const plain = ipc.answer;
    ipc.answer = (cmd, args) => {
      switch (cmd) {
        case "sync_state":
          return Promise.resolve({
            chosen: "G:/My Drive/tisty",
            asked: true,
          });
        case "sync_now":
          return Promise.resolve({ carried: "same", undecided: [], unreadable: [] });
        case "reachable":
          return Promise.resolve({ binary: "C:/Programs/Tisty/tisty.exe" });
        case "checked":
          return Promise.resolve({
            tasks: 1,
            lists: 0,
            agrees: true,
            loose: 0,
            looseBytes: 0,
            astray: [],
            stranded: [],
            missing: [],
            events: 1,
            machines: [
              { id: "mac0-0001", when: Math.floor(Date.now() / 1000), mine: true },
              { id: "win1-0002", when: Math.floor(Date.now() / 1000), mine: false },
            ],
            logBytes: 0,
            docsBytes: 0,
            heldBytes: 0,
            heldFiles: 0,
          });
        case "remove_machine":
        case "identity_shown":
          return Promise.resolve(null);
        default:
          return plain(cmd, args);
      }
    };
  };

  const pushes = () => ipc.calls.filter((one) => one.cmd === "sync_now" && one.args.way === "push");

  it("carries a machine removal out without waiting for the quarter-hour beat", async () => {
    const user = userEvent.setup();
    withMachines();
    await started();

    await user.click(screen.getByRole("button", { name: /settings/i }));
    await user.click(await screen.findByRole("tab", { name: /^security$/i }));
    await screen.findByText("win1-0002");
    await user.click(screen.getByRole("button", { name: /^remove$/i }));
    await user.click(await screen.findByLabelText(/can't be undone/i));
    await user.click(await screen.findByRole("button", { name: /^remove the computer$/i }));
    await waitFor(() =>
      expect(ipc.calls.filter((one) => one.cmd === "remove_machine")).toHaveLength(1),
    );

    await waitFor(() => expect(pushes()).toHaveLength(1), { timeout: 8_000 });
  }, 15_000);
});

describe("the views nothing else opens", () => {
  const goTo = async (name: RegExp) => {
    const user = userEvent.setup();
    await started();
    await user.click(screen.getByRole("button", { name }));
    return user;
  };

  it("shows the quadrants, which the plain list never draws", async () => {
    await goTo(/priorities|prioridades/i);

    expect(await screen.findByRole("heading", { name: /priorities|prioridades/i })).toBeTruthy();
  });

  it("shows what the archive holds, which the open list hides", async () => {
    const user = await goTo(/archive|archivo/i);

    expect(await screen.findByText("filed last month")).toBeTruthy();
    expect(screen.queryByText("write the report")).toBeNull();
    await user.click(screen.getByRole("button", { name: /^(tasks|tareas)$/i }));
    expect(await screen.findByText("write the report")).toBeTruthy();
  });

  it("opens Lists, Tags and the search without losing what was open", async () => {
    const user = await goTo(/lists|listas/i);
    expect(await screen.findByRole("heading", { name: /lists|listas/i })).toBeTruthy();

    await user.click(screen.getByRole("button", { name: /tags|etiquetas/i }));
    expect(await screen.findByRole("heading", { name: /tags|etiquetas/i })).toBeTruthy();

    await user.type(screen.getByRole("textbox", { name: /search tasks|buscar tareas/i }), "report");
    expect(await screen.findByRole("heading", { name: /search|buscador/i })).toBeTruthy();
  });

  it("looks for an update on opening without counting as the button being pressed", async () => {
    const was = ipc.answer;
    const asked: unknown[] = [];
    ipc.answer = (cmd, args) => {
      if (cmd === "update_ready") {
        asked.push(args);
        return Promise.resolve(null);
      }
      return was(cmd, args);
    };
    await started();

    expect(asked[0]).toEqual({ look: "now" });
  });

  it("carries the offer of a newer Tisty through to About", async () => {
    const was = ipc.answer;
    ipc.answer = (cmd, args) => {
      if (cmd === "update_ready") {
        return Promise.resolve({
          version: "9.9.9",
          route: "download",
          installs: true,
        });
      }
      if (cmd === "about") {
        return Promise.resolve({
          version: "0.1.0",
          sandbox: null,
          repository: "https://example.invalid/tisty",
          license: "AGPL-3.0",
          store: "C:/store",
        });
      }
      return was(cmd, args);
    };
    const user = userEvent.setup();
    await started();

    await user.click(screen.getByRole("button", { name: /about|acerca/i }));

    // The waiting version is named twice on purpose: once in the rail, once on the screen itself.
    expect((await screen.findAllByText(/9\.9\.9/)).length).toBeGreaterThan(0);
    expect(screen.getByRole("button", { name: /^update$/i })).toBeTruthy();
  });

  it("takes an offer the Store itself made without leaving the window", async () => {
    const was = ipc.answer;
    ipc.answer = (cmd, args) => {
      if (cmd === "update_ready") {
        return Promise.resolve({
          version: "9.9.9",
          route: "store",
          installs: true,
        });
      }
      if (cmd === "about") {
        return Promise.resolve({
          version: "0.1.0",
          sandbox: null,
          repository: "https://example.invalid/tisty",
          license: "AGPL-3.0",
          store: "C:/store",
        });
      }
      return was(cmd, args);
    };
    const user = userEvent.setup();
    await started();

    await user.click(screen.getByRole("button", { name: /about|acerca/i }));

    expect(await screen.findByRole("button", { name: /^update$/i })).toBeTruthy();
  });

  it("hands the window back when the Store finishes without taking the process", async () => {
    const was = ipc.answer;
    ipc.answer = (cmd, args) => {
      if (cmd === "update_ready") {
        return Promise.resolve({
          version: "9.9.9",
          route: "store",
          installs: true,
        });
      }
      if (cmd === "about") {
        return Promise.resolve({
          version: "0.1.0",
          sandbox: null,
          repository: "https://example.invalid/tisty",
          license: "AGPL-3.0",
          store: "C:/store",
        });
      }
      if (cmd === "update_install") return Promise.resolve();
      return was(cmd, args);
    };
    const user = userEvent.setup();
    await started();

    await user.click(screen.getByRole("button", { name: /about|acerca/i }));
    await user.click(await screen.findByRole("button", { name: /^update$/i }));

    await waitFor(() =>
      expect(screen.getByRole("button", { name: /^update$/i })).toHaveProperty("disabled", false),
    );
  });

  it("says why the update did not happen, and hands the button back", async () => {
    const was = ipc.answer;
    ipc.answer = (cmd, args) => {
      if (cmd === "update_ready") {
        return Promise.resolve({
          version: "9.9.9",
          route: "download",
          installs: true,
        });
      }
      if (cmd === "about") {
        return Promise.resolve({
          version: "0.1.0",
          sandbox: null,
          repository: "https://example.invalid/tisty",
          license: "AGPL-3.0",
          store: "C:/store",
        });
      }
      if (cmd === "update_install") return Promise.reject({ code: "updateGone" });
      return was(cmd, args);
    };
    const user = userEvent.setup();
    await started();

    await user.click(screen.getByRole("button", { name: /about|acerca/i }));
    await user.click(await screen.findByRole("button", { name: /^update$/i }));

    expect(await screen.findByText(/no longer offered/i)).toBeTruthy();
    expect(screen.getByRole("button", { name: /^update$/i })).toHaveProperty("disabled", false);
  });

  it("drops a task from the panel, and takes it off the list", async () => {
    const user = userEvent.setup();
    await started();

    await user.click(screen.getByText("call the bank"));
    await screen.findByRole("textbox", { name: "Title" });
    await user.click(screen.getByRole("button", { name: "More" }));
    await user.click(await screen.findByRole("menuitem", { name: /not doing it/i }));

    await waitFor(() => expect(ipc.calls.some((one) => one.cmd === "discard")).toBe(true));
  });
});

describe("a task opens beside the list, and whole when asked", () => {
  const wide = (px: number) =>
    Object.defineProperty(window, "innerWidth", { configurable: true, writable: true, value: px });
  afterEach(() => wide(1440));

  it("shows it beside the list first, takes the whole window on asking, and comes back beside it", async () => {
    const user = userEvent.setup();
    await started();

    await user.click(screen.getByText("write the report"));
    await user.click(await screen.findByRole("button", { name: t("expand") }));
    const back = await screen.findByRole("button", { name: new RegExp(`^${t("collapse")}`) });
    expect(screen.queryByRole("button", { name: t("expand") })).toBeNull();

    await user.click(back);
    expect(await screen.findByRole("button", { name: t("expand") })).toBeTruthy();
    expect(document.querySelector('[data-row="01A"]')).toBeTruthy();
  });

  it("takes the whole window below 1308, and going back closes the task", async () => {
    wide(1307);
    const user = userEvent.setup();
    await started();

    await user.click(screen.getByText("write the report"));
    await user.click(await screen.findByRole("button", { name: new RegExp(`^${t("collapse")}`) }));

    expect(await screen.findByText("write the report")).toBeTruthy();
    expect(screen.queryByRole("textbox", { name: "Title" })).toBeNull();
  });
});

describe("the example an empty day offers", () => {
  const offered = async (): Promise<[HTMLElement, string]> => {
    const all = unlisted(every());
    const button = await screen.findByRole("button", { name: (said) => all.includes(said) });
    return [button, (button.textContent ?? "").replace(/[«»]/g, "")];
  };

  beforeEach(() => {
    tasks = [];
    const answered = ipc.answer;
    ipc.answer = (cmd, args) =>
      cmd === "capture"
        ? Promise.resolve({ ...bank, id: "01N", title: "buy bread" })
        : answered(cmd, args);
  });

  it("is written in the capture field at a click, and Enter files it", async () => {
    const user = userEvent.setup();
    render(<App />);
    const [button, example] = await offered();

    await user.click(button);

    const field = screen.getByPlaceholderText<HTMLInputElement>(t("addForToday"));
    expect(field.value).toBe(example);
    expect(document.activeElement).toBe(field);

    await user.keyboard("{Enter}");

    await waitFor(() =>
      expect(ipc.calls.find((one) => one.cmd === "capture")?.args.text).toBe(example),
    );
  });

  it("is not written again when the view comes back", async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click((await offered())[0]);
    await user.clear(screen.getByPlaceholderText(t("addForToday")));

    await user.click(screen.getByRole("button", { name: t("archive") }));
    await waitFor(() => expect(screen.queryByPlaceholderText(t("addForToday"))).toBeNull());
    await user.click(screen.getByRole("button", { name: t("tasks") }));

    const back = await screen.findByPlaceholderText<HTMLInputElement>(t("addForToday"));
    expect(back.value).toBe("");
  });
});

describe("the day the calendar turns over", () => {
  beforeEach(() => vi.useFakeTimers({ shouldAdvanceTime: true }));
  afterEach(() => vi.useRealTimers());

  it("reloads once the day turns from the last of a month into the next", async () => {
    vi.setSystemTime(new Date(2026, 7, 31, 23, 59, 0));
    await started();
    const before = ipc.calls.filter((one) => one.cmd === "snapshot").length;

    vi.setSystemTime(new Date(2026, 8, 1, 0, 0, 30));
    await vi.advanceTimersByTimeAsync(60_000);

    await waitFor(() =>
      expect(ipc.calls.filter((one) => one.cmd === "snapshot").length).toBeGreaterThan(before),
    );
  });

  it("stays quiet while the day has not actually changed", async () => {
    vi.setSystemTime(new Date(2026, 7, 15, 10, 0, 0));
    await started();
    const before = ipc.calls.filter((one) => one.cmd === "snapshot").length;

    vi.setSystemTime(new Date(2026, 7, 15, 10, 5, 0));
    await vi.advanceTimersByTimeAsync(60_000);

    expect(ipc.calls.filter((one) => one.cmd === "snapshot").length).toBe(before);
  });
});

describe("the window in focus mode", () => {
  afterEach(() => {
    act(() => focusTo(false));
    act(() => filledTo(false));
    focusWay("full", false);
  });

  it("hides the sidebar and gives the sheet the whole width, then shows it again", async () => {
    await started();
    const grid = document.querySelector("aside")?.parentElement as HTMLElement;
    expect(grid.className).not.toContain("[&>aside]:hidden");

    act(() => focusTo(true));
    expect(grid.className).toContain("[&>aside]:hidden");
    expect(grid.style.gridTemplateColumns).toMatch(/^minmax\(0(px)?, ?1fr\)$/);

    act(() => focusTo(false));
    expect(grid.className).not.toContain("[&>aside]:hidden");
    expect(grid.style.gridTemplateColumns).toBe("");
  });

  it("drops the title bar only once the screen is filled", async () => {
    await started();
    const bars = () => document.querySelectorAll("[data-chrome]").length;
    const before = bars();

    act(() => focusTo(true));
    expect(bars()).toBe(before);

    act(() => filledTo(true));
    expect(bars()).toBeLessThan(before);
  });
});

describe("a language chosen while the window is open", () => {
  afterEach(() => adopt("en"));

  it("draws the memoized window again in the new language", async () => {
    await started();
    expect(screen.queryAllByText("Tareas")).toHaveLength(0);

    act(() => adopt("es"));

    expect((await screen.findAllByText("Tareas")).length).toBeGreaterThan(0);
    expect(screen.queryAllByText("Tasks")).toHaveLength(0);
    expect(screen.getByText("write the report")).toBeTruthy();
  });
});
