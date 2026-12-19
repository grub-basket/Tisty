import { describe, expect, it, vi } from "vitest";
import type { Bridge } from "../plugins/bridge";
import {
  liveThrough,
  type Parcel,
  type Provider,
  renewThrough,
  SHARE_METHODS,
  type SharePass,
  ShareRefusal,
  sendThrough,
  stopThrough,
} from "../plugins/sharing";

const pass: SharePass = { id: "sender-plugin", hosts: ["a.example.com"] };
const parcel: Parcel = { doc: "a.md", title: "A", text: "hello" };

function providerSaying(reply: unknown, id = "sender-plugin") {
  const call = vi.fn(async (_method: string, _args?: unknown) => reply);
  const bridge: Bridge = { call, stop: vi.fn(), stopped: false, heard: true };
  const provider: Provider = { id, bridge };
  return { provider, call };
}

async function refusalOf(run: Promise<unknown>) {
  try {
    await run;
  } catch (error) {
    expect(error).toBeInstanceOf(ShareRefusal);
    return error as ShareRefusal;
  }
  throw new Error("it was not refused");
}

const calls: [string, (p: Provider, s: SharePass) => Promise<unknown>][] = [
  ["send", (p, s) => sendThrough(p, s, parcel)],
  ["renew", (p, s) => renewThrough(p, s, "s1")],
  ["live", (p, s) => liveThrough(p, s, "s1")],
];

