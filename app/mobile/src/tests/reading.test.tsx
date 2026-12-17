import { act, render, screen, waitFor } from "@testing-library/react";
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

const WALL = "attachments/muro-de-la-ducha.jpg";

// A bridge over the simulation that records every call and holds a bring until the test lets it end.
const watched = (answer?: (one: Attached) => Attached) => {
  const sim = simulate({ pace: 0 });
  const calls: { name: string; args: unknown }[] = [];
  let end: (() => void) | null = null;
  const bridge = (async (name, args) => {
    calls.push({ name, args });
    if (name === "phone_bring") {
      await new Promise<void>((done) => {
        end = done;
      });
      const kept = (await sim.bridge(name, args)) as Attached;
      return answer ? answer(kept) : kept;
    }
    return sim.bridge(name, args);
  }) as Bridge;
  return { bridge, calls, finish: () => end?.() };
};

const open = async () => {
  const user = userEvent.setup();
  const view = render(<App />);
  await user.click(await screen.findByRole("button", { name: t("docs") }));
  await user.click(await screen.findByText("Reforma del baño"));
  return { user, view };
};

const heard = (got: number, of: number | null = 2_400_000) =>
  act(() => {
    window.dispatchEvent(
      new CustomEvent("phone-bringing", { detail: { reference: WALL, got, of } }),
    );
  });

