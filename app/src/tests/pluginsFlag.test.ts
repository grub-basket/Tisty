import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { adopt } from "../locales";

const loaded = async (plugins: boolean) => {
  vi.resetModules();
  vi.doMock("../featureFlags", () => ({
    PICK_UP_AND_RELAY: false,
    PHONE_JOINING: false,
    PLUGINS: plugins,
  }));
  const pages = await import("../settingsPages");
  const rows = await import("../settingsRows");
  return { ...pages, ...rows };
};

beforeEach(() => adopt("en"));

afterEach(() => vi.doUnmock("../featureFlags"));

describe("the plugins page behind its flag", () => {
  it("is out of the tabs, the groups and the searches while the flag is off", async () => {
    const { TABS, GROUPS, shown, found, offered } = await loaded(false);

    expect(shown("plugins")).toBe(false);
    expect(offered("pluginsCommunity")).toBe(false);
    expect(offered("pluginsInstalled")).toBe(false);
    expect(TABS).not.toContain("plugins");
    expect(GROUPS.flatMap((one) => one.pages)).not.toContain("plugins");
    expect(found("community").map((one) => one.id)).not.toContain("pluginsCommunity");
    expect(found("install from a folder")).toEqual([]);
  });

  it("is in the tabs, the groups and the searches once the flag is on", async () => {
    const { TABS, GROUPS, shown, found } = await loaded(true);

    expect(shown("plugins")).toBe(true);
    expect(TABS).toContain("plugins");
    expect(GROUPS.find((one) => one.pages.includes("plugins"))?.label).toBe("tabData");
    expect(found("community").map((one) => one.id)).toContain("pluginsCommunity");
    expect(found("install from a folder").map((one) => one.id)).toContain("pluginsInstalled");
  });

  it("leaves every other page where it was", async () => {
    const off = await loaded(false);
    const on = await loaded(true);

    expect(on.TABS.filter((one) => one !== "plugins")).toEqual(off.TABS);
    expect(on.GROUPS.flatMap((one) => one.pages).filter((one) => one !== "plugins")).toEqual(
      off.GROUPS.flatMap((one) => one.pages),
    );
  });
});
