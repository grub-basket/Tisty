import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  callToken: (() => {
    let made = 0;
    return () => `token-${++made}`;
  })(),
}));

import { pluginCall, pluginCancel } from "../api/plugins";
import { BridgeRefusal } from "../plugins/bridge";
import { KEEPS, READS, reads } from "../plugins/methods";

const call = vi.mocked(pluginCall);
const cancel = vi.mocked(pluginCancel);

beforeEach(() => {
  call.mockReset();
  cancel.mockClear();
});

describe("reads", () => {
  it("makes a method of each read and each store call with its permission", () => {
    const methods = reads("kanban-board");
    const all = { ...READS, ...KEEPS };
    expect(Object.keys(methods).sort()).toEqual(Object.keys(all).sort());
    for (const [name, permission] of Object.entries(all)) {
      expect(methods[name].permission).toBe(permission);
    }
  });

  it("asks for store.own on every store call", () => {
    const methods = reads("kanban-board");
    for (const name of ["store.get", "store.set", "store.delete", "store.keys"]) {
      expect(methods[name].permission).toBe("store.own");
    }
  });

  it("asks platform.wsl for the list of WSL distros", () => {
    expect(READS["platform.wsl.list"]).toBe("platform.wsl");
    expect(reads("kanban-board")["platform.wsl.list"].permission).toBe("platform.wsl");
  });

  it("forwards the plugin, the name and the args, and returns the answer", async () => {
    call.mockResolvedValue([{ id: "1" }]);
    const methods = reads("kanban-board");
    const args = { list: "L1" };
    await expect(methods["tasks.list"].run(args)).resolves.toEqual([{ id: "1" }]);
    expect(call).toHaveBeenCalledWith("kanban-board", "tasks.list", args, expect.any(String));
  });

  it.each(["unknown", "denied", "invalid", "busy", "full"])(
    "turns a %s rejection into its refusal",
    async (code) => {
      call.mockRejectedValue(code);
      const error = await reads("p")
        ["docs.read"].run({ id: "x" })
        .catch((e: unknown) => e);
      expect(error).toBeInstanceOf(BridgeRefusal);
      expect((error as BridgeRefusal).code).toBe(code);
    },
  );

  it("forwards a store.set call with its key and value untouched", async () => {
    call.mockResolvedValue(null);
    const args = { key: "board", value: { cols: [1, "two", null], nested: { a: true } } };
    await expect(reads("kanban-board")["store.set"].run(args)).resolves.toBeNull();
    expect(call).toHaveBeenCalledWith("kanban-board", "store.set", args, expect.any(String));
    expect(call.mock.calls[0]?.[2]).toBe(args);
  });

  it("passes a store.get value through, and a store.keys list", async () => {
    call.mockResolvedValueOnce({ cols: 3 }).mockResolvedValueOnce(["board"]);
    const methods = reads("kanban-board");
    await expect(methods["store.get"].run({ key: "board" })).resolves.toEqual({ cols: 3 });
    await expect(methods["store.keys"].run({})).resolves.toEqual(["board"]);
  });

  it("tells a full store apart from a failure of the plugin", async () => {
    call.mockRejectedValue("full");
    const error = await reads("p")
      ["store.set"].run({ key: "k", value: 1 })
      .catch((e: unknown) => e);
    expect((error as BridgeRefusal).code).toBe("full");
  });

  it("turns a call Rust stopped into a timeout, never a failure", async () => {
    call.mockRejectedValue("cancelled");
    const error = await reads("p")
      ["docs.list"].run({})
      .catch((e: unknown) => e);
    expect((error as BridgeRefusal).code).toBe("timeout");
  });

  it("gives each call its own token", async () => {
    call.mockResolvedValue([]);
    const methods = reads("p");
    await methods["docs.list"].run({});
    await methods["docs.list"].run({});
    const tokens = call.mock.calls.map((one) => one[3]);
    expect(new Set(tokens).size).toBe(2);
  });

  it("stops the call in Rust, by its own token, once its signal aborts", async () => {
    let answer: (value: unknown) => void = () => {};
    call.mockImplementation(() => new Promise((done) => (answer = done)));
    const halt = new AbortController();
    const running = reads("kanban-board")["docs.list"].run({}, halt.signal);
    halt.abort();
    answer([]);
    await running;
    const token = call.mock.calls[0]?.[3];
    expect(cancel).toHaveBeenCalledTimes(1);
    expect(cancel).toHaveBeenCalledWith("kanban-board", token);
  });

  it("does not stop a call that ended before its signal aborts", async () => {
    call.mockResolvedValue([]);
    const halt = new AbortController();
    await reads("p")["docs.list"].run({}, halt.signal);
    halt.abort();
    expect(cancel).not.toHaveBeenCalled();
  });

  it.each([["boom"], [new Error("denied")], [null], [42]])(
    "turns anything else (%s) into a failure",
    async (rejected) => {
      call.mockRejectedValue(rejected);
      const error = await reads("p")
        ["tasks.get"].run({ id: "x" })
        .catch((e: unknown) => e);
      expect(error).toBeInstanceOf(BridgeRefusal);
      expect((error as BridgeRefusal).code).toBe("failed");
    },
  );
});
