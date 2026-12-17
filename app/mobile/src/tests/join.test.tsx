import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "../App";
import { type Admission, type Bridge, use } from "../bridge";
import { simulate } from "../simulated";
import { t } from "../words";

describe("Join", () => {
  it("offers to authorize this device when it has no cloud", async () => {
    use(simulate({ joined: false, pace: 0 }).bridge);
    render(<App />);

    expect(await screen.findByRole("button", { name: t("admitAsk") })).toBeTruthy();
    expect(screen.getByRole("heading", { name: t("mobileJoinTitle") })).toBeTruthy();
  });

  it("goes through scanning and waiting to authorized", async () => {
    use(simulate({ joined: false, pace: 0 }).bridge);
    const user = userEvent.setup();
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("admitAsk") }));

    expect(await screen.findByRole("heading", { name: t("mobileInTitle") })).toBeTruthy();
    expect(screen.getByText(t("mobileSeeTasks"))).toBeTruthy();
  });

  it("goes back to the start on Cancel and ignores a late answer", async () => {
    const sim = simulate({ joined: false, pace: 0 });
    let admit: (one: Admission) => void = () => {};
    const gate = new Promise<Admission>((done) => {
      admit = done;
    });
    const bridge = ((name, args) =>
      name === "phone_join_wait" ? gate : sim.bridge(name, args)) as Bridge;
    use(bridge);
    const user = userEvent.setup();
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("admitAsk") }));
    expect(await screen.findByRole("heading", { name: t("mobileWaitTitle") })).toBeTruthy();
    await user.click(screen.getByRole("button", { name: t("cancel") }));
    expect(await screen.findByRole("button", { name: t("admitAsk") })).toBeTruthy();

    await act(async () => {
      admit("in");
      await new Promise((done) => setTimeout(done, 20));
    });

    await waitFor(() => expect(screen.getByRole("button", { name: t("admitAsk") })).toBeTruthy());
    expect(screen.queryByRole("heading", { name: t("mobileInTitle") })).toBeNull();
  });

  it("keeps waiting while the desktop has not answered and then reaches authorized", async () => {
    const sim = simulate({ joined: false, pace: 0 });
    let asked = 0;
    const bridge = ((name, args) => {
      if (name === "phone_join_wait") {
        asked += 1;
        if (asked === 1) return Promise.resolve("waiting" as Admission);
      }
      return sim.bridge(name, args);
    }) as Bridge;
    use(bridge);
    const user = userEvent.setup();
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("admitAsk") }));
    expect(await screen.findByRole("heading", { name: t("mobileWaitTitle") })).toBeTruthy();

    // The screen asks again after a pause of 1.5 s.
    expect(
      await screen.findByRole("heading", { name: t("mobileInTitle") }, { timeout: 8000 }),
    ).toBeTruthy();
    expect(asked).toBe(2);
  });

  it("goes back to the start on Cancel while waiting", async () => {
    const sim = simulate({ joined: false, pace: 0 });
    const bridge = ((name, args) => {
      return name === "phone_join_wait"
        ? Promise.resolve("waiting" as Admission)
        : sim.bridge(name, args);
    }) as Bridge;
    use(bridge);
    const user = userEvent.setup();
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("admitAsk") }));
    expect(await screen.findByRole("heading", { name: t("mobileWaitTitle") })).toBeTruthy();
    await user.click(screen.getByRole("button", { name: t("cancel") }));
    expect(await screen.findByRole("button", { name: t("admitAsk") })).toBeTruthy();

    await act(async () => {
      await new Promise((done) => setTimeout(done, 1900));
    });

    expect(screen.getByRole("button", { name: t("admitAsk") })).toBeTruthy();
    expect(screen.queryByRole("heading", { name: t("mobileWaitTitle") })).toBeNull();
  });

  it("does not ask the desktop again after Cancel", async () => {
    const sim = simulate({ joined: false, pace: 0 });
    let asked = 0;
    const bridge = ((name, args) => {
      if (name === "phone_join_wait") {
        asked += 1;
        return Promise.resolve("waiting" as Admission);
      }
      return sim.bridge(name, args);
    }) as Bridge;
    use(bridge);
    const user = userEvent.setup();
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("admitAsk") }));
    expect(await screen.findByRole("heading", { name: t("mobileWaitTitle") })).toBeTruthy();
    await user.click(screen.getByRole("button", { name: t("cancel") }));
    expect(await screen.findByRole("button", { name: t("admitAsk") })).toBeTruthy();
    const before = asked;

    await act(async () => {
      await new Promise((done) => setTimeout(done, 1900));
    });

    expect(asked).toBe(before);
  });
});
