import { beforeEach, describe, expect, it, vi } from "vitest";
import { walkThrough } from "../apart";

const calls: string[] = [];
const sent: { cmd: string; args: unknown }[] = [];

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: () => Promise.resolve(null),
  save: () => Promise.resolve("D:/backup.zip"),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: unknown) => {
    calls.push(cmd);
    sent.push({ cmd, args });
    return Promise.resolve(cmd === "tidy_merged" ? 3 : true);
  },
}));

beforeEach(() => {
  calls.length = 0;
  sent.length = 0;
});

describe("merging two histories", () => {
  it("tidies what came twice only once the other side has come in", async () => {
    await walkThrough("merge");

    expect(calls).toEqual(["merge_stores", "sync_now", "tidy_merged"]);
  });

  it("pulls after a merge as Tisty's own round, not the person's", async () => {
    await walkThrough("merge");

    expect(sent.find((one) => one.cmd === "sync_now")?.args).toEqual({ way: "pull", by: "tisty" });
  });

  it("tidies nothing when the folder's history is simply taken", async () => {
    await walkThrough("theirs");

    expect(calls).not.toContain("tidy_merged");
  });
});
