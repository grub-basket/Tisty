import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import type { Name } from "../bridge";
import { simulate } from "../simulated";

const here = dirname(fileURLToPath(import.meta.url));
const lib = readFileSync(join(here, "../../src-tauri/src/lib.rs"), "utf8");

// A key missing here, or left over, fails the type check; the shell must answer each one.
const KNOWN = {
  phone_standing: true,
  phone_photo: true,
  phone_task: true,
  phone_complete: true,
  phone_reopen: true,
  phone_step: true,
  phone_papers: true,
  phone_doc: true,
  phone_bring: true,
  phone_picture: true,
  phone_open: true,
  phone_round: true,
  phone_scan: true,
  phone_join: true,
  phone_join_signed: true,
  phone_joined: true,
  phone_join_cancel: true,
  reminders_book: true,
  reminders_standing: true,
  reminders_ask: true,
  reminders_opened: true,
  "plugin:barcode-scanner|scan": true,
  "plugin:barcode-scanner|request_permissions": true,
  "plugin:barcode-scanner|cancel": true,
} as const satisfies Record<Name, true>;

const registered = (): Set<string> => {
  const block = /generate_handler!\s*\[([\s\S]*?)\]\s*\)/.exec(lib);
  if (!block) throw new Error("no generate_handler! in lib.rs");
  const names = block[1]
    .replace(/\/\/.*$/gm, "")
    .replace(/#\[[^\]]*\]/g, "")
    .split(",")
    .map((one) => one.trim().split("::").pop() ?? "")
    .filter(Boolean);
  return new Set(names);
};

describe("the shell's commands", () => {
  const names = Object.keys(KNOWN) as Name[];

  it("are the ones the simulated phone answers", async () => {
    const sim = simulate({ pace: 0 });
    const answered = new Set<string>();
    for (const name of names) {
      // Each command is called with empty arguments; an answer or a refusal both prove it exists.
      const asked = sim.bridge(name, {} as never);
      await asked.then(
        () => answered.add(name),
        () => answered.add(name),
      );
    }
    expect([...answered].sort()).toEqual([...names].sort());
  });

  it("are all registered in tauri::generate_handler!", () => {
    const handlers = registered();
    const missing = names
      .filter((name) => !name.startsWith("plugin:"))
      .filter((name) => !handlers.has(name));
    expect(missing).toEqual([]);
  });
});
