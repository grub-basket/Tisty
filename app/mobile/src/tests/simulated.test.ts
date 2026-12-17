import { describe, expect, it, vi } from "vitest";
import type { Progress } from "../bridge";
import { simulate } from "../simulated";

describe("the simulated phone", () => {
  it("completes without a network, writes and counts what waits", async () => {
    const sim = simulate({ offline: true, pace: 0 });
    const done = await sim.bridge("phone_complete", { id: "t3" });
    expect(done.status).toBe("done");
    expect(sim.tasks.get("t3")?.status).toBe("done");
    expect(sim.waiting()).toBe(1);
    expect((await sim.bridge("phone_standing", {})).waiting).toBe(1);
  });

  it("refuses a round without a network and keeps what waits", async () => {
    const sim = simulate({ offline: true, pace: 0 });
    await sim.bridge("phone_complete", { id: "t3" });
    await expect(sim.bridge("phone_round", {})).rejects.toMatchObject({ code: "offline" });
    expect(sim.waiting()).toBe(1);
  });

  it("carries what waits once the network is back", async () => {
    const sim = simulate({ offline: true, pace: 0 });
    await sim.bridge("phone_complete", { id: "t3" });
    sim.offline(false);
    const settled = await sim.bridge("phone_round", {});
    expect(settled.carried).toBe("sent");
    expect(sim.waiting()).toBe(0);
    expect((await sim.bridge("phone_round", {})).carried).toBe("none");
  });

  it("reports progress when it brings an attachment and keeps it here", async () => {
    const sim = simulate({ pace: 0 });
    const reference = "attachments/muro-de-la-ducha.jpg";
    const seen: Progress[] = [];
    const kept = await sim.bridge("phone_bring", { reference, progress: (at) => seen.push(at) });

    expect(kept.here).toBe(true);
    expect(seen.length).toBeGreaterThan(1);
    expect(seen[seen.length - 1]).toEqual({ got: kept.bytes, of: kept.bytes });
    expect(seen.map((one) => one.got)).toEqual(
      [...seen.map((one) => one.got)].sort((a, b) => a - b),
    );
    const doc = await sim.bridge("phone_doc", { id: "d1" });
    expect(doc.attachments.find((one) => one.reference === reference)?.here).toBe(true);
  });

  it("does not bring an attachment without a network", async () => {
    const sim = simulate({ offline: true, pace: 0 });
    const progress = vi.fn();
    await expect(
      sim.bridge("phone_bring", { reference: "attachments/muro-de-la-ducha.jpg", progress }),
    ).rejects.toMatchObject({ code: "offline" });
    expect(progress).not.toHaveBeenCalled();
  });

  it("refuses the round with needs when the desktop is newer", async () => {
    const sim = simulate({ needs: "1.60.0", pace: 0 });
    await expect(sim.bridge("phone_round", {})).rejects.toMatchObject({
      code: "needs",
      name: "1.60.0",
    });
    expect((await sim.bridge("phone_standing", {})).needs).toBe("1.60.0");
  });
});
