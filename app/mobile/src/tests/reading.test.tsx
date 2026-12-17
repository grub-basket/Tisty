import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeAll, describe, expect, it } from "vitest";
import { App } from "../App";
import { type Attached, type Bridge, type Drawn, use } from "../bridge";
import { simulate } from "../simulated";
import { t } from "../words";

// The reading screen is a lazy chunk: loading it up front keeps the first open within the default wait.
beforeAll(async () => {
  await import("../screens/Reading");
});

const frameOf = async (view: { container: HTMLElement }): Promise<HTMLIFrameElement> => {
  const frame = await waitFor(() => {
    const one = view.container.querySelector("iframe");
    if (!one) throw new Error("no frame");
    return one;
  });
  await waitFor(() =>
    expect(frame.contentDocument?.body.textContent).toContain("Dos cotizaciones"),
  );
  return frame;
};

const read = async (options: Parameters<typeof simulate>[0]) => {
  use(simulate(options).bridge);
  const user = userEvent.setup();
  const view = render(<App />);
  await user.click(await screen.findByRole("button", { name: t("docs") }));
  await user.click(await screen.findByText("Reforma del baño"));
  return { user, view };
};

describe("Reading", () => {
  it("draws the pieces of the document in its frame", async () => {
    const { view } = await read({ pace: 0 });

    const frame = (await waitFor(() => {
      const one = view.container.querySelector("iframe");
      if (!one) throw new Error("no frame");
      return one;
    })) as HTMLIFrameElement;
    await waitFor(() =>
      expect(frame.contentDocument?.body.textContent).toContain("Dos cotizaciones"),
    );
    expect(frame.contentDocument?.querySelector("table")).not.toBeNull();
    expect(screen.getByText(t("mobileReadOnly"))).toBeTruthy();
  });

  it("downloads an attachment that is not saved, through the progress bar", async () => {
    await read({ pace: 20 });
    const user = userEvent.setup();
    const saved = await screen.findByText(t("mobileAttachSaved", "420 kB"));
    expect(saved).toBeTruthy();
    const away = await screen.findByRole("button", { name: /Muro de la ducha/ });
    expect(screen.getByText(t("mobileAttachTap", "2,4 MB"))).toBeTruthy();

    await user.click(away);

    expect(await screen.findByRole("progressbar")).toBeTruthy();
    expect(await screen.findByText(t("mobileAttachSaved", "2,4 MB"))).toBeTruthy();
    expect(screen.queryByRole("progressbar")).toBeNull();
  });

  it("shows a plain status when the size of an attachment is not known", async () => {
    const sim = simulate({ pace: 0 });
    const bridge = (async (name, args) => {
      const answer = await sim.bridge(name, args);
      if (name === "phone_doc") {
        const doc = answer as Drawn;
        return { ...doc, attachments: doc.attachments.map((one) => ({ ...one, bytes: null })) };
      }
      if (name === "phone_bring") return { ...(answer as Attached), bytes: null };
      return answer;
    }) as Bridge;
    use(bridge);
    const user = userEvent.setup();
    render(<App />);
    await user.click(await screen.findByRole("button", { name: t("docs") }));
    await user.click(await screen.findByText("Reforma del baño"));

    expect(await screen.findByText(t("mobileAttachSavedPlain"))).toBeTruthy();
    const away = await screen.findByRole("button", { name: /Muro de la ducha/ });
    expect(screen.getByText(t("mobileAttachTapPlain"))).toBeTruthy();
    expect(screen.queryByText(/kB|MB/)).toBeNull();

    await user.click(away);

    await waitFor(() => expect(screen.getAllByText(t("mobileAttachSavedPlain"))).toHaveLength(2));
    expect(screen.queryByText(t("mobileAttachTapPlain"))).toBeNull();
  });

  it("says it could not download without a connection", async () => {
    const { user } = await read({ offline: true, pace: 0 });

    await user.click(await screen.findByRole("button", { name: /Muro de la ducha/ }));

    expect(await screen.findByText(t("mobileAttachFailed"))).toBeTruthy();
  });

  it("leaves the page of the sheet usable and stops its links from navigating", async () => {
    const { view } = await read({ pace: 0 });
    const frame = await frameOf(view);
    const page = frame.contentDocument?.querySelector(".page");

    expect(page).not.toBeNull();
    expect(page?.hasAttribute("inert")).toBe(false);
    const link = frame.contentDocument?.querySelector("a[href]");
    expect(link).not.toBeNull();
    const click = new MouseEvent("click", { bubbles: true, cancelable: true });
    link?.dispatchEvent(click);
    expect(click.defaultPrevented).toBe(true);
  });

  it("finishes two downloads that run at once, whichever ends first", async () => {
    const sim = simulate({ pace: 0 });
    const extra = { reference: "attachments/plano.pdf", name: "Plano.pdf", bytes: 96_000 };
    const brought = new Set<string>();
    const pending = new Map<string, () => void>();
    const bridge = (async (name, args) => {
      if (name === "phone_doc") {
        const doc = (await sim.bridge(name, args)) as Drawn;
        if (doc.id !== "d1") return doc;
        const wanted = [...doc.attachments.filter((one) => !one.here), { ...extra, here: false }];
        const kept = doc.attachments.filter((one) => one.here);
        const away = wanted.map((one) => ({ ...one, here: brought.has(one.reference) }));
        return { ...doc, attachments: [...kept, ...away] };
      }
      if (name === "phone_bring") {
        const { reference } = args as { reference: string };
        const found = [{ reference, name: "", bytes: 0 }, extra].find(
          (one) => one.reference === reference,
        );
        return new Promise<Attached>((done) => {
          pending.set(reference, () => {
            brought.add(reference);
            done({ reference, name: found?.name ?? "", bytes: 0, here: true });
          });
        });
      }
      return sim.bridge(name, args);
    }) as Bridge;
    use(bridge);
    const user = userEvent.setup();
    render(<App />);
    await user.click(await screen.findByRole("button", { name: t("docs") }));
    await user.click(await screen.findByText("Reforma del baño"));

    const wall = await screen.findByRole("button", { name: /Muro de la ducha/ });
    const plan = await screen.findByRole("button", { name: /Plano/ });
    await user.click(wall);
    await user.click(plan);
    await waitFor(() => expect(pending.size).toBe(2));

    // The second one ends first; neither may undo the other.
    pending.get(extra.reference)?.();
    await waitFor(() => expect(plan.textContent).toContain("Guardado"));
    pending.get("attachments/muro-de-la-ducha.jpg")?.();
    await waitFor(() => expect(wall.textContent).toContain("Guardado"));
    expect(plan.textContent).toContain("Guardado");
    expect(screen.queryAllByRole("progressbar")).toHaveLength(0);
  });
});
