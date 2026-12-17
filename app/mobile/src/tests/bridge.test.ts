import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { refusalOf } from "../bridge";

describe("refusalOf", () => {
  it("reads an object with a code and a name", () => {
    expect(refusalOf({ code: "noSuchTask", name: "t9" })).toEqual({
      code: "noSuchTask",
      name: "t9",
    });
  });

  it("reads an object with a code alone", () => {
    expect(refusalOf({ code: "offline" })).toEqual({ code: "offline", name: undefined });
  });

  it("reads the flat string «code: name»", () => {
    expect(refusalOf("noSuchDoc: d3")).toEqual({ code: "noSuchDoc", name: "d3" });
    expect(refusalOf(new Error("offline: no route"))).toEqual({
      code: "Error",
      name: "offline: no route",
    });
  });

  it("keeps a bare string as the code", () => {
    expect(refusalOf("offline")).toEqual({ code: "offline" });
  });
});

describe("the Tauri bridge", () => {
  const invoke = vi.fn();

  beforeEach(() => {
    vi.resetModules();
    invoke.mockReset();
    vi.doMock("@tauri-apps/api/core", () => ({ invoke }));
    (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {};
  });

  afterEach(() => {
    delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
    vi.doUnmock("@tauri-apps/api/core");
  });

  it("knows it is in the shell", async () => {
    const { inShell } = await import("../bridge");
    expect(inShell()).toBe(true);
    delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
    expect(inShell()).toBe(false);
  });

  it("sends the name and the arguments to invoke as they are", async () => {
    invoke.mockResolvedValue({ carried: "same" });
    const { call } = await import("../bridge");
    await call("phone_round", {});
    await call("phone_task", { id: "t1" });
    await call("phone_step", { id: "t1", step: "s0", done: true });

    expect(invoke.mock.calls).toEqual([
      ["phone_round", {}],
      ["phone_task", { id: "t1" }],
      ["phone_step", { id: "t1", step: "s0", done: true }],
    ]);
  });

  it("throws what the shell refused as a refusal", async () => {
    invoke.mockRejectedValue("offline: sin red");
    const { call } = await import("../bridge");
    await expect(call("phone_standing", {})).rejects.toEqual({
      code: "offline",
      name: "sin red",
    });
  });
});
