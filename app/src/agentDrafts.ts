import { AGENTS_CHANGED } from "./agentsSync";
import type { Drafted, DraftWhom } from "./api/linkedFiles";
import { agentDraftApprove, agentDraftDiscard } from "./api/linkedFiles";

export {
  agentsDrafts,
  type Drafted,
  type DraftFile,
  type DraftHook,
  type DraftWhom,
} from "./api/linkedFiles";

const changed = <T>(done: T): T => {
  window.dispatchEvent(new Event(AGENTS_CHANGED));
  return done;
};

export const draftApprove = (
  draft: Drafted,
  whom: DraftWhom,
): Promise<{ id: string; title: string }> => agentDraftApprove(draft, whom).then(changed);

export const draftDiscard = (draft: Drafted): Promise<void> =>
  agentDraftDiscard(draft).then(changed);
