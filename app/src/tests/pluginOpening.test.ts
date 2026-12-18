import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/plugins", () => ({ pluginCall: vi.fn() }));

import type { OpenAsked } from "tisty-api";
import { pluginCall } from "../api/plugins";
import { BridgeRefusal } from "../plugins/bridge";
import { askedOf, type Found, OPEN_METHOD, opens, setOpener } from "../plugins/opening";

const call = vi.mocked(pluginCall);
const opened = vi.fn();
// The window knows a doc by its id or by its file, and reads it in Rust by its id.
const FILES: Record<string, string> = { "dev_a-12": "d1" };
const opener = vi.fn((asked: OpenAsked): Found | undefined => {
  if (asked.task !== undefined)
    return { read: ["tasks.get", asked.task], open: () => opened(asked) };
  const id = FILES[asked.doc] ?? asked.doc;
  return id === "unknown" ? undefined : { read: ["docs.read", id], open: () => opened(asked) };
});

beforeEach(() => {
  call.mockReset().mockResolvedValue({});
  opened.mockReset();
  opener.mockClear();
  setOpener(opener);
});

afterEach(() => setOpener(null));

describe("askedOf", () => {
  it("accepts exactly a task or a doc id", () => {
    expect(askedOf({ task: "t1" })).toEqual({ task: "t1" });
    expect(askedOf({ doc: "d1" })).toEqual({ doc: "d1" });
    expect(askedOf({ task: "a".repeat(200) })).toEqual({ task: "a".repeat(200) });
  });

  it("refuses anything else", () => {
    for (const bad of [
      undefined,
      null,
      "t1",
      7,
      [],
      ["t1"],
      {},
      { task: "" },
      { doc: "" },
      { task: 1 },
      { doc: null },
      { task: "a".repeat(201) },
      { task: "t", doc: "d" },
      { task: "t", extra: 1 },
      { id: "t" },
      { task: "t", doc: undefined, other: undefined },
    ]) {
      expect(askedOf(bad), JSON.stringify(bad)).toBeUndefined();
    }
  });
});

describe("opens", () => {
  const run = (allowed: () => boolean, args: unknown) => {
    const method = opens("my-plugin", allowed)[OPEN_METHOD];
    return method.run(args);
  };

  it("is guarded by the ui.open permission", () => {
    expect(opens("p", () => true)[OPEN_METHOD].permission).toBe("ui.open");
  });

  it("refuses bad arguments as invalid", async () => {
    const refused = (await run(() => true, { task: 1 }).catch((e) => e)) as BridgeRefusal;
    expect(refused).toBeInstanceOf(BridgeRefusal);
    expect(refused.code).toBe("invalid");
    expect(opened).not.toHaveBeenCalled();
    expect(call).not.toHaveBeenCalled();
  });

  it("answers null and opens a task the plugin can read", async () => {
    await expect(run(() => true, { task: "t1" })).resolves.toBeNull();
    expect(call).toHaveBeenCalledWith("my-plugin", "tasks.get", { id: "t1" });
    expect(opened).toHaveBeenCalledWith({ task: "t1" });
  });

  it("opens a doc through docs.read", async () => {
    await expect(run(() => true, { doc: "d1" })).resolves.toBeNull();
    expect(call).toHaveBeenCalledWith("my-plugin", "docs.read", { id: "d1" });
    expect(opened).toHaveBeenCalledWith({ doc: "d1" });
  });

  it("answers null without opening when it cannot be read", async () => {
    call.mockRejectedValue(new Error("denied"));
    await expect(run(() => true, { task: "t1" })).resolves.toBeNull();
    expect(opened).not.toHaveBeenCalled();
  });

  it("does not even read when not allowed beforehand", async () => {
    await expect(run(() => false, { task: "t1" })).resolves.toBeNull();
    expect(call).not.toHaveBeenCalled();
    expect(opened).not.toHaveBeenCalled();
  });

  it("does not open when it stops being allowed while reading", async () => {
    let on = true;
    call.mockImplementation(async () => {
      on = false;
      return {};
    });
    await expect(run(() => on, { task: "t1" })).resolves.toBeNull();
    expect(call).toHaveBeenCalledTimes(1);
    expect(opened).not.toHaveBeenCalled();
  });

  it("answers the same for a missing and a present id", async () => {
    const present = await run(() => true, { doc: "here" });
    call.mockRejectedValue(new Error("not found"));
    const missing = await run(() => true, { doc: "gone" });
    expect(missing).toStrictEqual(present);
  });

  it("copes with no opener set", async () => {
    setOpener(null);
    await expect(run(() => true, { task: "t1" })).resolves.toBeNull();
    expect(call).not.toHaveBeenCalled();
  });

  it("opens a doc named by the file its links give, read in Rust by its id", async () => {
    await expect(run(() => true, { doc: "dev_a-12" })).resolves.toBeNull();
    expect(call).toHaveBeenCalledWith("my-plugin", "docs.read", { id: "d1" });
    expect(opened).toHaveBeenCalledWith({ doc: "dev_a-12" });
  });

  it("answers null without reading what the window does not know", async () => {
    await expect(run(() => true, { doc: "unknown" })).resolves.toBeNull();
    expect(call).not.toHaveBeenCalled();
    expect(opened).not.toHaveBeenCalled();
  });

  it("does not look anything up when not allowed", async () => {
    await run(() => false, { doc: "d1" });
    expect(opener).not.toHaveBeenCalled();
  });
});
