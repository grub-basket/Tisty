import { describe, expect, it, vi } from "vitest";
import { callToken } from "../api/plugins";

describe("callToken", () => {
  it("is 32 hex characters, new for each call", () => {
    const made = new Set(Array.from({ length: 50 }, callToken));
    expect(made.size).toBe(50);
    for (const one of made) expect(one).toMatch(/^[0-9a-f]{32}$/);
  });

  it("does not need crypto.randomUUID, which a window outside a secure context lacks", () => {
    const spy = vi.spyOn(crypto, "randomUUID");
    callToken();
    expect(spy).not.toHaveBeenCalled();
    spy.mockRestore();
  });
});
