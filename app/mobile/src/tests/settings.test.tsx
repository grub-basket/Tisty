import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "../App";
import { type Standing, use } from "../bridge";
import { lookOf } from "../screens/Settings";
import { simulate } from "../simulated";
import { t } from "../words";

describe("Settings", () => {
  it("asks to update when the desktop is newer, without an error", async () => {
    use(simulate({ needs: "1.60.0", pace: 0 }).bridge);
    const user = userEvent.setup();
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("keeping") }));

    expect(await screen.findByText(t("mobileUpdateTitle", "1.60.0"))).toBeTruthy();
    expect(screen.getByRole("alert")).toBeTruthy();
    expect(screen.getByText(t("mobileVersionNewer", "1.59.0"))).toBeTruthy();
    expect(screen.queryByText(/No se pudo/)).toBeNull();
    expect((screen.getByRole("button", { name: t("syncNow") }) as HTMLButtonElement).disabled).toBe(
      true,
    );
  });

  it("can sync when all is well", async () => {
    use(simulate({ pace: 0 }).bridge);
    const user = userEvent.setup();
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("keeping") }));

    expect(await screen.findByText(t("mobileSynced"))).toBeTruthy();
    expect((screen.getByRole("button", { name: t("syncNow") }) as HTMLButtonElement).disabled).toBe(
      false,
    );
  });
});

describe("lookOf", () => {
  const standing: Standing = {
    device: "Pixel 8",
    docs: 1,
    docs_bytes: 1,
    kept: 0,
    kept_bytes: 0,
    reminders: "allowed",
    version: "1.59.0",
    waiting: 0,
    synced_at: "2026-06-15T10:30:00Z",
  };
  const calm = { offline: false, syncing: false, synced: null };

  it("says it is synced with the time of the last round", () => {
    expect(lookOf(standing, calm)).toEqual({
      title: t("mobileSynced"),
      line: t("syncResultAt", "10:30"),
      tone: "",
    });
  });

  it("says nothing new after a round that carried nothing", () => {
    expect(lookOf(standing, { ...calm, synced: "nothing" }).line).toBe(
      t("mobileSyncedNothing", "10:30"),
    );
  });

  it("says never synced without a time", () => {
    expect(lookOf({ ...standing, synced_at: null }, calm).line).toBe(t("mobileNeverSynced"));
  });

  it("puts busy first, then needs, then offline", () => {
    const needy = { ...standing, needs: "1.60.0" };
    expect(lookOf(needy, { offline: true, syncing: true, synced: null }).tone).toBe("busy");
    expect(lookOf(needy, { offline: true, syncing: false, synced: null })).toMatchObject({
      title: t("mobileUnsynced"),
      tone: "warn",
    });
    expect(lookOf(standing, { ...calm, offline: true })).toMatchObject({
      title: t("footOffline"),
      tone: "warn",
    });
  });
});
