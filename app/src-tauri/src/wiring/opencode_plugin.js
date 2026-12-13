import { spawn } from "node:child_process";

const ASKED_BEFORE = ["write", "bash", "apply_patch"];
const EDITING = ["write", "edit", "apply_patch"];
const SHELLS = ["bash"];
const SKILL = "skill";
const OURS = "tisty_";
const ABORTED = "MessageAbortedError";

const asked = (moment, heard) =>
  new Promise((resolve) => {
    let said = "";
    let child;
    try {
      child = spawn(TISTY, ["hook", "opencode", moment], {
        stdio: ["pipe", "pipe", "ignore"],
        windowsHide: true,
      });
    } catch {
      resolve(null);
      return;
    }
    const timer = setTimeout(() => {
      try {
        child.kill();
      } catch {}
      resolve(null);
    }, SECONDS[moment] * 1000);
    child.on("error", () => {
      clearTimeout(timer);
      resolve(null);
    });
    child.stdout.setEncoding("utf8");
    child.stdout.on("data", (chunk) => {
      said += chunk;
    });
    child.on("close", () => {
      clearTimeout(timer);
      try {
        resolve(said.trim() ? JSON.parse(said) : null);
      } catch {
        resolve(null);
      }
    });
    child.stdin.on("error", () => {});
    child.stdin.end(JSON.stringify(heard));
  });

const told = (said, key) => (typeof said?.[key] === "string" ? said[key] : null);

export const TistyHooks = async ({ client, directory } = {}) => {
  const opened = new Map();
  const children = new Map();
  const handed = new Set();
  const agents = new Map();
  const stopped = new Set();

  const heard = (input, args) => ({
    session_id: input?.sessionID,
    parent_session_id: children.get(input?.sessionID),
    tool_name: input?.tool,
    tool_input: args ?? {},
    cwd: directory,
  });

  const opening = (id) => {
    if (!opened.has(id)) {
      opened.set(
        id,
        asked("start", { session_id: id, source: "startup", cwd: directory }).then((said) =>
          told(said, "context"),
        ),
      );
    }
    return opened.get(id);
  };

  const followed = (id, text) => {
    const prompt = client?.session?.prompt;
    const agent = agents.get(id);
    if (typeof prompt !== "function" || !agent) return;
    handed.add(id);
    Promise.resolve()
      .then(() =>
        prompt.call(client.session, {
          path: { id },
          body: { agent, parts: [{ type: "text", text, synthetic: true }] },
        }),
      )
      .then((answer) => {
        if (answer?.error) handed.delete(id);
      })
      .catch(() => handed.delete(id));
  };

  return {
    "chat.message": async (input, output) => {
      try {
        const agent = [output?.message?.agent, input?.agent].find(
          (one) => typeof one === "string" && one,
        );
        if (input?.sessionID) stopped.delete(input.sessionID);
        if (input?.sessionID && agent) agents.set(input.sessionID, agent);
      } catch {}
    },
    "experimental.chat.system.transform": async (input, output) => {
      try {
        const id = input?.sessionID;
        if (!id || children.has(id) || !Array.isArray(output?.system)) return;
        const context = await opening(id);
        if (context) output.system.push(context);
      } catch {}
    },
    "tool.execute.before": async (input, output) => {
      let denied = null;
      try {
        if (!input?.sessionID || !ASKED_BEFORE.includes(input?.tool)) return;
        denied = told(await asked("before", heard(input, output?.args)), "deny");
      } catch {}
      if (denied) throw new Error(denied);
    },
    "tool.execute.after": async (input, output) => {
      try {
        const tool = input?.tool;
        if (!input?.sessionID || typeof tool !== "string") return;
        if (tool === SKILL) {
          if (SECONDS[SKILL]) await asked(SKILL, heard(input, input?.args));
          return;
        }
        const shell = SHELLS.includes(tool);
        if (!shell && !EDITING.includes(tool) && !tool.startsWith(OURS)) return;
        const call = heard(input, input?.args);
        // Only the exit code: opencode mixes stderr into the output, which can name another pull request.
        const ended = output?.metadata;
        if (shell && (ended?.killed === true || ended?.timeout === true)) {
          call.tool_response = { interrupted: true };
        } else if (shell && typeof ended?.exit === "number") {
          call.tool_response = { exit_code: ended.exit };
        }
        const said = await asked(shell ? "shell" : "tool", call);
        const context = told(said, "context");
        // Every tool's context reaches the agent, as a shell's does: after a done it is the only way it hears.
        if (context && typeof output?.output === "string") {
          output.output = `${output.output}\n\n${context}`;
        }
      } catch {}
    },
    event: async ({ event } = {}) => {
      try {
        const info = event?.properties?.info;
        if (event?.type === "session.created" && info?.id && info?.parentID) {
          children.set(info.id, children.get(info.parentID) ?? info.parentID);
        }
        const cut =
          event?.type === "session.error"
            ? [event?.properties?.sessionID, event?.properties?.error]
            : event?.type === "message.updated" && info?.role === "assistant"
              ? [info?.sessionID, info?.error]
              : [];
        if (cut[0] && cut[1]?.name === ABORTED) stopped.add(cut[0]);
        if (event?.type !== "session.idle") return;
        const id = event?.properties?.sessionID;
        if (!id || children.has(id) || stopped.has(id)) return;
        const again = handed.delete(id);
        const said = await asked("stop", { session_id: id, stop_hook_active: again, cwd: directory });
        const followup = told(said, "followup");
        if (followup && !again) followed(id, followup);
      } catch {}
    },
  };
};
