import { describe, expect, it } from "vitest";
import { BRINGING, SCAN, SCAN_ASK } from "../bridge";
import { simulate } from "../simulated";

describe("the simulated phone", () => {
  it("completes without a network and counts what waits", async () => {
    const sim = simulate({ offline: true, pace: 0 });
    const done = await sim.bridge("phone_complete", { id: "t3" });
    expect(done.status).toBe("done");
    expect(sim.tasks.get("t3")?.status).toBe("done");
    expect(sim.waiting()).toBe(1);
    expect((await sim.bridge("phone_standing", {})).tasks).toBe(sim.tasks.size);
  });

  it("reopens a task it completed", async () => {
    const sim = simulate({ pace: 0 });
    await sim.bridge("phone_complete", { id: "t3" });
    const back = await sim.bridge("phone_reopen", { id: "t3" });
    expect(back.status).toBe("open");
    expect(sim.tasks.get("t3")?.status).toBe("open");
  });

  it("refuses a round without a network and keeps what waits", async () => {
    const sim = simulate({ offline: true, pace: 0 });
    await sim.bridge("phone_complete", { id: "t3" });
    await expect(sim.bridge("phone_round", {})).rejects.toMatchObject({ code: "cloudNotNow" });
    expect(sim.waiting()).toBe(1);
  });

  it("carries what waits once the network is back", async () => {
    const sim = simulate({ offline: true, pace: 0 });
    await sim.bridge("phone_complete", { id: "t3" });
    sim.offline(false);
    const settled = await sim.bridge("phone_round", {});
    expect(settled.carried).toBe("sent");
    expect(sim.waiting()).toBe(0);
    expect((await sim.bridge("phone_round", {})).carried).toBe("same");
  });

  it("keeps an attachment here once it is brought", async () => {
    const sim = simulate({ pace: 0 });
    const reference = "attachments/muro-de-la-ducha.jpg";
    const kept = await sim.bridge("phone_bring", { reference });

    expect(kept.here).toBe(true);
    const doc = await sim.bridge("phone_doc", { id: "d1" });
    expect(doc.attachments.find((one) => one.reference === reference)?.here).toBe(true);
  });

  it("says how far a bring got four times, ending at the whole size", async () => {
    const sim = simulate({ pace: 0 });
    const reference = "attachments/muro-de-la-ducha.jpg";
    const heard: { got: number; of?: number | null }[] = [];
    const listen = (event: Event) => heard.push((event as CustomEvent).detail);
    window.addEventListener(BRINGING, listen);
    await sim.bridge("phone_bring", { reference });
    window.removeEventListener(BRINGING, listen);

    expect(heard.map((one) => one.got)).toEqual([600_000, 1_200_000, 1_800_000, 2_400_000]);
    expect(heard.every((one) => one.of === 2_400_000)).toBe(true);
  });

  it("gives the bytes of a picture that is here and refuses one that is away", async () => {
    const sim = simulate({ pace: 0 });
    const reference = "attachments/muro-de-la-ducha.jpg";
    await expect(sim.bridge("phone_picture", { reference })).rejects.toMatchObject({
      code: "heldAway",
    });

    await sim.bridge("phone_bring", { reference });
    const bytes = await sim.bridge("phone_picture", { reference });

    expect(bytes.byteLength).toBeGreaterThan(0);
    expect(new Uint8Array(bytes)[0]).toBe(0x89);
  });

  it("does not bring an attachment without a network", async () => {
    const sim = simulate({ offline: true, pace: 0 });
    await expect(
      sim.bridge("phone_bring", { reference: "attachments/muro-de-la-ducha.jpg" }),
    ).rejects.toMatchObject({ code: "cloudNotNow" });
  });

  it("refuses the round with syncNeeds when the desktop is newer", async () => {
    const sim = simulate({ needs: "1.60.0", pace: 0 });
    await expect(sim.bridge("phone_round", {})).rejects.toMatchObject({
      code: "syncNeeds",
      name: "1.60.0",
    });
  });

  it("reads a join code only with its prefix", async () => {
    const sim = simulate({ joined: false, pace: 0 });
    await expect(sim.bridge("phone_scan", { said: "hello" })).rejects.toMatchObject({
      code: "joinUnreadable",
    });
    const scanned = await sim.bridge("phone_scan", { said: "TISTYJOIN1.abc" });
    expect(scanned.provider).toBe("webdav");
  });

  it("refuses an empty password and offline joins", async () => {
    const sim = simulate({ joined: false, pace: 0 });
    await expect(sim.bridge("phone_join", { password: "" })).rejects.toMatchObject({
      code: "joinWrongPassword",
    });
    sim.offline(true);
    await expect(sim.bridge("phone_join", { password: "x" })).rejects.toMatchObject({
      code: "cloudNotNow",
    });
  });

  it("joins on the third ask and then stands with a cloud", async () => {
    const sim = simulate({ joined: false, pace: 0 });
    expect((await sim.bridge("phone_standing", {})).cloud).toBeNull();
    await sim.bridge("phone_join", { password: "secret" });
    expect(await sim.bridge("phone_joined", {})).toBe(false);
    expect(await sim.bridge("phone_joined", {})).toBe(false);
    expect(await sim.bridge("phone_joined", {})).toBe(true);
    expect((await sim.bridge("phone_standing", {})).cloud).toBeTruthy();
  });

  it("books reminders for the open tasks and answers the camera", async () => {
    const sim = simulate({ pace: 0 });
    const open = [...sim.tasks.values()].filter((one) => one.status === "open").length;
    expect(await sim.bridge("reminders_book", {})).toBe(open);
    expect(await sim.bridge(SCAN_ASK, {})).toEqual({ camera: "granted" });
    expect((await sim.bridge(SCAN, { formats: ["QR_CODE"], windowed: false })).content).toMatch(
      /^TISTYJOIN1\./,
    );
  });
});
