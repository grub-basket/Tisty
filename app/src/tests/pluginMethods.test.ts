import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/plugins", () => ({ pluginCall: vi.fn() }));

import { pluginCall } from "../api/plugins";
import { BridgeRefusal } from "../plugins/bridge";
import { READS, reads } from "../plugins/methods";

const call = vi.mocked(pluginCall);

beforeEach(() => {
  call.mockReset();
});

describe("reads", () => {
  it("makes a method of each read with its permission", () => {
    const methods = reads("kanban-board");
    expect(Object.keys(methods).sort()).toEqual(Object.keys(READS).sort());
    for (const [name, permission] of Object.entries(READS)) {
      expect(methods[name].permission).toBe(permission);
    }
  });

  it("forwards the plugin, the name and the args, and returns the answer", async () => {
    call.mockResolvedValue([{ id: "1" }]);
    const methods = reads("kanban-board");
    const args = { list: "L1" };
    await expect(methods["tasks.list"].run(args)).resolves.toEqual([{ id: "1" }]);
    expect(call).toHaveBeenCalledWith("kanban-board", "tasks.list", args);
  });

  it.each(["unknown", "denied", "invalid"])(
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
