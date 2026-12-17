import { fireEvent, render, renderHook, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { AgentDoc, Place, Said } from "../agentDocs";
import { AGENTS_ICON, AGENTS_NAME, type AgentRow, folderShown } from "../agentsSync";
import type { Filed, Folded, Papers } from "../core";
import { showAll } from "../hiding";
import { adopt } from "../locales";
import AgentCard, { AgentButtons, AgentTrail } from "../ui/AgentCard";
import { useAgentRows, whomOf } from "../ui/agentRows";
import Tree from "../ui/Tree";
import { useAgentShelf } from "../ui/useAgentCard";

const ipc = vi.hoisted(() => ({
  rows: [] as unknown[],
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "places_rules") {
      const open = { makes: ["doc"], pages: true, moves: true, copies: true };
      const shut = { makes: [], pages: false, moves: false, copies: false };
      return Promise.resolve({ plain: open, agents: open, ideas: shut, diary: shut });
    }
    if (cmd === "agents_rows") return Promise.resolve(ipc.rows);
    if (cmd === "agents_state") {
      return Promise.resolve({
        folder: "A",
        held: 1,
        consented: true,
        allOn: true,
        assistants: [],
      });
    }
    return Promise.resolve(cmd.startsWith("doc_") ? null : []);
  },
}));

vi.mock("../desk", () => {
  const desk = { papersChanged: vi.fn() };
  return { useDesk: () => desk, useDeskActs: () => desk };
});

const folder = (
  id: string,
  name: string,
  parent: string | null,
  more: Partial<Folded> = {},
): Folded => ({
  id,
  name,
  parent,
  icon: null,
  color: null,
  holds: 0,
  archived: false,
  away: false,
  ...more,
});

const doc = (id: string, title: string, at: string, more: Partial<Filed> = {}): Filed => ({
  id,
  file: `f-${id}`,
  title,
  folder: at,
  archived: false,
  away: false,
  wrote: "2026-11-19T10:00:00Z",
  ...more,
});

const ROOT = folder("A", AGENTS_NAME, null, { icon: AGENTS_ICON });
const GLOBAL = folder("G", "Global", "A", { holds: 3 });
const CLAUDE = folder("C", "Claude", "A", { holds: 1 });
const DESK = folder("M", "desk", "A", { agents: { computer: "Desk", mine: true, room: false } });
const DESK_CLAUDE = folder("MC", "Claude", "M", { agents: { mine: true, room: true } });
const FOLDERS = [ROOT, GLOBAL, CLAUDE, DESK, DESK_CLAUDE];

const skillRow = (id: string, name: string, level: string, more: Partial<AgentRow> = {}) =>
  ({
    file: `f-${id}`,
    everyone: true,
    kind: "skill",
    level,
    name,
    label: name.split("/")[0],
    skill: name.split("/")[0],
    ...more,
  }) satisfies AgentRow;

const ruleRow = {
  file: "f-r1",
  everyone: true,
  kind: "rule",
  level: "claude",
  name: "rules/horario.md",
  label: "Horario",
  skill: null,
} satisfies AgentRow;

beforeEach(() => {
  adopt("en");
  showAll();
  document.elementFromPoint = () => null;
  ipc.rows = [];
  ipc.calls = [];
});

describe("how the folder of all computers reads", () => {
  const global = folder("G", "Global", "A");

  it("says all your computers for Global under Agents, in both languages", () => {
    expect(folderShown(global, FOLDERS)).toBe("All your computers");
    adopt("es");
    expect(folderShown(global, FOLDERS)).toBe("Todos tus equipos");
  });

  it("keeps Global without the folders, and any other folder by its own name", () => {
    expect(folderShown(global)).toBe("Global");
    expect(folderShown(CLAUDE, FOLDERS)).toBe("Claude");
    expect(folderShown(folder("x", "Global", null), FOLDERS)).toBe("Global");
    expect(folderShown(folder("y", "Global", "other"), FOLDERS)).toBe("Global");
  });

  it("draws the trail of a card with all your computers where Global stood", () => {
    render(<AgentTrail trail={[ROOT, GLOBAL]} />);
    expect(screen.getByRole("navigation").textContent).toBe("Agents/All your computers");
  });
});

