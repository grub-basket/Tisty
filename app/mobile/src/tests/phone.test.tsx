import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "../App";
import { type Bridge, type Name, type Settled, use } from "../bridge";
import { simulate } from "../simulated";
import { t } from "../words";

type Hooks = Partial<Record<Name, (args: never) => unknown>>;

const boot = (hooks: Hooks = {}, options: Parameters<typeof simulate>[0] = {}) => {
  const sim = simulate({ pace: 0, ...options });
  const seen: string[] = [];
  const bridge = ((name, args) => {
    seen.push(name);
    const hook = hooks[name as Name];
    return hook ? Promise.resolve(hook(args as never)) : sim.bridge(name, args);
  }) as Bridge;
  use(bridge);
  return { sim, seen, user: userEvent.setup() };
};

const booked = (seen: string[]) => seen.filter((one) => one === "reminders_book").length;

const settled = (one: Partial<Settled>): Settled => ({ carried: "same", ...one });

const inSettings = async (user: ReturnType<typeof userEvent.setup>) => {
  render(<App />);
  await user.click(await screen.findByRole("button", { name: t("keeping") }));
};

describe("the phone around a round", () => {
  it("reads a round refused with syncNeeds as needing an update", async () => {
    const { user } = boot({
      phone_round: () => settled({ refused: { code: "syncNeeds", name: "1.60.0" } }),
    });
    await inSettings(user);

    expect(await screen.findByText(t("mobileUpdateTitle", "1.60.0"))).toBeTruthy();
    expect(screen.queryByText(/No se pudo/)).toBeNull();
  });

  it("reads a thrown syncNeeds the same way", async () => {
    const { user } = boot({}, { needs: "1.61.0" });
    await inSettings(user);

    expect(await screen.findByText(t("mobileUpdateTitle", "1.61.0"))).toBeTruthy();
  });

  it("goes offline when the round was deferred for no network", async () => {
    boot({ phone_round: () => settled({ deferred: { reason: "offline" } }) });
    render(<App />);

    expect(await screen.findByText(t("mobileOfflineNote"))).toBeTruthy();
  });

  it("goes offline when the cloud cannot be reached right now", async () => {
    boot({ phone_round: () => settled({ refused: { code: "cloudNotNow" } }) });
    render(<App />);

    expect(await screen.findByText(t("mobileOfflineNote"))).toBeTruthy();
  });

  it("goes offline when the round throws cloudNotNow", async () => {
    boot({}, { offline: true });
    render(<App />);

    expect(await screen.findByText(t("mobileOfflineNote"))).toBeTruthy();
  });

  it("shows another refusal as trouble, not as offline or needs", async () => {
    const { user } = boot({ phone_round: () => settled({ refused: { code: "boom", name: "x" } }) });
    await inSettings(user);

    expect(await screen.findByText(t("mobileFailed"))).toBeTruthy();
    expect(screen.queryByText(t("mobileUpdateTitle", ""))).toBeNull();
    expect(screen.queryByText(t("mobileOfflineNote"))).toBeNull();
  });
});

describe("booking reminders", () => {
  it("books after a round", async () => {
    const { seen } = boot();
    render(<App />);

    await waitFor(() => expect(booked(seen)).toBe(1));
  });

  it("books right after a write", async () => {
    const { seen, user } = boot();
    render(<App />);
    await waitFor(() => expect(booked(seen)).toBe(1));
    const before = booked(seen);

    await user.click(
      await screen.findByRole("button", {
        name: t("mobileCheckDone", "Mandar el informe semanal"),
      }),
    );

    await waitFor(() => expect(booked(seen)).toBeGreaterThan(before));
  });

  it("books after the round that follows a write", async () => {
    const { seen, user } = boot();
    render(<App />);
    await waitFor(() => expect(booked(seen)).toBe(1));
    await user.click(
      await screen.findByRole("button", {
        name: t("mobileCheckDone", "Mandar el informe semanal"),
      }),
    );

    await waitFor(() => expect(seen.filter((one) => one === "phone_round").length).toBe(2), {
      timeout: 5000,
    });
    await waitFor(() => expect(booked(seen)).toBeGreaterThanOrEqual(3));
  });

  it("goes on when booking fails", async () => {
    const { sim, seen, user } = boot({ reminders_book: () => Promise.reject({ code: "nope" }) });
    render(<App />);

    await waitFor(() => expect(booked(seen)).toBe(1));
    await user.click(
      await screen.findByRole("button", {
        name: t("mobileCheckDone", "Mandar el informe semanal"),
      }),
    );

    expect(
      await screen.findByRole("button", {
        name: t("mobileCheckOpen", "Mandar el informe semanal"),
      }),
    ).toBeTruthy();
    expect(sim.tasks.get("t4")?.status).toBe("done");
    expect(screen.queryByText(/No se pudo/)).toBeNull();
    await user.click(screen.getByRole("button", { name: t("keeping") }));
    expect(await screen.findByText(t("mobileSynced"))).toBeTruthy();
  });

  it("goes on when booking throws before it answers", async () => {
    boot({
      reminders_book: () => {
        throw new Error("sync throw");
      },
    });
    render(<App />);

    expect(await screen.findByRole("heading", { name: t("todayBand") })).toBeTruthy();
  });
});
