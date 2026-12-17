import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "../App";
import { type Bridge, type Reminding, type Standing, use } from "../bridge";
import { lookOf } from "../screens/Settings";
import { simulate } from "../simulated";
import { t } from "../words";

const opened = async (bridge: Bridge) => {
  use(bridge);
  const user = userEvent.setup();
  render(<App />);
  await user.click(await screen.findByRole("button", { name: t("keeping") }));
  return user;
};

const remindingWith = (first: Reminding, then: Reminding) => {
  const sim = simulate({ pace: 0 });
  const asked: string[] = [];
  const bridge = ((name, args) => {
    if (name === "reminders_standing") return Promise.resolve(first);
    if (name === "reminders_ask") {
      asked.push(name);
      return Promise.resolve(then);
    }
    return sim.bridge(name, args);
  }) as Bridge;
  return { bridge, asked };
};

describe("Settings", () => {
  it("asks to update when the desktop is newer, without an error", async () => {
    await opened(simulate({ needs: "1.60.0", pace: 0 }).bridge);

    expect(await screen.findByText(t("mobileUpdateTitle", "1.60.0"))).toBeTruthy();
    expect(screen.getByRole("alert")).toBeTruthy();
    expect(await screen.findByText(t("mobileVersionNewer", "simulated"))).toBeTruthy();
    expect(screen.queryByText(/No se pudo/)).toBeNull();
    expect((screen.getByRole("button", { name: t("syncNow") }) as HTMLButtonElement).disabled).toBe(
      true,
    );
  });

  it("can sync when all is well", async () => {
    await opened(simulate({ pace: 0 }).bridge);

    expect(await screen.findByText(t("mobileSynced"))).toBeTruthy();
    expect((screen.getByRole("button", { name: t("syncNow") }) as HTMLButtonElement).disabled).toBe(
      false,
    );
  });

  it("shows the cloud, the count of documents and the version", async () => {
    await opened(simulate({ pace: 0 }).bridge);

    expect(await screen.findByText("mario@dav.example")).toBeTruthy();
    expect(screen.getByText(t("mobileCloud"))).toBeTruthy();
    expect(screen.getByText("5")).toBeTruthy();
    expect(await screen.findByText("simulated")).toBeTruthy();
    expect(screen.queryByText(t("mobileUpdateTitle", "1.60.0"))).toBeNull();
  });

  it("asks for the notifications when they are still undecided", async () => {
    const { bridge, asked } = remindingWith(
      { notifications: "prompt", shows: false, exact: false },
      { notifications: "granted", shows: true, exact: true },
    );
    const user = await opened(bridge);

    await user.click(await screen.findByRole("button", { name: /Recordatorios/ }));

    await waitFor(() => expect(screen.getByText(t("mobileRemindersAllowed"))).toBeTruthy());
    expect(asked).toHaveLength(1);
  });

  it("does not ask again once refused or already shown", async () => {
    const denied = remindingWith(
      { notifications: "denied", shows: false, exact: false },
      { notifications: "granted", shows: true, exact: true },
    );
    await opened(denied.bridge);
    expect(await screen.findByText(t("mobileRemindersDenied"))).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Recordatorios/ })).toBeNull();
    expect(denied.asked).toHaveLength(0);
  });

  it("does not ask when the reminders already show", async () => {
    const shown = remindingWith(
      { notifications: "granted", shows: true, exact: true },
      { notifications: "denied", shows: false, exact: false },
    );
    await opened(shown.bridge);
    expect(await screen.findByText(t("mobileRemindersAllowed"))).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Recordatorios/ })).toBeNull();
    expect(shown.asked).toHaveLength(0);
  });

  it("keeps the row when asking fails", async () => {
    const sim = simulate({ pace: 0 });
    const bridge = ((name, args) => {
      if (name === "reminders_standing")
        return Promise.resolve({ notifications: "prompt", shows: false, exact: false });
      if (name === "reminders_ask") return Promise.reject({ code: "nope" });
      return sim.bridge(name, args);
    }) as Bridge;
    const user = await opened(bridge);

    await user.click(await screen.findByRole("button", { name: /Recordatorios/ }));

    expect(screen.getByText(t("mobileRemindersAsked"))).toBeTruthy();
  });

  it("leaves out the reminders row when the shell has none", async () => {
    const sim = simulate({ pace: 0 });
    const bridge = ((name, args) =>
      name === "reminders_standing"
        ? Promise.reject({ code: "unknown" })
        : sim.bridge(name, args)) as Bridge;
    await opened(bridge);

    await screen.findByText("simulated");
    expect(screen.queryByText(t("mobileReminders"))).toBeNull();
  });
});

describe("lookOf", () => {
  const standing: Standing = {
    device: "Pixel 8",
    cloud: "mario@dav.example",
    synced_at: "2026-06-15T10:30:00Z",
    tasks: 3,
    docs: 1,
  };
  const calm = { offline: false, syncing: false, synced: null, needs: null };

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
    expect(lookOf(standing, { ...calm, offline: true, syncing: true, needs: "1.60.0" }).tone).toBe(
      "busy",
    );
    expect(lookOf(standing, { ...calm, offline: true, needs: "1.60.0" })).toMatchObject({
      title: t("mobileUnsynced"),
      tone: "warn",
    });
    expect(lookOf(standing, { ...calm, offline: true })).toMatchObject({
      title: t("footOffline"),
      tone: "warn",
    });
  });

  it("counts an empty needs as needing an update", () => {
    expect(lookOf(standing, { ...calm, needs: "" }).title).toBe(t("mobileUnsynced"));
  });
});