describe("whom a skill of all the computers is for", () => {
  const row = (level: string, everyone = true, kind: AgentRow["kind"] = "skill") =>
    ({ ...skillRow("1", "x/SKILL.md", level), everyone, kind }) satisfies AgentRow;

  it("says all for a global one, shared for codex or the harness, and only the agent for the rest", () => {
    expect(whomOf(row("global"))).toBe("all");
    expect(whomOf(row("codex"))).toBe("shared");
    expect(whomOf(row("dsh"))).toBe("shared");
    expect(whomOf(row("claude"))).toBe("only Claude");
  });

  it("says it as well of a skill of one computer, and nothing of a rule or a row not yet known", () => {
    expect(whomOf(row("global", false))).toBe("all");
    expect(whomOf(row("codex", false))).toBe("shared");
    expect(whomOf(row("claude", false))).toBe("only Claude");
    expect(whomOf(row("claude", true, "rule"))).toBeUndefined();
    expect(whomOf(undefined)).toBeUndefined();
  });

  it("says it in Spanish", () => {
    adopt("es");
    expect(whomOf(row("global"))).toBe("todos");
    expect(whomOf(row("codex"))).toBe("compartida");
    expect(whomOf(row("claude"))).toBe("solo Claude");
  });
});

const unfoldAll = () => {
  for (let round = 0; round < 6; round += 1) {
    const shut = screen.queryAllByRole("button", { name: /^(Open|Expand|Unfold) / });
    if (shut.length === 0) break;
    for (const one of shut) fireEvent.click(one);
  }
};

const follows = (a: Node, b: Node) =>
  Boolean(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING);

describe("Global in the sidebar", () => {
  it("says all or shared beside each skill of Global, and draws Skills before Rules", async () => {
    ipc.rows = [
      skillRow("s1", "solo/SKILL.md", "global"),
      skillRow("s2", "pr/SKILL.md", "codex"),
      skillRow("s3", "pr/run.md", "codex"),
      ruleRow,
    ];
    const papers: Papers = {
      folders: FOLDERS,
      docs: [
        doc("s1", "global · solo/SKILL.md", "G"),
        doc("s2", "codex · pr/SKILL.md", "G"),
        doc("s3", "codex · pr/run.md", "G"),
        doc("r1", "claude · rules/horario.md", "C"),
      ],
    };
    render(<Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} unfolded />);
    await waitFor(() => expect(screen.queryAllByRole("button").length).toBeGreaterThan(0));
    unfoldAll();
    await screen.findByText("Horario");
    const solo = await screen.findByRole("button", { name: "solo" });
    expect(solo.textContent).toContain("all");
    const group = document.querySelector<HTMLElement>("[data-skill]");
    expect(group?.textContent).toContain("shared");
    expect(group?.textContent).not.toContain("files");
    expect(follows(screen.getByText("Skills"), screen.getByText("Rules"))).toBe(true);
    expect(follows(solo, screen.getByText("Rules"))).toBe(true);
  });
});

