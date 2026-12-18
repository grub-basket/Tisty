import { frontLines } from "tisty-editor/read";
import { type AgentDoc, agentDo, type Place } from "./api/linkedFiles";
import { valuesIn } from "./front";

export {
  type AgentDoc,
  type AgentKind,
  type Agreeing,
  agentAgree,
  agentApprove,
  agentDiscard,
  agentDoc,
  agentLeave,
  agentSettle,
  agentTake,
  type Backup,
  type Hand,
  type Here,
  type NamedDoc,
  type OwnFront,
  type Place,
  type Proposal,
  type Said,
  type Theirs,
  type Whose,
  type Wrote,
} from "./api/linkedFiles";

const LEVEL = /^[a-z0-9-]{1,40}$/;
const KINDS = new Set(["rule", "skill", "memory", "hook"]);
const FLAGS = new Set(["crlf", "as-is", "bom", "open-end"]);
const ON_COMPUTER = /^on-[a-z0-9_]{1,48}$/;
const BARRED = /[\\:,[\]"'#\p{Cc}]/u;
const NAME_BYTES = 400;

const nameFits = (name: string): boolean =>
  name !== "" &&
  new TextEncoder().encode(name).length <= NAME_BYTES &&
  !BARRED.test(name) &&
  name.trim() === name &&
  name.split("/").every((step) => step !== "" && step !== "." && step !== "..");

// The same test the core makes, so a stray `agent:` never holds a page for an answer that cannot come.
export const carded = (body: string): boolean => {
  const [address = "", ...flags] = valuesIn(body, "agent") ?? [];
  const [level = "", kind = "", ...name] = address.split("/");
  return (
    LEVEL.test(level) &&
    KINDS.has(kind) &&
    nameFits(name.join("/")) &&
    flags.every((one) => FLAGS.has(one) || ON_COMPUTER.test(one)) &&
    flags.filter((one) => ON_COMPUTER.test(one)).length <= 1
  );
};

export const agentHead = (body: string): string => {
  const held = carded(body) ? frontLines(body) : null;
  if (!held) return "";
  let at = body.startsWith("\uFEFF") ? 1 : 0;
  for (const _ of held) {
    const next = body.indexOf("\n", at);
    if (next < 0) return body;
    at = next + 1;
  }
  return body.slice(0, at);
};

export const agentBring = (
  file: string,
  at: string,
  print: string,
  seen: string | null = null,
): Promise<void> => agentDo(file, at, { do: "bring", print, file: seen }).then(() => undefined);
export const agentHeld = (file: string, at: string, backup: number | null): Promise<string> =>
  agentDo(file, at, { do: "held", backup }).then((text) => text ?? "");
export const agentRestore = (file: string, at: string, backup: number): Promise<void> =>
  agentDo(file, at, { do: "restore", backup }).then(() => undefined);

const MARKDOWN = new Set(["md", "markdown", "mdc"]);

export const extensionOf = (at: string): string | undefined =>
  at.match(/\.([a-z0-9]+)$/i)?.[1]?.toLowerCase();

export const fencedFile = (text: string, at: string): string => {
  const runs = Array.from(text.matchAll(/^\s*(`+)/gm), (one) => one[1].length);
  const fence = "`".repeat(Math.max(2, ...runs) + 1);
  const ending = extensionOf(at) ?? "text";
  const tongue = MARKDOWN.has(ending) ? "markdown" : ending;
  const closed = text === "" || text.endsWith("\n") ? text : `${text}\n`;
  return `${fence}${tongue}\n${closed}${fence}\n`;
};

export const touched = (place: Place): boolean =>
  place.said.state === "outside" || place.said.state === "both" || place.said.state === "unproven";

const TISTY_MEMORY = /(^|\/)tisty-memory(\.instructions)?\.md$/;

/** A rule in Tisty's own memory file for an agent: the card calls it a memory, the engine writes it as a rule. */
export const tistyMemory = (doc: Pick<AgentDoc, "kind" | "name">): boolean =>
  doc.kind === "rule" && TISTY_MEMORY.test(doc.name);
