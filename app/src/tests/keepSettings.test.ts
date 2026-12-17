import { beforeEach, describe, expect, it, vi } from "vitest";

const ipc = vi.hoisted(() => ({
  kept: {} as unknown,
  heeded: [] as unknown[],
  sent: [] as unknown[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: unknown) => {
    ipc.sent.push({ cmd, args });
    return Promise.resolve(ipc.kept);
  },
}));

vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({
  writeHtml: () => Promise.resolve(),
  writeText: () => Promise.resolve(),
}));

vi.mock("../chime", () => ({ heed: (quiet: unknown) => ipc.heeded.push(quiet) }));

import { keepSettings, type Settings } from "../core";

beforeEach(() => {
  ipc.heeded.length = 0;
  ipc.sent.length = 0;
});

describe("keeping the settings", () => {
  it("heeds the quiet list that was kept and hands the settings back", async () => {
    ipc.kept = { quiet: ["chime"] };
    const settings = { quiet: ["chime"] } as unknown as Settings;

    expect(await keepSettings(settings)).toEqual({ quiet: ["chime"] });
    expect(ipc.heeded).toEqual([["chime"]]);
    expect(ipc.sent).toEqual([{ cmd: "keep_settings", args: { settings } }]);
  });

  it("heeds an empty list so a chime turned back on rings again", async () => {
    ipc.kept = { quiet: [] };
    await keepSettings({} as Settings);
    expect(ipc.heeded).toEqual([[]]);
  });

  it("leaves the chime as it was when no list comes back", async () => {
    ipc.kept = {};
    await keepSettings({} as Settings);
    ipc.kept = null;
    await keepSettings({} as Settings);
    expect(ipc.heeded).toEqual([]);
  });
});

describe("completing a task", () => {
  it("sends rung only when asked, with the days and the summary", async () => {
    const { complete } = await import("../core");
    ipc.kept = { id: "t1" };

    await complete("t1");
    await complete("t1", ["2026-12-01"], "ok", { rung: true });
    await complete("t1", undefined, undefined, { asking: () => {} });

    const sent = (ipc.sent as { cmd: string; args: Record<string, unknown> }[])
      .filter((one) => one.cmd === "complete")
      .map((one) => one.args);
    expect(sent[0]).not.toHaveProperty("rung");
    expect(sent[1]).toMatchObject({ id: "t1", also: ["2026-12-01"], summary: "ok", rung: true });
    expect(sent[2]).not.toHaveProperty("rung");
  });
});