describe("a document moved to Global in the sidebar", () => {
  it("asks for its row again when only its folder changed, and then draws it inside Skills", async () => {
    const before = [doc("s1", "claude · solo/SKILL.md", "MC")];
    ipc.rows = [skillRow("s1", "solo/SKILL.md", "claude", { everyone: false })];
    const { result, rerender } = renderHook(({ papers }) => useAgentRows(papers), {
      initialProps: { papers: { folders: FOLDERS, docs: before } as Papers },
    });
    await waitFor(() => expect(result.current.get("f-s1")?.everyone).toBe(false));
    const asked = () => ipc.calls.filter((one) => one.cmd === "agents_rows");
    expect(asked()).toHaveLength(1);

    ipc.rows = [skillRow("s1", "solo/SKILL.md", "claude", { everyone: true })];
    const moved: Papers = { folders: FOLDERS, docs: [{ ...before[0], folder: "G" }] };
    rerender({ papers: moved });
    await waitFor(() => expect(result.current.get("f-s1")?.everyone).toBe(true));
    expect(asked()).toHaveLength(2);
    expect(asked()[1].args.only).toEqual(["f-s1"]);

    render(<Tree papers={moved} onOpen={vi.fn()} onFile={vi.fn()} unfolded />);
    await waitFor(() => expect(screen.queryAllByRole("button").length).toBeGreaterThan(0));
    unfoldAll();
    const skills = await screen.findByText("Skills");
    const solo = await screen.findByRole("button", { name: "solo" });
    expect(follows(skills, solo)).toBe(true);
    expect(solo.textContent).toContain("only Claude");
  });
});

const place = (said: Said, more: Partial<Place> = {}): Place => ({
  assistant: "codex",
  named: "Codex",
  at: "/home/me/.agents/skills/x/SKILL.md",
  said,
  shared: 1,
  changed: "2026-11-19T10:42:00Z",
  bytes: 2048,
  kept: [],
  heldBy: [],
  clash: false,
  theirs: null,
  readers: ["Codex", "OpenCode"],
  folder: "/home/me/.agents/skills/x",
  ...more,
});

const skill = (places: Place[], more: Partial<AgentDoc> = {}): AgentDoc => ({
  kind: "skill",
  level: "codex",
  named: "Codex",
  name: "x/SKILL.md",
  label: "x",
  code: false,
  folderOff: false,
  here: "applied",
  print: "p1",
  proposal: null,
  called: { title: "x", of: { is: "everyone" } },
  rivals: [],
  places,
  own: { about: null, fields: [], raw: null },
  missed: [],
  unasked: [],
  absent: [],
  copyTo: [],
  clipboard: false,
  ...more,
});

const rule = (places: Place[]): AgentDoc => ({
  ...skill(places),
  kind: "rule",
  level: "claude",
  named: "Claude",
  name: "CLAUDE.md",
  label: "CLAUDE.md",
});

const BODY = "---\nagent: codex/skill/x/SKILL.md\n---\n# x\n";

function Both({ doc: shown }: { doc: AgentDoc }) {
  const shelf = useAgentShelf("f.md");
  const card = {
    doc: shown,
    file: "f.md",
    id: "01R",
    editing: false,
    locked: false,
    onEdit: vi.fn(),
    onSettle: vi.fn(() => Promise.resolve()),
    onTaken: vi.fn(() => Promise.resolve()),
    onError: vi.fn(),
  };
  return (
    <>
      <AgentCard card={card} shelf={shelf} body={BODY} />
      <AgentButtons card={card} shelf={shelf} />
    </>
  );
}

const facts = () => screen.getByLabelText("Agent file");

