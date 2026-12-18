import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { t } from "../locales";
import About from "../ui/About";

const opened = vi.hoisted(() => ({ urls: [] as string[] }));

const ipc = vi.hoisted(() => ({
  tries: 0,
  answer: (_cmd: string, _args?: Record<string, unknown>): Promise<unknown> =>
    Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    if (cmd === "about") ipc.tries += 1;
    if (cmd === "open_link") {
      opened.urls.push(String(args?.url ?? ""));
      return Promise.resolve(null);
    }
    return ipc.answer(cmd, args);
  },
}));

const build = {
  version: "0.1.0",
  license: "AGPL-3.0",
  repository: "https://github.com/rgdevment/tisty",
  store: "C:/Users/x/AppData/Roaming/tisty",
};

beforeEach(() => {
  opened.urls = [];
  ipc.tries = 0;
  ipc.answer = () => Promise.resolve(build);
});

describe("the about screen", () => {
  it("says what this build is", async () => {
    render(<About ready={null} onError={() => {}} />);

    expect(await screen.findByText("0.1.0")).toBeTruthy();
  });

  it("recovers from its own failure", async () => {
    ipc.answer = () => Promise.reject(new Error("the store is not readable"));
    render(<About ready={null} onError={() => {}} />);

    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(screen.getByText(/not readable/)).toBeTruthy();

    ipc.answer = () => Promise.resolve(build);
    await userEvent.click(screen.getByRole("button", { name: /try again/i }));

    expect(await screen.findByText("0.1.0")).toBeTruthy();
    await waitFor(() => expect(ipc.tries).toBe(2));
    expect(screen.queryByRole("alert")).toBeNull();
  });
});

