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
  class Channel {
    onmessage: ((message: unknown) => void) | undefined;
  }

  beforeEach(() => {
    vi.resetModules();
    invoke.mockReset();
    vi.doMock("@tauri-apps/api/core", () => ({ Channel, invoke }));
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

  it("turns a function argument into a Channel and sends the rest as is", async () => {
    invoke.mockResolvedValue({ carried: "none" });
    const { call } = await import("../bridge");
    const coming = vi.fn();
    await call("phone_round", { coming });

    expect(invoke).toHaveBeenCalledTimes(1);
    const [name, sent] = invoke.mock.calls[0];
    expect(name).toBe("phone_round");
    expect(sent.coming).toBeInstanceOf(Channel);
    expect(sent.coming.onmessage).toBe(coming);

    await call("phone_task", { id: "t1" });
    expect(invoke.mock.calls[1]).toEqual(["phone_task", { id: "t1" }]);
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