describe("Reading while an attachment comes", () => {
  it("shows a percent and a determinate progress bar as the progress arrives", async () => {
    const held = watched();
    use(held.bridge);
    const { user } = await open();
    const row = await screen.findByRole("button", { name: /Muro de la ducha/ });

    await user.click(row);
    expect((await screen.findByRole("progressbar")).getAttribute("aria-valuenow")).toBe("0");
    await heard(600_000);

    await waitFor(() => expect(row.textContent).toMatch(/25\s?%/));
    const bar = screen.getByRole("progressbar");
    expect(bar.getAttribute("aria-valuenow")).toBe("25");
    expect(bar.getAttribute("aria-valuemax")).toBe("100");
    await heard(1_800_000);
    await waitFor(() => expect(row.textContent).toMatch(/75\s?%/));
    expect(screen.getByRole("progressbar").getAttribute("aria-valuenow")).toBe("75");
    held.finish();
  });

  it("keeps the bar unknown when the size of the download is not known", async () => {
    const held = watched();
    use(held.bridge);
    const { user } = await open();
    const row = await screen.findByRole("button", { name: /Muro de la ducha/ });

    await user.click(row);
    await screen.findByRole("progressbar");
    await heard(600_000, null);

    expect(screen.getByRole("progressbar").getAttribute("aria-valuenow")).toBeNull();
    expect(row.textContent).not.toMatch(/%/);
    held.finish();
  });

  it("keeps the label of the attachment when the answer names the file by its leaf", async () => {
    const held = watched((kept) => ({ ...kept, name: "muro-de-la-ducha-abc123.jpg" }));
    use(held.bridge);
    const { user } = await open();
    const row = await screen.findByRole("button", { name: /Muro de la ducha/ });

    await user.click(row);
    held.finish();

    await waitFor(() => expect(row.textContent).toContain(t("mobileAttachSaved", "2,4 MB")));
    expect(row.textContent).toContain("Muro de la ducha.jpg");
    expect(row.textContent).not.toContain("abc123");
  });

  it("asks the phone to bring it with the label of the attachment", async () => {
    const held = watched();
    use(held.bridge);
    const { user } = await open();

    await user.click(await screen.findByRole("button", { name: /Muro de la ducha/ }));
    held.finish();

    await waitFor(() =>
      expect(held.calls.find((one) => one.name === "phone_bring")?.args).toEqual({
        reference: WALL,
        label: "Muro de la ducha.jpg",
      }),
    );
  });

  it("does not start two downloads when the attachment is tapped twice", async () => {
    const held = watched();
    use(held.bridge);
    const { user } = await open();
    const row = await screen.findByRole("button", { name: /Muro de la ducha/ });

    await user.click(row);
    await user.click(row);
    held.finish();

    await waitFor(() => expect(row.textContent).toContain(t("mobileAttachSaved", "2,4 MB")));
    expect(held.calls.filter((one) => one.name === "phone_bring")).toHaveLength(1);
  });

  it("puts a bring button in the sheet for a picture that is away and brings it on a tap", async () => {
    const held = watched();
    use(held.bridge);
    const { view } = await open();
    const frame = await frameOf(view);

    const ask = await waitFor(() => {
      const one = frame.contentDocument?.querySelector<HTMLButtonElement>("button.picture-bring");
      if (!one) throw new Error("no button");
      return one;
    });
    expect(ask.dataset.bring).toBe(WALL);
    expect(frame.contentDocument?.querySelector("img")?.hidden).toBe(true);
    expect(held.calls.some((one) => one.name === "phone_picture")).toBe(false);

    act(() => ask.click());

    await waitFor(() =>
      expect(held.calls.filter((one) => one.name === "phone_bring")).toHaveLength(1),
    );
    await waitFor(() => expect(ask.getAttribute("aria-busy")).toBe("true"));
    await heard(1_200_000);
    await waitFor(() => expect(ask.textContent).toMatch(/50\s?%/));
    held.finish();
  });

  it("draws a picture that is here from the bytes the phone gives", async () => {
    const created: Blob[] = [];
    const original = URL.createObjectURL;
    URL.createObjectURL = ((one: Blob) => {
      created.push(one);
      return "blob:picture";
    }) as typeof URL.createObjectURL;
    try {
      const sim = simulate({ pace: 0 });
      await sim.bridge("phone_bring", { reference: WALL });
      const calls: string[] = [];
      use((async (name, args) => {
        calls.push(name);
        return sim.bridge(name, args);
      }) as Bridge);
      const { view } = await open();
      const frame = await frameOf(view);

      await waitFor(() => expect(calls).toContain("phone_picture"));
      await waitFor(() =>
        expect(frame.contentDocument?.querySelector("img")?.getAttribute("src")).toBe(
          "blob:picture",
        ),
      );
      expect(frame.contentDocument?.querySelector("button.picture-bring")).toBeNull();
      expect(created[0]?.type).toBe("image/jpeg");
    } finally {
      URL.createObjectURL = original;
    }
  });
  describe("a picture past the bound", () => {
    const BIG = 20 * 1024 * 1024;

    const bridged = (bytes: number) => {
      const sim = simulate({ pace: 0 });
      const calls: { name: string; args: unknown }[] = [];
      const bridge = (async (name, args) => {
        calls.push({ name, args });
        const answer = await sim.bridge(name, args);
        if (name === "phone_doc") {
          const doc = answer as Drawn;
          return {
            ...doc,
            attachments: doc.attachments.map((one) =>
              one.reference === WALL ? { ...one, bytes } : one,
            ),
          };
        }
        if (name === "phone_bring") return { ...(answer as Attached), bytes };
        return answer;
      }) as Bridge;
      return { sim, bridge, calls };
    };

    const boxIn = async (frame: HTMLIFrameElement, attr: "open" | "bring") =>
      waitFor(() => {
        const one = frame.contentDocument?.querySelector<HTMLButtonElement>(
          `button.picture-bring[data-${attr}]`,
        );
        if (!one) throw new Error("no button");
        return one;
      });

    it("shows a too-big box for a picture that is here, without reading it, and opens it on a tap", async () => {
      const held = bridged(BIG);
      await held.sim.bridge("phone_bring", { reference: WALL });
      use(held.bridge);
      const { view } = await open();
      const frame = await frameOf(view);

      const box = await boxIn(frame, "open");
      expect(box.dataset.open).toBe(WALL);
      expect(box.textContent).toContain("Muro de la ducha");
      expect(box.textContent).toMatch(/16/);
      expect(frame.contentDocument?.querySelector("img")?.hidden).toBe(true);
      expect(held.calls.some((one) => one.name === "phone_picture")).toBe(false);

      act(() => box.click());

      await waitFor(() =>
        expect(held.calls.filter((one) => one.name === "phone_open")).toEqual([
          { name: "phone_open", args: { reference: WALL } },
        ]),
      );
    });

    it("swaps the bring button for the too-big box once the picture has come", async () => {
      const held = bridged(BIG);
      use(held.bridge);
      const { view } = await open();
      const frame = await frameOf(view);

      const ask = await boxIn(frame, "bring");
      act(() => ask.click());

      const box = await boxIn(frame, "open");
      expect(box.dataset.open).toBe(WALL);
      expect(box.textContent).toMatch(/16/);
      expect(held.calls.some((one) => one.name === "phone_picture")).toBe(false);
    });

    it("keeps drawing a picture of up to 16 MiB with phone_picture", async () => {
      const held = bridged(16 * 1024 * 1024);
      await held.sim.bridge("phone_bring", { reference: WALL });
      use(held.bridge);
      const { view } = await open();
      const frame = await frameOf(view);

      await waitFor(() =>
        expect(held.calls.some((one) => one.name === "phone_picture")).toBe(true),
      );
      expect(frame.contentDocument?.querySelector("button.picture-bring")).toBeNull();
    });
  });
});
