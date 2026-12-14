// The real agent door (`tisty mcp`) over stdio, on the same profile as the app a case drives.
import { spawn } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");

export const CLI = process.env.TISTY_E2E_CLI ?? join(root, "target", "debug", "tisty.exe");

// The folders the app's `e2e` profile set aside, named whole: the CLI beside the debug window is the
// release sidecar `tauri build` copies there, and a release build ignores TISTY_PROFILE.
export const envOf = (home) => ({
  TISTY_DATA: join(home, "data", "sandboxes", "e2e"),
  TISTY_CONFIG: join(home, "config", "sandboxes", "e2e"),
  TISTY_CACHE: join(home, "cache", "sandboxes", "e2e"),
});

// A debug CLI would set the folders aside a second time under a profile, so none reaches it.
const unprofiled = () => {
  const { TISTY_PROFILE: _, ...rest } = process.env;
  return rest;
};

export const agentOn = (env) => {
  const child = spawn(CLI, ["mcp"], { env: { ...unprofiled(), ...env }, stdio: ["pipe", "pipe", "ignore"] });
  const waiting = new Map();
  let buffer = "";
  let next = 0;
  child.stdout.on("data", (chunk) => {
    buffer += chunk;
    let at = buffer.indexOf("\n");
    while (at >= 0) {
      const line = buffer.slice(0, at).trim();
      buffer = buffer.slice(at + 1);
      at = buffer.indexOf("\n");
      if (!line) continue;
      const said = JSON.parse(line);
      waiting.get(said.id)?.(said);
      waiting.delete(said.id);
    }
  });
  const send = (message) => child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", ...message })}\n`);
  const ask = (method, params) =>
    new Promise((done, failed) => {
      next += 1;
      const id = next;
      const late = setTimeout(() => failed(new Error(`the agent door never answered ${method}`)), 30_000);
      waiting.set(id, (said) => {
        clearTimeout(late);
        done(said);
      });
      send({ id, method, params });
    });
  const door = {
    started: async () => {
      await ask("initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "e2e-agent", version: "0" } });
      send({ method: "notifications/initialized" });
    },
    call: async (name, args) => {
      const said = await ask("tools/call", { name, arguments: args });
      if (said.error || said.result?.isError) throw new Error(`${name} was refused: ${JSON.stringify(said.error ?? said.result)}`);
      return said.result?.content?.map((one) => one.text ?? "").join("\n") ?? "";
    },
    stop: () => {
      child.stdin.end();
      child.kill();
    },
  };
  return door;
};
