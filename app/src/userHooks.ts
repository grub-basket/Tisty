import type { HookEvent, HookTools } from "./api/linkedFiles";
import { valuesIn, withField } from "./front";

export {
  type AgentHook,
  type DistroHook,
  type DistroState,
  type FoundHook,
  type FoundUnfit,
  type HookEvent,
  type HookLook,
  type HookState,
  type HookTools,
  hookBring,
  hookLook,
  hookLookWsl,
  hookNew,
  hookOriginals,
  hookPutBack,
  hookRegister,
  hooksFound,
  hookTakeOriginal,
  hookTry,
  hookUnregister,
  type NewHook,
  type Original,
  type OriginalState,
  type Tried,
} from "./api/linkedFiles";

export const HOOK_EVENTS: readonly HookEvent[] = [
  "start",
  "prompt",
  "before-tool",
  "after-tool",
  "stop",
];
export const HOOK_TOOLS: readonly HookTools[] = ["any", "shell", "write", "mcp"];
export const HOOK_EXTENSIONS = ["ps1", "sh", "py", "js"] as const;
export const HOOK_AGENTS: readonly (readonly [string, string])[] = [
  ["claude-code", "Claude Code"],
  ["codex", "Codex"],
  ["cursor", "Cursor"],
  ["copilot", "GitHub Copilot CLI"],
  ["antigravity", "Antigravity CLI"],
  ["gemini-cli", "Gemini CLI"],
  ["qwen", "Qwen Code"],
  ["factory", "Factory Droid"],
  ["devin", "Devin Desktop"],
];

// Copilot in another of its homes: `copilot@work` writes to `~/.copilot-work`.
const COPILOT_HOME = /^copilot@[a-z0-9-]+$/;
const COPILOT_NAME = "GitHub Copilot CLI";

/** An agent a hook can name: one of the list, or Copilot in another of its homes. */
export const hookAgentKnown = (id: string): boolean =>
  HOOK_AGENTS.some(([known]) => known === id) || COPILOT_HOME.test(id);

/** Copilot's other homes the connections list shows, in this computer or a distro, each once. */
export const copilotHomes = (
  seen: readonly { readonly id: string; readonly name: string }[],
): (readonly [string, string])[] => {
  const found = new Map<string, string>();
  for (const one of seen) {
    const id = one.id.slice(one.id.lastIndexOf(":") + 1);
    if (COPILOT_HOME.test(id) && !found.has(id))
      found.set(id, one.name || `${COPILOT_NAME} · ${id}`);
  }
  return [...found];
};

/** The name a hook's agent shows: Copilot's other homes name their folder, or their id when it is not known. */
export const hookAgentNamed = (
  id: string,
  homes: readonly (readonly [string, string])[] = [],
): string =>
  HOOK_AGENTS.find(([known]) => known === id)?.[1] ??
  homes.find(([known]) => known === id)?.[1] ??
  (COPILOT_HOME.test(id) ? `${COPILOT_NAME} · ${id}` : id);

export const HOOK_TIMEOUT = 10;
export const HOOK_TIMEOUT_AT_MOST = 600;

/** When a hook runs: what its `hook-` lines say, and what the new-hook ask and the hook's page set. */
export interface HookTrigger {
  readonly event: HookEvent;
  readonly tools: HookTools;
  readonly timeout: number;
  readonly agents: readonly string[];
}

// A whole number of seconds, and at least one agent the form can show: the core reads nothing else.
export const triggerFits = (trigger: HookTrigger): boolean =>
  trigger.agents.some(hookAgentKnown) &&
  Number.isInteger(trigger.timeout) &&
  trigger.timeout >= 1 &&
  trigger.timeout <= HOOK_TIMEOUT_AT_MOST;

const firstIn = (body: string, key: string): string | undefined => valuesIn(body, key)?.[0]?.trim();

/** A hook's moment as its `hook-` lines say; a line it cannot read falls back to the new-hook defaults. */
export const triggerIn = (body: string): HookTrigger => {
  const event = HOOK_EVENTS.find((one) => one === firstIn(body, "hook-event")) ?? "before-tool";
  const tools = HOOK_TOOLS.find((one) => one === firstIn(body, "hook-tools")) ?? "any";
  const timeout = Number(firstIn(body, "hook-timeout"));
  return {
    event,
    tools,
    timeout: Number.isInteger(timeout) && timeout > 0 ? timeout : HOOK_TIMEOUT,
    agents: (valuesIn(body, "hook-agents") ?? []).map((one) => one.trim()).filter(Boolean),
  };
};

/** The hook's `hook-` lines rewritten to `trigger`; its card line, its title and its script stay as they are. */
export const withTrigger = (body: string, trigger: HookTrigger): string =>
  (
    [
      ["hook-event", trigger.event],
      ["hook-tools", onTools(trigger.event) ? trigger.tools : "any"],
      ["hook-timeout", String(trigger.timeout)],
      ["hook-agents", `[${trigger.agents.join(", ")}]`],
    ] as const
  ).reduce((now, [key, value]) => withField(now, key, value), body);

const NAME = /^[a-z0-9_][a-z0-9._-]{0,59}$/;

export const hookNameFits = (stem: string): boolean => NAME.test(stem) && !stem.endsWith(".");

export const onTools = (event: HookEvent): boolean =>
  event === "before-tool" || event === "after-tool";

/// Under this many seconds a hook on every tool call has little left for its script once a shell starts and a busy
/// computer slows it: the measure of 08-12 gave up to 0.4 s to start a shell and 0.6 s to stop a process tree.
export const SHORT_ON_EVERY_TOOL = 5;

/** A hook that runs around every tool call with a short time: said when it is written or registered, never stopped. */
export const shortOnEveryTool = (trigger: Pick<HookTrigger, "event" | "tools" | "timeout">) =>
  onTools(trigger.event) && trigger.tools === "any" && trigger.timeout < SHORT_ON_EVERY_TOOL;

// The entry is cut from its file mid-line: its first line lost the indent the others keep.
export const entryShown = (raw: string): string => {
  const [first = "", ...rest] = raw.split(/\r?\n/);
  const indents = rest
    .filter((line) => line.trim() !== "")
    .map((line) => line.length - line.trimStart().length);
  const cut = indents.length > 0 ? Math.min(...indents) : 0;
  return [
    first.trimStart(),
    ...rest.map((line) => (line.trim() === "" ? "" : line.slice(cut))),
  ].join("\n");
};
