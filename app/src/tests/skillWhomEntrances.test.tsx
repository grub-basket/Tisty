import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { AgentDoc, Place, Said } from "../agentDocs";
import type { AgentGroups } from "../agentGroups";
import { AGENTS_ICON, AGENTS_NAME, type AgentRow } from "../agentsSync";
import type { Filed, Folded, Papers } from "../core";
import { showAll } from "../hiding";
import { adopt } from "../locales";
import { shortLeft } from "../skillMaking";
import AgentCard, { AgentButtons } from "../ui/AgentCard";
import AgentGroupRows from "../ui/AgentGroupRows";
import Tree from "../ui/Tree";
import { useAgentShelf } from "../ui/useAgentCard";

const ipc = vi.hoisted(() => ({
  rows: [] as unknown[],
  short: [] as unknown[],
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
    if (cmd === "agents_skill_plan") return Promise.resolve([]);
    if (cmd === "agents_skills_short") return Promise.resolve(ipc.short);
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

vi.mock("../desk", () => ({
  useDesk: () => ({ papersChanged: vi.fn() }),
  useDeskActs: () => ({ papersChanged: vi.fn() }),
  useDeskIfAny: () => null,
  useDeskActsIfAny: () => null,
}));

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

const filed = (id: string, title: string, at: string): Filed => ({
  id,
  file: `f-${id}`,
  title,
  folder: at,
  archived: false,
  away: false,
  wrote: "2026-11-19T10:00:00Z",
});

const skillRow = (id: string, name: string, level: string, everyone: boolean): AgentRow => ({
  file: `f-${id}`,
  everyone,
  kind: "skill",
  level,
  name,
  label: name.split("/")[0],
  skill: name.split("/")[0],
});

const ROOT = folder("A", AGENTS_NAME, null, { icon: AGENTS_ICON });
const GLOBAL = folder("G", "Global", "A", { holds: 1 });
const DESK = folder("M", "desk", "A", { agents: { computer: "Desk", mine: true, room: false } });
const DESK_CLAUDE = folder("MC", "Claude", "M", { holds: 2, agents: { mine: true, room: true } });
const LAPTOP = folder("O", "laptop", "A", {
  agents: { computer: "Laptop", mine: false, room: false },
});

const unfoldAll = () => {
  for (let round = 0; round < 6; round += 1) {
    const shut = screen.queryAllByRole("button", { name: /^(Open|Expand|Unfold) / });
    if (shut.length === 0) break;
    for (const one of shut) fireEvent.click(one);
  }
};

beforeEach(() => {
  adopt("en");
  showAll();
  document.elementFromPoint = () => null;
  ipc.rows = [];
  ipc.short = [];
  ipc.calls = [];
  shortLeft.put([]);
});

const NONE: AgentGroups = {
  rules: [],
  ruleTargets: [],
  skills: [],
  hooks: [],
  left: [],
  emptied: new Set(),
};

const groupRows = (more: Partial<Parameters<typeof AgentGroupRows>[0]> = {}) =>
  render(
    <ul>
      <AgentGroupRows
        groups={NONE}
        scope="here"
        sections={{ shut: () => false, turn: () => {} }}
        depth={0}
        step={12}
        paper={(one) => <li key={one.id}>{one.title}</li>}
        skill={() => null}
        rowOf={(key) => ({ "data-row": key }) as never}
        tistySkills={false}
        agents={[]}
        {...more}
      />
    </ul>,
  );

describe("the plus of Skills in Global", () => {
  it("draws Skills with a plus even with no skill yet, and asks to make one", () => {
    const onNewSkill = vi.fn();
    groupRows({ onNewSkill });
    expect(screen.getByText("Skills")).toBeTruthy();
    const plus = screen.getByRole("button", { name: "New skill" });
    expect(plus.getAttribute("data-row")).toBe("skills:new");
    fireEvent.click(plus);
    expect(onNewSkill).toHaveBeenCalledOnce();
  });

  it("draws no Skills and no plus where it cannot make one", () => {
    groupRows();
    expect(screen.queryByText("Skills")).toBeNull();
    expect(screen.queryByRole("button", { name: "New skill" })).toBeNull();
  });

  it("says it in Spanish", () => {
    adopt("es");
    groupRows({ onNewSkill: vi.fn() });
    expect(screen.getByRole("button", { name: "Skill nueva" })).toBeTruthy();
  });

  it("warns under the skills of those Claude Code does not get, and only when there are skills", async () => {
    ipc.short = [{ name: "solo", file: "f-s1", readers: ["Codex"] }];
    const { unmount } = groupRows({
      groups: { ...NONE, skills: [{ doc: filed("s1", "solo", "G") }] },
      onNewSkill: vi.fn(),
    });
    expect((await screen.findByRole("status")).textContent).toContain("1 skill does not reach");
    unmount();
    groupRows({ onNewSkill: vi.fn() });
    expect(screen.queryByRole("status")).toBeNull();
  });
});

describe("the plus of Skills in the sidebar", () => {
  const drawn = async (onNewSkill: (here: boolean) => void, docs: Filed[] = []) => {
    const papers: Papers = { folders: [ROOT, GLOBAL, DESK, DESK_CLAUDE, LAPTOP], docs };
    render(
      <Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} unfolded onNewSkill={onNewSkill} />,
    );
    await waitFor(() => expect(screen.queryAllByRole("button").length).toBeGreaterThan(0));
    unfoldAll();
  };

  it("makes a skill for all computers from Global and one for this computer from its folder", async () => {
    const onNewSkill = vi.fn();
    await drawn(onNewSkill, [filed("d1", "Tono", "G")]);
    const pluses = await screen.findAllByRole("button", { name: "New skill" });
    expect(pluses.length).toBeGreaterThanOrEqual(2);
    const rows = pluses.map((one) => one.getAttribute("data-row"));
    const mine = pluses[rows.indexOf("skills:new:M")];
    const all = pluses[rows.indexOf("skills:new")];
    fireEvent.click(mine);
    expect(onNewSkill).toHaveBeenLastCalledWith(true);
    fireEvent.click(all);
    expect(onNewSkill).toHaveBeenLastCalledWith(false);
  });

  it("draws the skills of this computer's folder on top, then Rules and memory below", async () => {
    ipc.rows = [
      skillRow("s1", "mine/SKILL.md", "claude", false),
      {
        file: "f-r1",
        everyone: false,
        kind: "rule",
        level: "claude",
        name: "rules/a.md",
        label: "Tono",
        skill: null,
      },
    ];
    await drawn(vi.fn(), [filed("s1", "claude · mine/SKILL.md", "MC"), filed("r1", "Tono", "MC")]);
    const skill = await screen.findByRole("button", { name: "mine" });
    const rules = await screen.findByText("Rules and memory");
    expect(skill.compareDocumentPosition(rules) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    const desk = document.getElementById("holds-M") as HTMLElement;
    expect(within(desk).getAllByText("Skills").length).toBeGreaterThan(0);
    const claude = document.getElementById("holds-MC");
    if (claude) expect(within(claude).queryByRole("button", { name: "mine" })).toBeNull();
  });

  it("gives no plus for another computer's folder", async () => {
    await drawn(vi.fn());
    const other = document.getElementById("holds-O");
    if (other) expect(within(other).queryByRole("button", { name: "New skill" })).toBeNull();
    expect(
      screen
        .queryAllByRole("button", { name: "New skill" })
        .some((one) => one.getAttribute("data-row") === "skills:new:O"),
    ).toBe(false);
  });

  it("draws no plus when the sidebar was not asked to make skills", async () => {
    const papers: Papers = { folders: [ROOT, GLOBAL, DESK, DESK_CLAUDE], docs: [] };
    render(<Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} unfolded />);
    await waitFor(() => expect(screen.queryAllByRole("button").length).toBeGreaterThan(0));
    unfoldAll();
    expect(screen.queryByRole("button", { name: "New skill" })).toBeNull();
  });
});

const place = (said: Said): Place => ({
  assistant: "codex",
  named: "Codex",
  at: "/home/me/.agents/skills/x/SKILL.md",
  said,
  shared: 1,
  changed: null,
  bytes: null,
  kept: [],
  heldBy: [],
  clash: false,
  theirs: null,
  readers: ["Codex"],
  folder: "~/.agents/skills/x",
});

const skill = (more: Partial<AgentDoc> = {}): AgentDoc => ({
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
  places: [place({ state: "synced" })],
  own: { about: null, fields: [], raw: null },
  missed: [],
  unasked: [],
  absent: [],
  copyTo: [],
  clipboard: false,
  ...more,
});

function Card({ doc, locked = false }: { doc: AgentDoc; locked?: boolean }) {
  const shelf = useAgentShelf("f.md");
  const card = {
    doc,
    file: "f.md",
    id: "01R",
    editing: false,
    locked,
    onEdit: vi.fn(),
    onSettle: vi.fn(() => Promise.resolve()),
    onTaken: vi.fn(() => Promise.resolve()),
    onError: vi.fn(),
  };
  return (
    <>
      <AgentCard card={card} shelf={shelf} body="---\nagent: codex/skill/x/SKILL.md\n---\n# x\n" />
      <AgentButtons card={card} shelf={shelf} />
    </>
  );
}

describe("the For whom row of a skill card", () => {
  const facts = () => screen.getByLabelText("Agent file");

  it("says for whom it is, with Change and Give it to all when it is not for all", () => {
    render(<Card doc={skill()} />);
    expect(facts().textContent).toContain("The shared folder");
    expect(within(facts()).getByRole("button", { name: "Change" })).toBeTruthy();
    expect(within(facts()).getByRole("button", { name: "Give it to all" })).toBeTruthy();
  });

  it("offers only Change when it is already for all", () => {
    render(<Card doc={skill({ level: "global", named: null })} />);
    expect(within(facts()).getByRole("button", { name: "Change" })).toBeTruthy();
    expect(within(facts()).queryByRole("button", { name: "Give it to all" })).toBeNull();
  });

  it("opens the change on the current choice from Change", () => {
    render(<Card doc={skill()} />);
    fireEvent.click(within(facts()).getByRole("button", { name: "Change" }));
    expect(screen.getByText("For whom is x")).toBeTruthy();
    expect(
      (screen.getByRole("radio", { name: /Only the shared folder/ }) as HTMLInputElement).checked,
    ).toBe(true);
  });

  it("opens the change with all your agents chosen from Give it to all", () => {
    render(<Card doc={skill()} />);
    fireEvent.click(within(facts()).getByRole("button", { name: "Give it to all" }));
    expect(
      (screen.getByRole("radio", { name: /All your agents/ }) as HTMLInputElement).checked,
    ).toBe(true);
    expect((screen.getByRole("button", { name: "Save" }) as HTMLButtonElement).disabled).toBe(
      false,
    );
  });

  it("offers nothing on a skill of another computer or with the card locked", () => {
    const { unmount } = render(<Card doc={skill({ here: "otherComputer" })} />);
    expect(facts().textContent).toContain("For whom");
    expect(within(facts()).queryByRole("button", { name: "Change" })).toBeNull();
    expect(within(facts()).queryByRole("button", { name: "Give it to all" })).toBeNull();
    unmount();
    render(<Card doc={skill()} locked />);
    expect(within(facts()).queryByRole("button", { name: "Change" })).toBeNull();
    expect(within(facts()).queryByRole("button", { name: "Give it to all" })).toBeNull();
  });

  it("offers nothing on a rule", () => {
    render(<Card doc={skill({ kind: "rule", level: "claude", name: "CLAUDE.md" })} />);
    expect(within(facts()).queryByRole("button", { name: "Change" })).toBeNull();
  });
});
