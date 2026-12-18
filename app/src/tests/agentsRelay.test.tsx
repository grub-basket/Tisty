import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { adopt } from "../locales";
import type { RecordRow, Relaying } from "../relaying";
import AgentsRelay from "../ui/AgentsRelay";
import type { Run, Word } from "../ui/Card";
import { IDLE } from "../ui/working";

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

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const row = (more: Partial<RecordRow> = {}): RecordRow => ({
  computer: { kind: "here" },
  repo: "0123456789abcdef",
  client: "claude-code",
  task: null,
  branch: "main",
  commit: "a1b2c3d",
  uncommitted: 2,
  ahead: 1,
  behind: 0,
  upstream: "set",
  checked: "2026-12-01T12:00:00Z",
  last: "2026-12-01T12:00:00Z",
  openTurn: false,
  folder: "/work",
  repoName: "github.com/example/tool",
  travels: true,
  ...more,
});

const relaying = (
  kept: Partial<Relaying["kept"]> = {},
  wipedBy: string | null = null,
): Relaying => ({
  kept: {
    on: true,
    since: "2026-12-01T00:00:00Z",
    here: [],
    elsewhere: [],
    pending: [],
    sends: [],
    leftOut: [],
    ...kept,
  },
  wipedBy,
});

const quietly: Run = (_card, work, then) => {
  const job = typeof work === "function" ? work() : work;
  void job.then(then);
};

let now: Relaying;
let told: Word[] = [];

beforeEach(() => {
  told = [];
  adopt("en");
  ipc.calls = [];
  now = relaying();
  ipc.answer = (cmd) => {
    if (cmd === "sync_now") return Promise.resolve({});
    return Promise.resolve(now);
  };
});

const shown = async (state: Relaying) => {
  now = state;
  const user = userEvent.setup();
  render(
    <AgentsRelay busy={IDLE} quietly={quietly} tell={(word) => word && told.push(word)} open />,
  );
  await waitFor(() => expect(sent("relay_kept")).toHaveLength(1));
  await screen.findByRole("switch");
  return user;
};

