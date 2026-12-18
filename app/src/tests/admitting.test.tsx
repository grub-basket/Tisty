import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Invited } from "../admitting";
import type { Admitted, Newcomer } from "../core";
import { LetMeIn, LetThemIn } from "../ui/Admitting";

// The QR is off in `features.toml` until the phone app is out; these tests hold how it works once turned on.
vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PHONE_JOINING: true,
}));

const CODE = "48210 93755 12880 63349";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  shown: { step: "waiting", code: null, by: null } as unknown,
  newcomers: [] as unknown,
  invited: { step: "showing", name: null } as unknown,
  refuse: null as null | { cmd: string; code: string },
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (ipc.refuse?.cmd === cmd) return Promise.reject({ code: ipc.refuse.code, name: "OneDrive" });
    if (cmd === "admitting_shown") return Promise.resolve(ipc.shown);
    if (cmd === "admitting_look") return Promise.resolve(ipc.newcomers);
    if (cmd === "admitting_invite")
      return Promise.resolve({
        qr: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"/>',
        until: Math.floor(Date.now() / 1000) + 300,
      });
    if (cmd === "admitting_invited") return Promise.resolve(ipc.invited);
    return Promise.resolve(null);
  },
}));

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const mac: Newcomer = { device: "dev_b", name: "MacBook", at: 0, taken: false };

const letItIn = (): HTMLElement => {
  const all = screen.getAllByRole("button", { name: "Let it in" });
  return all[all.length - 1];
};

const later = (ms: number) => act(() => new Promise((done) => setTimeout(done, ms)));

beforeEach(() => {
  ipc.calls.length = 0;
  ipc.shown = { step: "waiting", code: null, by: null };
  ipc.newcomers = [];
  ipc.invited = { step: "showing", name: null };
  ipc.refuse = null;
});

describe("a new computer asking to come in", () => {
  it("waits, shows the code to type on the other computer, and trusts it once taken there", async () => {
    const onIn = vi.fn();
    render(<LetMeIn onReconnect={() => {}} onClose={() => {}} onIn={onIn} />);
    expect(await screen.findByText(/This computer waits here meanwhile/)).toBeTruthy();
    expect(sent("admitting_ask")).toHaveLength(1);

    ipc.shown = { step: "compare", code: CODE, by: "Mac de la oficina" } satisfies Admitted;
    await later(3100);
    expect(screen.getByText(CODE)).toBeTruthy();
    expect(screen.getByText(/Type these twenty digits on «Mac de la oficina»/)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "It took them" }));
    expect(sent("admitting_trust")[0]?.args.code).toBe(CODE);

    ipc.shown = { step: "done", code: null, by: null } satisfies Admitted;
    await later(3100);
    expect(
      screen.getByText(/this computer has the key. It now brings your encrypted cloud here/),
    ).toBeTruthy();
    await later(3100);
    expect(onIn).toHaveBeenCalledTimes(1);
  }, 20_000);

  it("hands nothing over when the other computer did not take the digits, and gives the ask up when closed", async () => {
    ipc.shown = { step: "compare", code: CODE, by: "Mac" } satisfies Admitted;
    const onClose = vi.fn();
    render(<LetMeIn onReconnect={() => {}} onClose={onClose} onIn={() => {}} />);
    await userEvent.click(await screen.findByRole("button", { name: "It did not take them" }));

    expect(screen.getByText(/nothing was handed over/)).toBeTruthy();
    expect(sent("admitting_trust")).toHaveLength(0);
    await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(sent("admitting_cancel")).toHaveLength(1));
    expect(onClose).toHaveBeenCalled();
  });
});

