import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it } from "vitest";
import { App } from "../App";
import { type Bridge, use } from "../bridge";
import { simulate } from "../simulated";
import { t } from "../words";

describe("Undo", () => {
  const unhandled: unknown[] = [];
  const noted = (thrown: unknown) => unhandled.push(thrown);
  afterEach(() => {
    process.off("unhandledRejection", noted);
    unhandled.length = 0;
  });

  it("says why on the toast when the undo is refused, with nothing left unhandled", async () => {
    process.on("unhandledRejection", noted);
    const sim = simulate({ pace: 0 });
    const bridge = ((name, args) =>
      name === "phone_undo"
        ? Promise.reject({ code: "noSuchTask", name: "t4" })
        : sim.bridge(name, args)) as Bridge;
    use(bridge);
    const user = userEvent.setup();
    render(<App />);
    const title = "Mandar el informe semanal";

    await user.click(await screen.findByRole("button", { name: t("mobileCheckDone", title) }));
    await user.click(await screen.findByRole("button", { name: t("undoIt") }));

    expect(await screen.findByText(t("mobileRefusal", "noSuchTask"))).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("undoIt") })).toBeNull();
    await waitFor(() => expect(sim.tasks.get("t4")?.status).toBe("done"));
    await new Promise((done) => setTimeout(done, 20));
    expect(unhandled).toEqual([]);
  });
});