describe("the other tools", () => {
  it("points each one at its own repository", async () => {
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");

    await userEvent.click(screen.getByRole("button", { name: /CoPanda/ }));
    await userEvent.click(screen.getByRole("button", { name: /TaBear/ }));

    expect(opened.urls).toEqual(["https://www.copanda.app/", "https://www.tabear.app/"]);
  });

  it("draws an icon for each, not a bullet", async () => {
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");

    for (const name of [/CoPanda/, /TaBear/]) {
      expect(screen.getByRole("button", { name }).querySelector("img")).toBeTruthy();
    }
  });

  it("opens the coffee page for anyone who wants to help", async () => {
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");

    await userEvent.click(screen.getByRole("button", { name: /coffee/i }));

    expect(opened.urls).toEqual(["https://buymeacoffee.com/rgdevment"]);
  });

  it("opens Tisty's own repository as a url", async () => {
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");

    await userEvent.click(screen.getByRole("button", { name: /code on github/i }));

    expect(opened.urls).toContain("https://github.com/rgdevment/tisty");
  });

  it("opens Tisty's own site as a url", async () => {
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");

    await userEvent.click(screen.getByRole("button", { name: /^tisty\.app/i }));

    expect(opened.urls).toEqual(["https://www.tisty.app/"]);
  });

  it("leaves reporting a problem to Health, and carries the page head and the help it is given", async () => {
    render(
      <About
        ready={null}
        onError={() => {}}
        head={<h2>Help and about</h2>}
        help={<p>the help band</p>}
      />,
    );
    await screen.findByText("0.1.0");

    expect(screen.queryByRole("button", { name: "Prepare…" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Help and about" })).toBeTruthy();
    expect(screen.getByText("the help band")).toBeTruthy();
  });
});

const upward = (named: string): string => {
  let at = resolve(".");
  while (!existsSync(join(at, named))) {
    const above = dirname(at);
    if (above === at) throw new Error(`${named} is in no folder above ${resolve(".")}`);
    at = above;
  }
  return join(at, named);
};

describe("the notice every bundled licence asks for", () => {
  it("is shown from the window, and asked for only when it is", async () => {
    let asked = 0;
    ipc.answer = (cmd) => {
      if (cmd !== "notices") return Promise.resolve(build);
      asked += 1;
      return Promise.resolve("MIT License\n\nCopyright (c) alguien");
    };
    render(<About ready={null} onError={() => {}} />);

    const button = await screen.findByText("Third-party notices");
    expect(asked).toBe(0);

    await userEvent.click(button);

    expect(await screen.findByText(/Copyright \(c\) alguien/)).toBeTruthy();
    expect(asked).toBe(1);

    await userEvent.click(button);
    await waitFor(() => {
      expect(screen.queryByText(/Copyright \(c\) alguien/)).toBeNull();
    });
  });

  it("draws the notice as prose, not as the markdown it is written in", async () => {
    const table =
      '<h2 data-at="0-15">In the window</h2><div class="table" data-at="17-60"><table><thead><tr><th>Package</th><th>Licence</th></tr></thead><tbody><tr><td>jiff</td><td>MIT</td></tr></tbody></table></div>';
    ipc.answer = (cmd) => {
      if (cmd === "note_drawn") return Promise.resolve(table);
      return cmd === "notices"
        ? Promise.resolve(
            "## In the window\n\n| Package | Licence |\n| --- | --- |\n| jiff | MIT |",
          )
        : Promise.resolve(build);
    };
    render(<About ready={null} onError={() => {}} />);

    await userEvent.click(await screen.findByText("Third-party notices"));

    const row = await screen.findByRole("cell", { name: "jiff" });
    expect(row.closest("table")).toBeTruthy();
    expect(screen.queryByText(/\| --- \|/)).toBeNull();
    expect(screen.queryByText(/^## /)).toBeNull();
  });

  it("keeps the licence texts behind their own button, asked for only when opened", async () => {
    let asked = 0;
    ipc.answer = (cmd) => {
      if (cmd !== "licences") return Promise.resolve(build);
      asked += 1;
      return Promise.resolve(
        "## Text 1\n\nCarried by `jiff` 0.2.0.\n\n```text\nThe Unlicense\n```",
      );
    };
    render(<About ready={null} onError={() => {}} />);

    const button = await screen.findByText("Licence texts");
    expect(asked).toBe(0);

    await userEvent.click(button);
    expect(await screen.findByText(/The Unlicense/)).toBeTruthy();
    expect(asked).toBe(1);

    await userEvent.click(button);
    await waitFor(() => {
      expect(screen.queryByText(/The Unlicense/)).toBeNull();
    });
  });

  it("says so when the licence texts cannot be read", async () => {
    const said: unknown[] = [];
    ipc.answer = (cmd) =>
      cmd === "licences" ? Promise.reject(new Error("gone")) : Promise.resolve(build);
    render(<About ready={null} onError={(problem) => said.push(problem)} />);

    await userEvent.click(await screen.findByText("Licence texts"));

    await waitFor(() => {
      expect(said.length).toBe(1);
    });
  });

  it("links only to whole addresses from both files, which a window cannot follow otherwise", () => {
    for (const named of ["THIRD-PARTY-BUNDLED.md", "THIRD-PARTY-LICENSES.md"]) {
      const body = readFileSync(upward(named), "utf8");
      const targets = [...body.matchAll(/\]\(([^)\s]+)\)/g)].map((one) => one[1]);
      expect(targets.length).toBeGreaterThan(0);
      for (const target of targets) {
        expect(target, `${named} links to ${target}`).toMatch(/^https:\/\//);
      }
    }
  });
});

// Only the Store speaks for a copy it keeps: what reaches here is what the Store itself has,
// and that one this copy can take without leaving the window.
describe("a newer version the Store itself offers", () => {
  it("claims nothing about what the Store has until a look has said so", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(cmd === "about" ? { ...build, keptByTheStore: true } : null);
    render(<About ready={null} onError={() => {}} />);

    await screen.findByText("0.1.0");
    const update = document.querySelector("[data-setting=update]") as HTMLElement;
    expect(within(update).getByText(/Microsoft Store keeps this copy up to date/i)).toBeTruthy();
    const candidates = document.querySelector("[data-setting=candidates]") as HTMLElement;
    expect(within(candidates).getByText(t("betaStore"))).toBeTruthy();
    expect(candidates.querySelector("[data-note=na]")).toBeTruthy();
    expect(screen.queryByRole("checkbox", { name: /release candidates/i })).toBeNull();
    expect(screen.queryByText(/nothing newer/i)).toBeNull();
    expect(screen.queryByText(/newest version/i)).toBeNull();
  });

  it("says who was asked when pressing the button finds nothing, and says it was pressed", async () => {
    const asked: unknown[] = [];
    ipc.answer = (cmd, args) => {
      if (cmd !== "update_ready") return Promise.resolve({ ...build, keptByTheStore: true });
      asked.push(args);
      return Promise.resolve(null);
    };
    render(<About ready={null} onError={() => {}} />);

    await screen.findByText("0.1.0");
    await userEvent.click(screen.getByRole("button", { name: /check for updates/i }));

    expect(await screen.findByText(/Microsoft Store has nothing newer/i)).toBeTruthy();
    expect(asked).toEqual([{ look: "pressed" }]);
  });

  it("lets what a later look finds replace the answer to an earlier press", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(cmd === "about" ? { ...build, keptByTheStore: true } : null);
    const { rerender } = render(<About ready={null} onError={() => {}} />);

    await screen.findByText("0.1.0");
    await userEvent.click(screen.getByRole("button", { name: /check for updates/i }));
    await screen.findByText(/Microsoft Store has nothing newer/i);

    rerender(
      <About ready={{ version: "1.15.0", route: "store", installs: true }} onError={() => {}} />,
    );

    expect(await screen.findByRole("button", { name: "Update" })).toBeTruthy();
  });

  it("tells a copy the Store did not sell that nobody brings it updates", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(cmd === "about" ? { ...build, keptByTheStore: true, notSold: true } : null);
    render(<About ready={null} onError={() => {}} />);

    await screen.findByText("0.1.0");
    expect(screen.getByText(/did not come from the Microsoft Store/i)).toBeTruthy();
    expect(screen.queryByText(/keeps this copy up to date/i)).toBeNull();
  });

  // «Could not ask» and «nothing for you» read the same on screen, and that is what hid a Store
  // that had not answered for whole versions.
  it("reports a Store that did not answer instead of leaving «nothing newer» standing", async () => {
    const problems: unknown[] = [];
    ipc.answer = (cmd) =>
      cmd === "update_ready"
        ? Promise.reject({ code: "updateUnanswered" })
        : Promise.resolve({ ...build, keptByTheStore: true });
    render(<About ready={null} onError={(problem) => problems.push(problem)} />);

    await screen.findByText("0.1.0");
    await userEvent.click(screen.getByRole("button", { name: /check for updates/i }));

    const note = await waitFor(() => {
      const found = document.querySelector("[data-setting=update] [data-note=err]");
      expect(found).toBeTruthy();
      return found as HTMLElement;
    });
    expect(note.textContent).toMatch(/did not answer/i);
    expect(problems).toEqual([]);
  });

  const waiting = { version: "1.15.0", route: "store" as const, installs: true };

  // The Store says nothing about an update it is already fetching, so the only thing the person
  // can be told is that one is on the way — with no number to put on it and nothing to press.
  it("says the Store is bringing one when the Store is bringing one", async () => {
    render(
      <About
        ready={{
          version: "",
          route: "store",
          installs: false,
          coming: "queued",
        }}
        onError={vi.fn()}
      />,
    );

    expect(await screen.findByText("The Store is bringing a new version")).toBeTruthy();
    expect(screen.getByText(/The Store brings it on its own/)).toBeTruthy();
    expect(
      screen.queryByRole("button", { name: /^update it$/i }),
      "there is nothing to press for: the Store is already on it",
    ).toBeNull();
  });

  it("offers the Store's update even when no number is known for it", async () => {
    render(<About ready={{ version: "", route: "store", installs: true }} onError={vi.fn()} />);

    expect(await screen.findByText("The Store has a new version")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Update" })).toBeTruthy();
  });

  it("says an update paused in the Store will not finish by itself, and opens the Store", async () => {
    render(
      <About
        ready={{ version: "", route: "store", installs: false, coming: "paused" }}
        onError={vi.fn()}
      />,
    );

    expect(await screen.findByText("The Store has a new version")).toBeTruthy();
    expect(screen.getByText("The Store has it paused. Open the Store to resume it.")).toBeTruthy();
    expect(screen.queryByText(/installs itself/i)).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Open the Store" }));

    expect(opened.urls).toContain("ms-windows-store://downloadsandupdates");
  });

  it("names the version it is waiting for, and opens the Store for whoever will not wait", async () => {
    render(
      <About
        ready={{
          version: "1.22.1",
          route: "store",
          installs: false,
          coming: "notYet",
        }}
        onError={vi.fn()}
      />,
    );

    expect(await screen.findByText(/1\.22\.1/)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Open the Store" }));

    expect(opened.urls).toContain("ms-windows-store://downloadsandupdates");
  });

  // A copy left closed for weeks remembers an offer the feed has moved past; the button must not
  // fail the same way for ever, but look again and offer what is out now.
  it("looks again when the offer it clicked is off the feed, and offers what is out now", async () => {
    const problems: unknown[] = [];
    const seen: string[] = [];
    ipc.answer = (cmd) => {
      seen.push(cmd);
      if (cmd === "update_install") return Promise.reject({ code: "updateMoved", name: "1.17.0" });
      if (cmd === "update_ready")
        return Promise.resolve({
          version: "1.17.0",
          route: "download",
          installs: true,
        });
      return Promise.resolve(build);
    };
    render(
      <About
        ready={{ version: "1.15.1", route: "download", installs: true }}
        onError={(problem) => problems.push(problem)}
      />,
    );

    await screen.findByText("0.1.0");
    expect(screen.getByText(/1\.15\.1/)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: /update/i }));

    await screen.findByText(/^Tisty 1\.17\.0/);
    expect(screen.queryByText(/1\.15\.1/)).toBeNull();
    expect(seen.filter((cmd) => cmd === "update_ready")).toEqual(["update_ready"]);
    expect(problems).toEqual([]);
    expect(document.querySelector("[data-setting=update] [data-note=err]")?.textContent).toContain(
      "That version is no longer offered; 1.17.0 is.",
    );
  });

  it("is taken with the one button, and never through a door to the Store", async () => {
    render(<About ready={waiting} onError={() => {}} />);

    await screen.findByText("0.1.0");

    expect(screen.queryByRole("button", { name: /open the store/i })).toBeNull();
    expect(screen.getByRole("button", { name: /update/i })).toBeTruthy();
    expect(opened.urls).toEqual([]);
  });
});

describe("a copy the Store keeps", () => {
  it("is offered the rating beside the star, and neither is offered twice", async () => {
    ipc.answer = (cmd) =>
      Promise.resolve(cmd === "about" ? { ...build, keptByTheStore: true } : null);
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");

    await userEvent.click(screen.getByRole("button", { name: /rate it in the store/i }));
    await userEvent.click(screen.getByRole("button", { name: /star on github/i }));

    expect(opened.urls).toEqual([
      "ms-windows-store://review/?ProductId=9PGVWXD8X93N",
      "https://github.com/rgdevment/Tisty",
    ]);
  });

  it("keeps the rating out of a copy the Store does not keep", async () => {
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");

    expect(screen.queryByRole("button", { name: /rate it in the store/i })).toBeNull();
    expect(screen.getByRole("button", { name: /star on github/i })).toBeTruthy();
  });
});

// A copy that updates itself says it is on the newest one only after a look that got an answer today.
describe("whether this copy is on the newest version", () => {
  const update = () => document.querySelector("[data-setting=update]") as HTMLElement;
  const days = (ago: number) => new Date(Date.now() - ago * 86_400_000).toISOString();

  it("claims nothing before any look got an answer", async () => {
    render(<About ready={null} onError={() => {}} />);

    await screen.findByText("0.1.0");
    expect(within(update()).getByText(t("lookNotHeard"))).toBeTruthy();
    expect(within(update()).queryByText(t("lookNowNone"))).toBeNull();
  });

  it("says it is on the newest one after an answer from today", async () => {
    ipc.answer = () => Promise.resolve({ ...build, standing: { phrase: "none", looked: days(0) } });
    render(<About ready={null} onError={() => {}} />);

    expect(await screen.findByText(t("lookNowNone"))).toBeTruthy();
  });

  it("names the day of an older answer instead of saying it is up to date", async () => {
    ipc.answer = () => Promise.resolve({ ...build, standing: { phrase: "none", looked: days(3) } });
    render(<About ready={null} onError={() => {}} />);

    await screen.findByText("0.1.0");
    expect(within(update()).getByText(/^Last answered /)).toBeTruthy();
    expect(within(update()).queryByText(t("lookNowNone"))).toBeNull();
  });

  it("says it is on the newest one when a press gets an answer, and reads the answer's day again", async () => {
    ipc.answer = (cmd) => Promise.resolve(cmd === "update_ready" ? null : build);
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");
    const before = ipc.tries;

    await userEvent.click(screen.getByRole("button", { name: /check for updates/i }));

    expect(await within(update()).findByText(t("lookNowNone"))).toBeTruthy();
    await waitFor(() => expect(ipc.tries).toBe(before + 1));
  });

  it("shows a press nobody answered as an error in its row", async () => {
    const problems: unknown[] = [];
    ipc.answer = (cmd) =>
      cmd === "update_ready" ? Promise.reject({ code: "updateNoAnswer" }) : Promise.resolve(build);
    render(<About ready={null} onError={(problem) => problems.push(problem)} />);

    await screen.findByText("0.1.0");
    await userEvent.click(screen.getByRole("button", { name: /check for updates/i }));

    const note = await waitFor(() => {
      const found = update().querySelector("[data-note=err]");
      expect(found).toBeTruthy();
      return found as HTMLElement;
    });
    expect(note.textContent).toContain(t("updateNoAnswer"));
    expect(within(update()).queryByText(t("lookNowNone"))).toBeNull();
    expect(problems).toEqual([]);
  });
});

describe("the update rows in settings", () => {
  const withLook = (extra: Record<string, unknown> = {}) => {
    const calls: { cmd: string; args?: Record<string, unknown> }[] = [];
    ipc.answer = (cmd, args) => {
      if (cmd === "about") return Promise.resolve({ ...build, ...extra });
      calls.push({ cmd, args });
      return Promise.resolve(cmd === "update_source" ? (args?.said ?? null) : null);
    };
    return calls;
  };

  it("turns the look on its own off through update_look", async () => {
    const calls = withLook({ lookAlone: true });
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");

    const box = screen.getByRole("checkbox", { name: new RegExp(t("lookAlone")) });
    expect((box as HTMLInputElement).checked).toBe(true);
    await userEvent.click(box);

    await waitFor(() =>
      expect(calls.filter((one) => one.cmd === "update_look").map((one) => one.args)).toEqual([
        { wants: false },
      ]),
    );
    expect((box as HTMLInputElement).checked).toBe(false);
  });

  it("looks on its own until somebody says otherwise", async () => {
    withLook();
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");

    const box = screen.getByRole("checkbox", { name: new RegExp(t("lookAlone")) });
    expect((box as HTMLInputElement).checked).toBe(true);
  });

  it("puts the look back when it could not be kept", async () => {
    ipc.answer = (cmd) =>
      cmd === "about"
        ? Promise.resolve({ ...build, lookAlone: true })
        : Promise.reject(new Error("not written"));
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");

    const box = screen.getByRole("checkbox", { name: new RegExp(t("lookAlone")) });
    await userEvent.click(box);

    await waitFor(() => expect((box as HTMLInputElement).checked).toBe(true));
  });

  it("sends the own source it was given through update_source", async () => {
    const calls = withLook();
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");

    const field = document.querySelector("[data-setting=ownSource] input") as HTMLInputElement;
    await userEvent.type(field, "https://mirror.example/update/");
    await userEvent.click(screen.getByRole("button", { name: t("ownSourceSave") }));

    await waitFor(() =>
      expect(calls.filter((one) => one.cmd === "update_source").map((one) => one.args)).toEqual([
        { said: "https://mirror.example/update/" },
      ]),
    );
  });

  it("removes the own source by sending none", async () => {
    const calls = withLook({ ownSource: "https://mirror.example/update/" });
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");

    await userEvent.click(screen.getByRole("button", { name: t("remove") }));

    await waitFor(() =>
      expect(calls.filter((one) => one.cmd === "update_source").map((one) => one.args)).toEqual([
        { said: null },
      ]),
    );
  });

  it("offers no own source to a copy the Store keeps", async () => {
    withLook({ keptByTheStore: true });
    render(<About ready={null} onError={() => {}} />);
    await screen.findByText("0.1.0");

    expect(document.querySelector("[data-setting=ownSource]")).toBeNull();
  });
});