describe("the card of a skill", () => {
  it("says for whom it is, then each copy with its folder, readers and one copy they read together", () => {
    render(<Both doc={skill([place({ state: "synced" })])} />);
    expect(facts().textContent).toContain("For whom");
    expect(facts().textContent).toContain("The shared folder");
    expect(screen.getByText("/home/me/.agents/skills/x")).toBeTruthy();
    expect(screen.getByText("Codex")).toBeTruthy();
    expect(screen.getByText("OpenCode")).toBeTruthy();
    expect(facts().textContent).toContain("One copy they read together");
    expect(facts().textContent).not.toContain("Read by");
    expect(facts().textContent).not.toContain("Written to");
  });

  it("says who is not given it, who waits for a yes and who is not on this computer", () => {
    render(
      <Both
        doc={skill([place({ state: "synced" })], {
          level: "global",
          named: null,
          missed: ["Claude"],
          unasked: ["Kiro"],
          absent: ["Cline", "Antigravity"],
        })}
      />,
    );
    expect(facts().textContent).toContain("All your agents");
    expect(facts().textContent).toContain("Not given toClaude");
    expect(facts().textContent).toContain("Waiting for your yes in SkillsKiro");
    expect(facts().textContent).toContain("Cline, Antigravity");
  });

  it("leaves out the reach rows when there are no names", () => {
    render(<Both doc={skill([place({ state: "synced" })])} />);
    expect(facts().textContent).not.toContain("Not given to");
    expect(facts().textContent).not.toContain("Waiting for your yes");
    expect(facts().textContent).not.toContain("they get it once installed");
  });

  it("gives one block per copy, with no together line for a single reader", () => {
    render(
      <Both
        doc={skill([
          place({ state: "synced" }, { readers: ["Codex"] }),
          place(
            { state: "off" },
            {
              assistant: "claude",
              named: "Claude",
              at: "/home/me/.claude/skills/x/SKILL.md",
              folder: "/home/me/.claude/skills/x",
              readers: ["Claude"],
            },
          ),
        ])}
      />,
    );
    expect(screen.getByText("/home/me/.agents/skills/x")).toBeTruthy();
    expect(screen.getByText("/home/me/.claude/skills/x")).toBeTruthy();
    expect(facts().textContent).not.toContain("One copy they read together");
  });

  it("has no agent label in its head and no pause at the foot", () => {
    render(<Both doc={skill([place({ state: "synced" }, { readers: ["Codex"] })])} />);
    expect(screen.getAllByText("Codex")).toHaveLength(1);
    expect(screen.queryByRole("button", { name: /^Pause / })).toBeNull();
    expect(screen.queryByRole("button", { name: /^Resume / })).toBeNull();
  });

  it("pauses the agent of a copy from the dots", async () => {
    render(<Both doc={skill([place({ state: "synced" })])} />);
    await userEvent.click(screen.getByRole("button", { name: "More for this copy" }));
    await userEvent.click(await screen.findByRole("menuitem", { name: "Pause Codex" }));
    await waitFor(() =>
      expect(ipc.calls.find((one) => one.cmd === "agents_turn")?.args).toEqual({
        assistant: "codex",
        on: false,
      }),
    );
  });

  it("offers to resume a paused copy and turns it back on", async () => {
    render(<Both doc={skill([place({ state: "off" })])} />);
    await userEvent.click(screen.getByRole("button", { name: "More for this copy" }));
    await userEvent.click(await screen.findByRole("menuitem", { name: "Resume Codex" }));
    await waitFor(() =>
      expect(ipc.calls.find((one) => one.cmd === "agents_turn")?.args).toEqual({
        assistant: "codex",
        on: true,
      }),
    );
  });

  it("offers no dots on a copy that was never allowed", () => {
    render(<Both doc={skill([place({ state: "noConsent" })])} />);
    expect(screen.queryByRole("button", { name: "More for this copy" })).toBeNull();
  });
});

describe("the card of a rule", () => {
  it("keeps Read by, its paths and the pause at the foot, with no dots", () => {
    render(
      <Both
        doc={rule([
          place({ state: "synced" }, { assistant: "claude", named: "Claude", readers: ["Claude"] }),
        ])}
      />,
    );
    expect(facts().textContent).toContain("Read byClaude");
    expect(facts().textContent).toContain("Written to");
    expect(facts().textContent).not.toContain("For whom");
    expect(screen.getByRole("button", { name: "Pause sync with Claude" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "More for this copy" })).toBeNull();
  });

  it("joins every reader of a copy in Read by", () => {
    render(<Both doc={rule([place({ state: "synced" })])} />);
    expect(facts().textContent).toContain("Read byCodex, OpenCode");
  });
});