describe("sharing through a plugin provider", () => {
  it("stop reaches a plugin that holds no pass any more", async () => {
    const { provider, call } = providerSaying({});
    await expect(stopThrough(provider, "s1")).resolves.toBeUndefined();
    expect(call).toHaveBeenCalledWith(SHARE_METHODS.stop, { share: "s1" });
  });

  it.each(calls)("%s is denied without calling the bridge when the ids differ", async (_n, run) => {
    const { provider, call } = providerSaying({});
    const refusal = await refusalOf(run(provider, { ...pass, id: "other-plugin" }));
    expect(refusal.code).toBe("denied");
    expect(call).not.toHaveBeenCalled();
  });

  it.each(calls)(
    "%s is denied without calling the bridge when no host is approved",
    async (_n, run) => {
      const { provider, call } = providerSaying({});
      const refusal = await refusalOf(run(provider, { ...pass, hosts: [] }));
      expect(refusal.code).toBe("denied");
      expect(call).not.toHaveBeenCalled();
    },
  );

  it("a good send returns the share id and the link and passes the parcel to the bridge", async () => {
    const { provider, call } = providerSaying({
      share: "s1",
      link: "https://a.example.com/s/s1",
    });
    expect(await sendThrough(provider, pass, parcel)).toEqual({
      share: "s1",
      link: "https://a.example.com/s/s1",
    });
    expect(call).toHaveBeenCalledWith(SHARE_METHODS.send, parcel);
  });

  it("a good renew returns the new link", async () => {
    const { provider, call } = providerSaying({ link: "https://a.example.com/s/s1" });
    expect(await renewThrough(provider, pass, "s1")).toBe("https://a.example.com/s/s1");
    expect(call).toHaveBeenCalledWith(SHARE_METHODS.renew, { share: "s1" });
  });

  it("a good stop resolves and asks the bridge to stop that share", async () => {
    const { provider, call } = providerSaying({});
    await expect(stopThrough(provider, "s1")).resolves.toBeUndefined();
    expect(call).toHaveBeenCalledWith(SHARE_METHODS.stop, { share: "s1" });
  });

  it("a good status returns whether the share is live", async () => {
    expect(await liveThrough(providerSaying({ live: true }).provider, pass, "s1")).toBe(true);
    expect(await liveThrough(providerSaying({ live: false }).provider, pass, "s1")).toBe(false);
  });

  it("a status that does not say live as a boolean is garbled", async () => {
    const refusal = await refusalOf(
      liveThrough(providerSaying({ live: "yes" }).provider, pass, "s1"),
    );
    expect(refusal.code).toBe("garbled");
  });

  it.each([
    ["an unapproved host", "https://evil.example.org/s/s1"],
    ["a lookalike subdomain", "https://a.example.com.evil.org/s/s1"],
    ["a subdomain of the approved host", "https://x.a.example.com/s/s1"],
    ["plain http", "http://a.example.com/s/s1"],
    ["a port", "https://a.example.com:8443/s/s1"],
    ["a user", "https://user@a.example.com/s/s1"],
    ["a user and password", "https://user:pw@a.example.com/s/s1"],
    ["another scheme", "ftp://a.example.com/s/s1"],
    ["not an address", "not a link"],
    ["a link too long", `https://a.example.com/${"x".repeat(2100)}`],
  ])("a link on %s is refused as garbled", async (_why, link) => {
    const sent = await refusalOf(
      sendThrough(providerSaying({ share: "s1", link }).provider, pass, parcel),
    );
    expect(sent.code).toBe("garbled");
    const renewed = await refusalOf(renewThrough(providerSaying({ link }).provider, pass, "s1"));
    expect(renewed.code).toBe("garbled");
  });

  it.each([
    ["a number", 7],
    ["an empty string", ""],
    ["missing", undefined],
    ["too long", "x".repeat(201)],
  ])("a share id that is %s is refused as garbled", async (_why, share) => {
    const reply = { share, link: "https://a.example.com/s/s1" };
    const refusal = await refusalOf(sendThrough(providerSaying(reply).provider, pass, parcel));
    expect(refusal.code).toBe("garbled");
  });

  it("a missing link is refused as garbled", async () => {
    const refusal = await refusalOf(
      sendThrough(providerSaying({ share: "s1" }).provider, pass, parcel),
    );
    expect(refusal.code).toBe("garbled");
  });

  it.each([null, "ok", 3, [], undefined])(
    "a reply that is not an object (%j) is garbled",
    async (reply) => {
      const refusal = await refusalOf(sendThrough(providerSaying(reply).provider, pass, parcel));
      expect(refusal.code).toBe("garbled");
    },
  );

  it.each(["tooBig", "quota", "slow", "full", "off"])(
    "a typed refusal %s passes through with its until",
    async (code) => {
      const refusal = await refusalOf(
        sendThrough(providerSaying({ refused: code, until: 1_800_000_000 }).provider, pass, parcel),
      );
      expect(refusal.code).toBe(code);
      expect(refusal.until).toBe(1_800_000_000);
    },
  );

  it("a typed refusal without a usable until carries none", async () => {
    for (const until of [undefined, "soon", -1, 0, 1.5, Number.NaN, 2 ** 60]) {
      const refusal = await refusalOf(
        stopThrough(providerSaying({ refused: "quota", until }).provider, "s1"),
      );
      expect(refusal.code).toBe("quota");
      expect(refusal.until).toBeUndefined();
    }
  });

  it.each(["boom", "denied", "garbled", "", 5, null])(
    "a refusal the plugin has no right to say (%j) is garbled",
    async (refused) => {
      const refusal = await refusalOf(
        renewThrough(providerSaying({ refused, until: 5 }).provider, pass, "s1"),
      );
      expect(refusal.code).toBe("garbled");
      expect(refusal.until).toBeUndefined();
    },
  );

  it("a refusal beats any link or share the same reply carries", async () => {
    const reply = { refused: "off", share: "s1", link: "https://a.example.com/s/s1" };
    const refusal = await refusalOf(sendThrough(providerSaying(reply).provider, pass, parcel));
    expect(refusal.code).toBe("off");
  });

  it("an error from the bridge itself is not turned into a share", async () => {
    const { provider, call } = providerSaying({});
    call.mockRejectedValueOnce(new Error("bridge down"));
    await expect(sendThrough(provider, pass, parcel)).rejects.toThrow("bridge down");
  });
});
