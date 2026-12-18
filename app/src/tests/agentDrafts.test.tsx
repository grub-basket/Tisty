import { render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Drafted } from "../agentDrafts";
import { adopt } from "../locales";
import AgentDrafts from "../ui/AgentDrafts";

const ipc = vi.hoisted(() => ({
  drafts: [] as unknown[],
  calls: [] as { cmd: string; args: unknown }[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: unknown) => {
    ipc.calls.push({ cmd, args });
    if (cmd === "agents_drafts") return Promise.resolve(ipc.drafts);
    return Promise.resolve(null);
  },
}));

const whom = (assistant: string | null, more: Partial<Drafted["whoms"][number]> = {}) => ({
  here: true,
  assistant,
  suggested: false,
  files: [{ path: "rules/style.md", text: "Spanish.\n" }],
  lands: [],
  blocked: null,
  ...more,
});

const draft = (more: Partial<Drafted> = {}): Drafted => ({
  id: "d1",
  kind: "rule",
  name: "style",
  print: "p1",
  at: "2026-12-17T10:00:00Z",
  via: "claude-code",
  fits: true,
  files: [{ path: "style", text: "Spanish.\n" }],
  hook: null,
  whoms: [whom("claude"), whom("copilot", { suggested: true })],
  ...more,
});

describe("AgentDrafts", () => {
  beforeEach(() => {
    adopt("en");
    ipc.calls = [];
    ipc.drafts = [];
  });

  it("shows_nothing_when_no_proposal_waits", async () => {
    render(<AgentDrafts active />);
    await waitFor(() => expect(ipc.calls.some((one) => one.cmd === "agents_drafts")).toBe(true));
    expect(screen.queryByText(/New proposals/)).toBeNull();
  });

  it("asks_for_nothing_while_the_folder_is_not_agents", () => {
    ipc.drafts = [draft()];
    render(<AgentDrafts active={false} />);
    expect(ipc.calls.length).toBe(0);
  });

  it("titles_the_list_with_how_many_wait_and_selects_the_suggested_whom", async () => {
    ipc.drafts = [draft()];
    render(<AgentDrafts active />);
    expect(await screen.findByText("New proposals (1)")).toBeTruthy();
    const pick = screen.getByLabelText("For whom") as HTMLSelectElement;
    expect(pick.selectedOptions[0]?.textContent).toContain("(the agent suggests it)");
    expect(pick.options.length).toBe(2);
  });

  it("shows_the_front_callout_of_a_hook_and_says_approving_runs_nothing", async () => {
    ipc.drafts = [
      draft({
        kind: "hook",
        name: "guard.sh",
        hook: { event: "before-tool", tools: "shell", timeout: 30, agents: ["claude"] },
        whoms: [whom(null, { suggested: true })],
      }),
    ];
    render(<AgentDrafts active />);
    expect(await screen.findByText(/When it runs/)).toBeTruthy();
    expect(screen.getByText(/approving it runs nothing/)).toBeTruthy();
  });

  it("hides_approve_when_the_place_is_blocked_and_still_lets_the_person_discard", async () => {
    ipc.drafts = [
      draft({
        whoms: [
          whom("claude", { suggested: true, blocked: { code: "agentDraftTaken", said: "Style" } }),
        ],
      }),
    ];
    render(<AgentDrafts active />);
    expect(await screen.findByText(/A document already has that place/)).toBeTruthy();
    expect(screen.queryByText("Approve")).toBeNull();
    expect(screen.getByText("Discard")).toBeTruthy();
  });

  it("hides_approve_for_a_proposal_that_does_not_fit", async () => {
    ipc.drafts = [draft({ fits: false, whoms: [] })];
    render(<AgentDrafts active />);
    expect(await screen.findByText(/only discard it/)).toBeTruthy();
    expect(screen.queryByText("Approve")).toBeNull();
  });

  it("offers_approve_when_nothing_blocks_it", async () => {
    ipc.drafts = [draft()];
    render(<AgentDrafts active />);
    await screen.findByText("New proposals (1)");
    expect(screen.getByText("Approve")).toBeTruthy();
  });
});
