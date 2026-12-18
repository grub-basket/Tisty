import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { adopt, t } from "../locales";
import { found, offered } from "../settingsRows";
import Agents from "../ui/Agents";
import { IDLE } from "../ui/working";
import { knownFor } from "./knownFor";

vi.mock("../officialPlugins", () => ({ BRAINSTY_PLUGIN: true, AGENTS_PLUGIN: false }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

beforeEach(() => adopt("en"));

const shown = (sent?: "folder") =>
  render(
    <Agents
      busy={IDLE}
      quietly={() => {}}
      tell={() => {}}
      fail={() => {}}
      known={knownFor()}
      sent={sent}
    />,
  );

describe("with the Agents plugin off", () => {
  it("never finds the folder rows in a search", () => {
    for (const asked of [t("skillUseSetting"), t("agentsTabFolder")]) {
      const ids = found(asked).map((hit) => hit.id);
      expect(ids).not.toContain("agentsFolder");
      expect(ids).not.toContain("measure");
    }
  });

  it("does not offer the folder rows but still offers the others", () => {
    expect(offered("agentsFolder")).toBe(false);
    expect(offered("measure")).toBe(false);
    expect(offered("door")).toBe(true);
  });

  it("draws no folder tab and keeps the rest", () => {
    shown();
    expect(screen.queryByRole("tab", { name: t("agentsTabFolder") })).toBeNull();
    for (const key of [
      "agentsTabDoor",
      "agentsTabWired",
      "agentsTabCredit",
      "agentsTabCan",
    ] as const)
      expect(screen.getByRole("tab", { name: t(key) })).toBeTruthy();
  });

  it("falls back to the default shelf when sent to the folder one", () => {
    shown("folder");
    expect(
      screen.getByRole("tab", { name: t("agentsTabDoor") }).getAttribute("aria-selected"),
    ).toBe("true");
    expect(screen.getByRole("tabpanel")).toBeTruthy();
  });
});
