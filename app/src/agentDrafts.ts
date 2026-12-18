import { invoke } from "@tauri-apps/api/core";
import { AGENTS_CHANGED } from "./agentsSync";

export interface DraftFile {
  readonly path: string;
  readonly text: string;
}

export interface DraftHook {
  readonly event: string;
  readonly tools: string;
  readonly timeout: number;
  readonly agents: readonly string[];
}

export interface DraftWhom {
  readonly here: boolean;
  readonly assistant: string | null;
  readonly suggested: boolean;
  readonly files: readonly DraftFile[];
  readonly lands: readonly string[];
  readonly blocked: { readonly code: string; readonly said: string } | null;
}

export interface Drafted {
  readonly id: string;
  readonly kind: "rule" | "skill" | "hook" | "memory";
  readonly name: string;
  readonly print: string;
  readonly at: string;
  readonly via: string | null;
  readonly fits: boolean;
  readonly files: readonly DraftFile[];
  readonly hook: DraftHook | null;
  readonly whoms: readonly DraftWhom[];
}

export const agentsDrafts = (): Promise<Drafted[]> => invoke("agents_drafts");

const changed = <T>(done: T): T => {
  window.dispatchEvent(new Event(AGENTS_CHANGED));
  return done;
};

export const draftApprove = (
  draft: Drafted,
  whom: DraftWhom,
): Promise<{ id: string; title: string }> =>
  invoke<{ id: string; title: string }>("agent_draft_approve", {
    id: draft.id,
    print: draft.print,
    hereOnly: whom.here,
    assistant: whom.assistant,
  }).then(changed);

export const draftDiscard = (draft: Drafted): Promise<void> =>
  invoke<void>("agent_draft_discard", { id: draft.id, print: draft.print }).then(changed);
