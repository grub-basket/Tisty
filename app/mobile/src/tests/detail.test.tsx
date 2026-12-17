import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "../App";
import { use } from "../bridge";
import { simulate } from "../simulated";
import { t } from "../words";

const TITLE = "Revisar el presupuesto de la reforma del baño";

const open = async () => {
  const sim = simulate({ pace: 0 });
  use(sim.bridge);
  const user = userEvent.setup();
  render(<App />);
  await user.click(await screen.findByText(TITLE));
  return { sim, user };
};

describe("task detail", () => {
  it("shows the date, the reminder, the deadline and the steps with their count", async () => {
    await open();

    expect(await screen.findByText(t("fieldDate"))).toBeTruthy();
    expect(screen.getByText(t("reminder"))).toBeTruthy();
    expect(screen.getByText(t("fieldDeadline"))).toBeTruthy();
    expect(
      screen.getByRole("heading", { name: `${t("brainstyFactSteps")} · ${t("mobileOf", 2, 5)}` }),
    ).toBeTruthy();
    expect(screen.getByText("Elegir la cerámica")).toBeTruthy();
  });

  it("ticks a step and updates the count", async () => {
    const { user, sim } = await open();
    const step = await screen.findByRole("button", { name: "Comparar materiales y mano de obra" });
    expect(step.getAttribute("aria-pressed")).toBe("false");

    await user.click(step);

    await waitFor(() => expect(step.getAttribute("aria-pressed")).toBe("true"));
    expect(
      screen.getByRole("heading", { name: `${t("brainstyFactSteps")} · ${t("mobileOf", 3, 5)}` }),
    ).toBeTruthy();
    expect(sim.tasks.get("t2")?.steps?.filter((one) => one.done)).toHaveLength(3);
  });

  it("turns Complete into Reopen and back", async () => {
    const { user } = await open();

    await user.click(await screen.findByRole("button", { name: t("markDone") }));
    await user.click(await screen.findByRole("button", { name: t("reopenIt") }));

    expect(await screen.findByRole("button", { name: t("markDone") })).toBeTruthy();
  });

  it("goes back to Today with the back button", async () => {
    const { user } = await open();

    await user.click(await screen.findByRole("button", { name: t("today") }));

    expect(await screen.findByRole("heading", { name: t("lateBand") })).toBeTruthy();
    expect(screen.queryByText(t("fieldDate"))).toBeNull();
  });
});
