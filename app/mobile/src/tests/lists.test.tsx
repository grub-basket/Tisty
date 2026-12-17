import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "../App";
import { type Bridge, use } from "../bridge";
import { simulate } from "../simulated";
import { t } from "../words";

describe("Lists", () => {
  it("keeps the first list collapsed when a sync round brings a fresh photo", async () => {
    const sim = simulate({ pace: 0 });
    let photos = 0;
    const bridge = ((name, args) => {
      if (name === "phone_photo") photos += 1;
      return sim.bridge(name, args);
    }) as Bridge;
    use(bridge);
    const user = userEvent.setup();
    render(<App />);
    await user.click(await screen.findByRole("button", { name: t("lists") }));
    const first = await screen.findByRole("button", { name: /^Casa/ });
    await waitFor(() => expect(first.getAttribute("aria-expanded")).toBe("true"));

    await user.click(first);
    expect(first.getAttribute("aria-expanded")).toBe("false");
    const before = photos;

    // Coming back online runs a round, which raises the turn and loads the photo again.
    await act(async () => {
      window.dispatchEvent(new Event("online"));
    });
    await waitFor(() => expect(photos).toBeGreaterThan(before));
    await act(async () => {
      await new Promise((done) => setTimeout(done, 20));
    });

    expect(screen.getByRole("button", { name: /^Casa/ }).getAttribute("aria-expanded")).toBe(
      "false",
    );
  });
});