describe("the relay row", () => {
  it("asks before it turns on and sends nothing if the person cancels", async () => {
    const user = await shown(relaying({ on: false }));
    await user.click(await screen.findByRole("switch"));
    expect(await screen.findByText("Turn on relay between your computers?")).toBeTruthy();
    expect(sent("relay_turn")).toHaveLength(0);
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(sent("relay_turn")).toHaveLength(0);
    expect(sent("sync_now")).toHaveLength(0);
  });

  it("turns on only after the confirmation and does not push yet", async () => {
    const user = await shown(relaying({ on: false }));
    await user.click(await screen.findByRole("switch"));
    await user.click(await screen.findByRole("button", { name: "Turn on" }));
    await waitFor(() => expect(sent("relay_turn")).toHaveLength(1));
    expect(sent("relay_turn")[0].args).toEqual({ on: true });
    expect(sent("sync_now")).toHaveLength(0);
  });

  it("turns off without asking and pushes so the others hear the tombstone", async () => {
    const user = await shown(relaying());
    await user.click(await screen.findByRole("switch"));
    await waitFor(() => expect(sent("relay_turn")).toHaveLength(1));
    expect(sent("relay_turn")[0].args).toEqual({ on: false });
    await waitFor(() => expect(sent("sync_now")).toHaveLength(1));
    expect(sent("sync_now")[0].args).toEqual({ way: "push", by: "tisty" });
  });

  it("lists the pending projects with Send and Don't send", async () => {
    const user = await shown(relaying({ pending: ["github.com/a/b", "github.com/a/c"] }));
    expect(await screen.findByText("2 new projects not sent")).toBeTruthy();
    expect(screen.getByText("github.com/a/b")).toBeTruthy();
    expect(screen.getAllByRole("button", { name: "Send to my other computers" })).toHaveLength(2);
    expect(screen.getAllByRole("button", { name: "Don't send" })).toHaveLength(2);

    await user.click(screen.getAllByRole("button", { name: "Send to my other computers" })[0]);
    await waitFor(() => expect(sent("relay_send")).toHaveLength(1));
    expect(sent("relay_send")[0].args).toEqual({ origins: ["github.com/a/b"] });
    await waitFor(() => expect(sent("sync_now")).toHaveLength(1));
    expect(sent("sync_now")[0].args).toEqual({ way: "push", by: "tisty" });
  });

  it("leaves a pending project out and pushes", async () => {
    const user = await shown(relaying({ pending: ["github.com/a/b"] }));
    await user.click(await screen.findByRole("button", { name: "Don't send" }));
    await waitFor(() => expect(sent("relay_leave_out")).toHaveLength(1));
    expect(sent("relay_leave_out")[0].args).toEqual({ rule: "github.com/a/b" });
    await waitFor(() => expect(sent("sync_now")).toHaveLength(1));
  });

  it("shows what is kept on request, from this computer and from the others", async () => {
    const user = await shown(
      relaying({
        sends: ["github.com/example/tool"],
        here: [row()],
        elsewhere: [
          row({
            computer: { kind: "named", name: "Studio" },
            repoName: "github.com/example/tool",
            branch: "feat/z",
            folder: null,
          }),
        ],
        leftOut: ["github.com/private"],
      }),
    );
    expect(screen.queryByText("On this computer")).toBeNull();
    await user.click(await screen.findByRole("button", { name: "See what is kept" }));
    expect(await screen.findByText("On this computer")).toBeTruthy();
    expect(screen.getByText("From your other computers")).toBeTruthy();
    expect(screen.getByText(/Studio ·/)).toBeTruthy();
    expect(screen.getByText(/feat\/z/)).toBeTruthy();
    expect(screen.getByText("github.com/private")).toBeTruthy();
    expect(screen.queryByText(/\/work/)).toBeNull();
    await user.click(screen.getByRole("button", { name: "Hide what is kept" }));
    expect(screen.queryByText("On this computer")).toBeNull();
  });

  it("says nothing is kept yet when both lists are empty", async () => {
    const user = await shown(relaying());
    await user.click(await screen.findByRole("button", { name: "See what is kept" }));
    expect(await screen.findByText(/Nothing kept yet/)).toBeTruthy();
  });

  it("allows a left-out project again and pushes", async () => {
    const user = await shown(relaying({ leftOut: ["github.com/private"] }));
    await user.click(await screen.findByRole("button", { name: "See what is kept" }));
    await user.click(await screen.findByRole("button", { name: "Allow again" }));
    await waitFor(() => expect(sent("relay_let_in")).toHaveLength(1));
    expect(sent("relay_let_in")[0].args).toEqual({ rule: "github.com/private" });
    await waitFor(() => expect(sent("sync_now")).toHaveLength(1));
  });

  it("deletes on every computer only after the person confirms it cannot be undone", async () => {
    const user = await shown(relaying());
    await user.click(await screen.findByRole("button", { name: "Delete on all my computers" }));
    const go = await screen.findByRole("button", { name: "Delete everywhere" });
    expect((go as HTMLButtonElement).disabled).toBe(true);
    expect(sent("relay_wipe_all")).toHaveLength(0);
    await user.click(screen.getByRole("checkbox"));
    expect((go as HTMLButtonElement).disabled).toBe(false);
    await user.click(go);
    await waitFor(() => expect(sent("relay_wipe_all")).toHaveLength(1));
    await waitFor(() => expect(sent("sync_now")).toHaveLength(1));
    expect(sent("sync_now")[0].args).toEqual({ way: "push", by: "tisty" });
  });

  it("does not delete when the person cancels", async () => {
    const user = await shown(relaying());
    await user.click(await screen.findByRole("button", { name: "Delete on all my computers" }));
    await user.click(await screen.findByRole("button", { name: "Cancel" }));
    expect(sent("relay_wipe_all")).toHaveLength(0);
    expect(sent("sync_now")).toHaveLength(0);
  });

  it("says by whom it was turned off when another computer deleted everything", async () => {
    await shown(relaying({ on: false }, "Studio"));
    expect(await screen.findByText("Deleted from Studio, so it was turned off here.")).toBeTruthy();
  });

  it("says it generally when the computer that deleted had no name", async () => {
    await shown(relaying({ on: false }, ""));
    expect(
      await screen.findByText("Deleted from another computer, so it was turned off here."),
    ).toBeTruthy();
  });

  it("shows no deletion note while it is on", async () => {
    await shown(relaying({ on: true }, "Studio"));
    expect(screen.queryByText(/turned off here/)).toBeNull();
  });

  it("offers to delete on all computers even with the switch off, and confirms before it does", async () => {
    const user = await shown(relaying({ on: false }));
    const button = await screen.findByRole("button", { name: "Delete on all my computers" });
    await user.click(button);
    const go = await screen.findByRole("button", { name: "Delete everywhere" });
    expect((go as HTMLButtonElement).disabled).toBe(true);
    expect(sent("relay_wipe_all")).toHaveLength(0);
    await user.click(screen.getByRole("checkbox"));
    await user.click(go);
    await waitFor(() => expect(sent("relay_wipe_all")).toHaveLength(1));
    await waitFor(() => expect(sent("sync_now")).toHaveLength(1));
    expect(sent("sync_now")[0].args).toEqual({ way: "push", by: "tisty" });
  });

  it("does not delete with the switch off when the person cancels", async () => {
    const user = await shown(relaying({ on: false }));
    await user.click(await screen.findByRole("button", { name: "Delete on all my computers" }));
    await user.click(await screen.findByRole("button", { name: "Cancel" }));
    expect(sent("relay_wipe_all")).toHaveLength(0);
  });

  it("shows the delete button once, not twice, with the switch on", async () => {
    await shown(relaying({ on: true }));
    expect(
      await screen.findAllByRole("button", { name: "Delete on all my computers" }),
    ).toHaveLength(1);
  });

  const wipeAndRead = async (answer: Relaying) => {
    const user = await shown(relaying());
    ipc.answer = (cmd) => {
      if (cmd === "sync_now") return Promise.resolve({});
      return Promise.resolve(cmd === "relay_wipe_all" ? answer : now);
    };
    await user.click(await screen.findByRole("button", { name: "Delete on all my computers" }));
    await user.click(await screen.findByRole("checkbox"));
    await user.click(await screen.findByRole("button", { name: "Delete everywhere" }));
    await waitFor(() => expect(told.length).toBeGreaterThan(0));
    return told[told.length - 1].text;
  };

  it("tells the others will delete theirs when the wipe was sent", async () => {
    const said = await wipeAndRead({ ...relaying({ on: false }), wipeSent: true });
    expect(said).toBe("Deleted here. Your other computers delete theirs when they sync.");
  });

  it("says so when this computer could not ask the others", async () => {
    const said = await wipeAndRead({ ...relaying({ on: false }), wipeSent: false });
    expect(said).toContain("could not ask the others");
  });

  it("uses the ordinary text when the answer does not say", async () => {
    const said = await wipeAndRead(relaying({ on: false }));
    expect(said).toBe("Deleted here. Your other computers delete theirs when they sync.");
  });
});