describe("a new computer asking to come in with the access gone", () => {
  for (const cmd of ["admitting_ask", "admitting_shown"])
    it(`says so, offers to reconnect and stops asking (${cmd})`, async () => {
      ipc.refuse = { cmd, code: "cloudLost" };
      const onReconnect = vi.fn();
      render(<LetMeIn onReconnect={onReconnect} onClose={() => {}} onIn={() => {}} />);

      expect((await screen.findByRole("alert")).textContent).toMatch(
        /OneDrive no longer lets Tisty in/,
      );
      expect(screen.queryByText(/This computer waits here meanwhile/)).toBeNull();
      const asked = ipc.calls.length;
      await later(3100);
      expect(ipc.calls.length).toBe(asked);
      await userEvent.click(screen.getByRole("button", { name: "Reconnect" }));
      expect(onReconnect).toHaveBeenCalled();
    }, 20_000);

  it("goes on asking when the cloud is only out of reach", async () => {
    ipc.refuse = { cmd: "admitting_shown", code: "admitNotNow" };
    render(<LetMeIn onReconnect={() => {}} onClose={() => {}} onIn={() => {}} />);

    expect(await screen.findByRole("alert")).toBeTruthy();
    await later(3100);
    expect(sent("admitting_shown").length).toBeGreaterThan(1);
    expect(screen.queryByRole("button", { name: "Reconnect" })).toBeNull();
  }, 20_000);
});

describe("letting a new computer in from one that reads the cloud", () => {
  it("takes the ask, asks for the twenty digits the new computer shows and hands the key over", async () => {
    ipc.newcomers = [mac, { ...mac, device: "dev_c", name: "PC", taken: true }];
    render(<LetThemIn onClose={() => {}} />);

    expect(await screen.findByText("Another computer is letting it in")).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Let it in" }));
    const field = await screen.findByRole("textbox", { name: "The code the new computer shows" });
    expect(sent("admitting_offer")[0]?.args.device).toBe("dev_b");
    await userEvent.type(field, "48210 93755");
    expect(letItIn().hasAttribute("disabled")).toBe(true);
    await userEvent.type(field, " 12880 63349");
    await userEvent.click(letItIn());

    expect(await screen.findByText(/Press «It took them» on «MacBook»/)).toBeTruthy();
    expect(sent("admitting_grant")[0]?.args).toEqual({ device: "dev_b", code: CODE });
  });

  it("keeps only the twenty digits, grouped as the new computer shows them", async () => {
    ipc.newcomers = [mac];
    render(<LetThemIn onClose={() => {}} />);
    await userEvent.click(await screen.findByRole("button", { name: "Let it in" }));
    const field = await screen.findByRole("textbox", { name: "The code the new computer shows" });

    await userEvent.type(field, "48a2-10937551288063349999");

    expect((field as HTMLInputElement).value).toBe(CODE);
    expect(screen.getByText("20 of 20 digits")).toBeTruthy();
  });

  it("says the digits are not the ones expected and stays on the form", async () => {
    ipc.newcomers = [mac];
    ipc.refuse = { cmd: "admitting_grant", code: "admitWrongCode" };
    render(<LetThemIn onClose={() => {}} />);
    await userEvent.click(await screen.findByRole("button", { name: "Let it in" }));
    await userEvent.type(await screen.findByRole("textbox"), "00000000000000000000");
    await userEvent.click(letItIn());

    expect((await screen.findByRole("alert")).textContent).toMatch(/not the ones expected/);
    expect(screen.getByRole("textbox")).toBeTruthy();
  });

  it("looks again when the ask is gone, rather than leaving a form that cannot work", async () => {
    ipc.newcomers = [mac];
    ipc.refuse = { cmd: "admitting_grant", code: "admitGone" };
    render(<LetThemIn onClose={() => {}} />);
    await userEvent.click(await screen.findByRole("button", { name: "Let it in" }));
    await userEvent.type(await screen.findByRole("textbox"), "00000000000000000000");
    ipc.newcomers = [];
    await userEvent.click(letItIn());

    expect(await screen.findByText(/No new computer is asking to come in/)).toBeTruthy();
    expect(screen.getByRole("alert").textContent).toMatch(/no longer asking to come in/);
  });

  it("takes the ask away when there is no such computer", async () => {
    ipc.newcomers = [mac];
    render(<LetThemIn onClose={() => {}} />);
    await userEvent.click(await screen.findByRole("button", { name: "Let it in" }));
    await userEvent.click(await screen.findByRole("button", { name: "There is no such computer" }));

    expect(await screen.findByText(/the request was taken away/)).toBeTruthy();
    expect(sent("admitting_refuse")[0]?.args.device).toBe("dev_b");
    expect(sent("admitting_grant")).toHaveLength(0);
  });

  it("says where to start when nobody asks, and looks again", async () => {
    render(<LetThemIn onClose={() => {}} />);
    expect(await screen.findByText(/No new computer is asking to come in/)).toBeTruthy();
    expect(screen.getByRole("status").textContent).toBe("Still looking every few seconds…");

    await userEvent.click(screen.getByRole("button", { name: "Look again" }));

    await waitFor(() => expect(sent("admitting_look")).toHaveLength(2));
  });

  it("says in plain words why the computers could not be looked at", async () => {
    ipc.refuse = { cmd: "admitting_look", code: "admitNotNow" };
    render(<LetThemIn onClose={() => {}} />);

    expect((await screen.findByRole("alert")).textContent).toMatch(/both computers are on/);
  });
});

describe("letting a phone in with a QR", () => {
  it("shows the QR, then says the phone joined once the computer let it in", async () => {
    render(<LetThemIn onClose={() => {}} />);

    const qr = await screen.findByRole("img", { name: "QR code to let a phone in" });
    expect(qr.getAttribute("src")).toMatch(/^data:image\/svg\+xml/);
    expect(sent("admitting_invite")).toHaveLength(1);
    expect(screen.getByText(/It works once and expires in 5:0\d/)).toBeTruthy();

    ipc.invited = { step: "joined", name: "Pixel" } satisfies Invited;
    await later(3100);

    expect(sent("admitting_invited").length).toBeGreaterThan(0);
    expect(
      screen.getByText(/«Pixel» gets the key and will show among your computers/),
    ).toBeTruthy();
    expect(screen.queryByRole("img", { name: "QR code to let a phone in" })).toBeNull();
    const asked = sent("admitting_invited").length;
    await later(3100);
    expect(sent("admitting_invited")).toHaveLength(asked);
  }, 20_000);

  it("says the code expired and offers another one that asks for a new QR", async () => {
    render(<LetThemIn onClose={() => {}} />);
    await screen.findByRole("img", { name: "QR code to let a phone in" });

    ipc.invited = { step: "expired", name: null } satisfies Invited;
    await later(3100);

    expect(screen.getByText("This code expired and no longer works.")).toBeTruthy();
    expect(screen.queryByRole("img", { name: "QR code to let a phone in" })).toBeNull();
    ipc.invited = { step: "showing", name: null };
    await userEvent.click(screen.getByRole("button", { name: "Show another code" }));

    expect(await screen.findByRole("img", { name: "QR code to let a phone in" })).toBeTruthy();
    expect(sent("admitting_invite")).toHaveLength(2);
  }, 20_000);

  it("takes the QR away when the window closes", async () => {
    const view = render(<LetThemIn onClose={() => {}} />);
    await screen.findByRole("img", { name: "QR code to let a phone in" });
    expect(sent("admitting_uninvite")).toHaveLength(0);

    view.unmount();

    await waitFor(() => expect(sent("admitting_uninvite")).toHaveLength(1));
  });

  it("says why no QR could be made", async () => {
    ipc.refuse = { cmd: "admitting_invite", code: "admitNoKey" };
    render(<LetThemIn onClose={() => {}} />);

    expect((await screen.findAllByRole("alert")).length).toBeGreaterThan(0);
    expect(screen.queryByRole("img", { name: "QR code to let a phone in" })).toBeNull();
  });
});
