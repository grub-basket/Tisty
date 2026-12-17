import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "../App";
import { type Bridge, type Name, SCAN, SCAN_ASK, SCAN_CANCEL, use } from "../bridge";
import { simulate } from "../simulated";
import { t } from "../words";

const SECRET = "hunter2-correct-horse";

type Seen = { name: string; args: unknown };
type Hooks = Partial<Record<Name, (args: never) => unknown>>;

const boot = (hooks: Hooks = {}) => {
  const sim = simulate({ joined: false, pace: 0 });
  const seen: Seen[] = [];
  const bridge = ((name, args) => {
    seen.push({ name, args });
    const hook = hooks[name as Name];
    return hook ? Promise.resolve(hook(args as never)) : sim.bridge(name, args);
  }) as Bridge;
  use(bridge);
  return { seen, user: userEvent.setup() };
};

const count = (seen: Seen[], name: string) => seen.filter((one) => one.name === name).length;

const toPassword = async (user: ReturnType<typeof userEvent.setup>) => {
  await user.click(await screen.findByRole("button", { name: t("mobileJoinAsk") }));
  return screen.findByLabelText(t("mobilePassword"));
};

const submit = async (user: ReturnType<typeof userEvent.setup>, word = SECRET) => {
  const field = await toPassword(user);
  await user.type(field, word);
  await user.click(screen.getByRole("button", { name: t("mobileContinue") }));
};

const codeOf = (provider: string) =>
  `TISTYJOIN1.${btoa(provider).replace(/=+$/, "").replace(/\+/g, "-").replace(/\//g, "_")}`;

const ONEDRIVE_EMAIL = "mario@example.com";

const toSignIn = async (user: ReturnType<typeof userEvent.setup>) => {
  await user.click(await screen.findByRole("button", { name: t("mobileJoinAsk") }));
  return screen.findByRole("button", { name: t("mobileSignInGo", t("cloudOneDrive")) });
};

const onedrive = { [SCAN]: () => ({ content: codeOf("onedrive") }) };

const later = (ms: number) =>
  act(async () => {
    await new Promise((done) => setTimeout(done, ms));
  });

const IPHONE = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)";
const UNDER = "under-camera";

describe("Join", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    document.documentElement.classList.remove(UNDER);
  });

  it("offers to authorize this device when it has no cloud", async () => {
    boot();
    render(<App />);

    expect(await screen.findByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
    expect(screen.getByRole("heading", { name: t("mobileJoinTitle") })).toBeTruthy();
  });

  it("goes through scan, password and waiting to authorized with one round", async () => {
    const { seen, user } = boot();
    render(<App />);

    await submit(user);

    expect(
      await screen.findByRole("heading", { name: t("mobileInTitle") }, { timeout: 8000 }),
    ).toBeTruthy();
    expect(screen.getByText(t("mobileSeeTasks"))).toBeTruthy();
    const order = seen.map((one) => one.name).filter((one) => one !== "phone_standing");
    expect(order.slice(0, 4)).toEqual([SCAN_ASK, SCAN, "phone_scan", "phone_join"]);
    await waitFor(() => expect(count(seen, "phone_round")).toBe(1));
    expect(seen.find((one) => one.name === "phone_scan")?.args).toEqual({
      said: "TISTYJOIN1.simulated",
    });
  });

  it("shows the name the computer gives this phone while it waits", async () => {
    const { user } = boot({
      phone_scan: () => ({
        provider: "webdav",
        email: "mario@dav.example",
        until: Date.now() + 300_000,
        name: "magnolio 20",
      }),
      phone_joined: () => false,
    });
    render(<App />);

    await submit(user);

    expect(await screen.findByRole("heading", { name: t("mobileWaitTitle") })).toBeTruthy();
    expect(document.body.textContent).toContain("magnolio 20");
  });

  it("asks for the password for the account that was scanned", async () => {
    const { user } = boot();
    render(<App />);

    await toPassword(user);

    expect(screen.getByText(t("mobilePasswordBody", "mario@dav.example"))).toBeTruthy();
    expect(
      (screen.getByRole("button", { name: t("mobileContinue") }) as HTMLButtonElement).disabled,
    ).toBe(true);
    expect((screen.getByLabelText(t("mobilePassword")) as HTMLInputElement).type).toBe("password");
  });

  it("sends the password once and never leaves it in the page, the history or a toast", async () => {
    const { seen, user } = boot();
    render(<App />);

    await submit(user);
    await screen.findByRole("heading", { name: t("mobileInTitle") }, { timeout: 8000 });

    const carrying = seen.filter((one) => JSON.stringify(one.args ?? null).includes(SECRET));
    expect(carrying.map((one) => one.name)).toEqual(["phone_join"]);
    expect(location.href).not.toContain(SECRET);
    expect(JSON.stringify(history.state)).not.toContain(SECRET);
    expect(document.body.textContent).not.toContain(SECRET);
    expect(document.body.innerHTML).not.toContain(SECRET);
    expect(screen.queryByRole("status")?.textContent ?? "").not.toContain(SECRET);
  });

  it("does not show the password while it waits", async () => {
    const { user } = boot({ phone_joined: () => false });
    render(<App />);

    await submit(user);

    expect(await screen.findByRole("heading", { name: t("mobileWaitTitle") })).toBeTruthy();
    expect(screen.queryByLabelText(t("mobilePassword"))).toBeNull();
    expect(document.body.innerHTML).not.toContain(SECRET);
    expect(location.href).not.toContain(SECRET);
  });

  it("keeps asking while the desktop has not answered and then reaches authorized", async () => {
    let asked = 0;
    const { user } = boot({
      phone_joined: () => {
        asked += 1;
        return asked >= 2;
      },
    });
    render(<App />);

    await submit(user);

    expect(
      await screen.findByRole("heading", { name: t("mobileInTitle") }, { timeout: 8000 }),
    ).toBeTruthy();
    expect(asked).toBe(2);
  });

  it("goes back to the start on Cancel while waiting and stops asking", async () => {
    let asked = 0;
    const { user } = boot({
      phone_joined: () => {
        asked += 1;
        return false;
      },
    });
    render(<App />);

    await submit(user);
    expect(await screen.findByRole("heading", { name: t("mobileWaitTitle") })).toBeTruthy();
    await user.click(screen.getByRole("button", { name: t("cancel") }));
    expect(await screen.findByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
    const before = asked;

    await later(1900);

    expect(asked).toBe(before);
    expect(screen.queryByRole("heading", { name: t("mobileWaitTitle") })).toBeNull();
    expect(screen.queryByRole("heading", { name: t("mobileInTitle") })).toBeNull();
  });

  it("cancels the camera and stays in the app when Android's back is pressed while scanning", async () => {
    const { seen, user } = boot({ [SCAN]: () => new Promise(() => {}) });
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("mobileJoinAsk") }));
    expect(await screen.findByRole("heading", { name: t("mobileScanTitle") })).toBeTruthy();
    await act(async () => window.dispatchEvent(new PopStateEvent("popstate")));

    expect(await screen.findByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
    expect(count(seen, SCAN_CANCEL)).toBe(1);
  });

  it("still takes the phone in when the desktop lets it in as Cancel is tapped", async () => {
    let answer: (joined: boolean) => void = () => {};
    const { seen, user } = boot({
      phone_joined: () =>
        new Promise<boolean>((done) => {
          answer = done;
        }),
    });
    render(<App />);

    await submit(user);
    expect(await screen.findByRole("heading", { name: t("mobileWaitTitle") })).toBeTruthy();
    const before = count(seen, "phone_standing");
    await user.click(screen.getByRole("button", { name: t("cancel") }));
    await act(async () => answer(true));

    await waitFor(() => expect(count(seen, "phone_standing")).toBeGreaterThan(before));
  });

  it("ignores a join that answers after Cancel", async () => {
    let finish: () => void = () => {};
    const gate = new Promise<null>((done) => {
      finish = () => done(null);
    });
    const { seen, user } = boot({ phone_join: () => gate });
    render(<App />);

    await submit(user);
    expect(await screen.findByRole("heading", { name: t("mobileWaitTitle") })).toBeTruthy();
    await user.click(screen.getByRole("button", { name: t("cancel") }));
    await act(async () => finish());
    await later(50);

    expect(screen.getByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
    expect(screen.queryByRole("heading", { name: t("mobileInTitle") })).toBeNull();
    expect(count(seen, "phone_round")).toBe(0);
  });

  it("clears the password on Cancel", async () => {
    const { user } = boot();
    render(<App />);

    const field = (await toPassword(user)) as HTMLInputElement;
    await user.type(field, SECRET);
    await user.click(screen.getByRole("button", { name: t("cancel") }));
    await user.click(await screen.findByRole("button", { name: t("mobileJoinAsk") }));

    expect((await screen.findByLabelText(t("mobilePassword"))) as HTMLInputElement).toHaveProperty(
      "value",
      "",
    );
  });

  it("says why when the camera is not allowed", async () => {
    const { seen, user } = boot({ [SCAN_ASK]: () => ({ camera: "denied" }) });
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("mobileJoinAsk") }));

    expect((await screen.findByRole("alert")).textContent).toBe(t("mobileCameraDenied"));
    expect(count(seen, SCAN)).toBe(0);
    expect(screen.getByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
  });

  it("goes back silently when the scan is cancelled", async () => {
    const { user } = boot({
      [SCAN]: () => Promise.reject({ code: "cancelled" }),
    });
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("mobileJoinAsk") }));

    expect(await screen.findByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("tells the code is no good when it cannot be read", async () => {
    const { user } = boot({ [SCAN]: () => ({ content: "not a join code" }) });
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("mobileJoinAsk") }));

    expect((await screen.findByRole("alert")).textContent).toBe(t("mobileJoinUnusable"));
  });

  it("cancels the camera when Cancel is tapped while scanning", async () => {
    const { seen, user } = boot({ [SCAN]: () => new Promise(() => {}) });
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("mobileJoinAsk") }));
    expect(await screen.findByRole("heading", { name: t("mobileScanTitle") })).toBeTruthy();
    await user.click(screen.getByRole("button", { name: t("cancel") }));

    expect(await screen.findByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
    expect(count(seen, SCAN_CANCEL)).toBe(1);
  });

  it("stays on the password with a message when the join is refused", async () => {
    const { user } = boot({ phone_join: () => Promise.reject({ code: "joinWrongPassword" }) });
    render(<App />);

    await submit(user);

    expect((await screen.findByRole("alert")).textContent).toBe(t("mobileJoinPassword"));
    expect(screen.getByLabelText(t("mobilePassword"))).toBeTruthy();
    expect(document.body.textContent).not.toContain(SECRET);
  });

  it("goes back to the start when the shell loses the join", async () => {
    const { user } = boot({ phone_joined: () => Promise.reject({ code: "joinGone" }) });
    render(<App />);

    await submit(user);

    expect((await screen.findByRole("alert")).textContent).toBe(t("mobileJoinGone"));
    expect(screen.getByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
  });

  it("still lets it in when the first round fails", async () => {
    const { user } = boot({ phone_round: () => Promise.reject({ code: "cloudNotNow" }) });
    render(<App />);

    await submit(user);

    expect(
      await screen.findByRole("heading", { name: t("mobileInTitle") }, { timeout: 8000 }),
    ).toBeTruthy();
    await waitFor(() => expect(screen.queryByRole("progressbar")).toBeNull());
    expect(screen.getByRole("button", { name: t("mobileSeeTasks") })).toBeTruthy();
  });

  it("takes down the ask on Cancel while waiting", async () => {
    const { seen, user } = boot({ phone_joined: () => false });
    render(<App />);

    await submit(user);
    expect(await screen.findByRole("heading", { name: t("mobileWaitTitle") })).toBeTruthy();
    await user.click(screen.getByRole("button", { name: t("cancel") }));

    expect(await screen.findByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
    expect(count(seen, "phone_join_cancel")).toBe(1);
  });

  it("does not call the join cancel on Cancel while scanning", async () => {
    const { seen, user } = boot({ [SCAN]: () => new Promise(() => {}) });
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("mobileJoinAsk") }));
    expect(await screen.findByRole("heading", { name: t("mobileScanTitle") })).toBeTruthy();
    await user.click(screen.getByRole("button", { name: t("cancel") }));

    expect(await screen.findByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
    expect(count(seen, "phone_join_cancel")).toBe(0);
  });

  it("does not call the join cancel on Cancel at the password", async () => {
    const { seen, user } = boot();
    render(<App />);

    await toPassword(user);
    await user.click(screen.getByRole("button", { name: t("cancel") }));

    expect(await screen.findByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
    expect(count(seen, "phone_join_cancel")).toBe(0);
  });

  it("takes down the ask and goes back to the start when waiting breaks", async () => {
    const { seen, user } = boot({ phone_joined: () => Promise.reject({ code: "joinGone" }) });
    render(<App />);

    await submit(user);

    expect((await screen.findByRole("alert")).textContent).toBe(t("mobileJoinGone"));
    expect(screen.getByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
    expect(count(seen, "phone_join_cancel")).toBe(1);
  });

  it("scans in its own window and never dims the page on a device that is not an iPhone", async () => {
    const { seen, user } = boot({ [SCAN]: () => new Promise(() => {}) });
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("mobileJoinAsk") }));
    expect(await screen.findByRole("heading", { name: t("mobileScanTitle") })).toBeTruthy();

    expect(seen.find((one) => one.name === SCAN)?.args).toEqual({
      formats: ["QR_CODE"],
      windowed: false,
    });
    expect(document.documentElement.classList.contains(UNDER)).toBe(false);
  });

  it("scans under the page on an iPhone and clears the page again on Cancel", async () => {
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(IPHONE);
    const { seen, user } = boot({ [SCAN]: () => new Promise(() => {}) });
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("mobileJoinAsk") }));
    expect(await screen.findByRole("heading", { name: t("mobileScanTitle") })).toBeTruthy();

    expect(seen.find((one) => one.name === SCAN)?.args).toEqual({
      formats: ["QR_CODE"],
      windowed: true,
    });
    expect(document.documentElement.classList.contains(UNDER)).toBe(true);
    await user.click(screen.getByRole("button", { name: t("cancel") }));

    expect(await screen.findByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
    expect(document.documentElement.classList.contains(UNDER)).toBe(false);
  });

  it("shows the sign-in stage with the cloud and the email for a OneDrive code and no password field", async () => {
    const { user } = boot(onedrive);
    render(<App />);

    await toSignIn(user);

    expect(
      screen.getByRole("heading", { name: t("mobileSignInTitle", t("cloudOneDrive")) }),
    ).toBeTruthy();
    expect(
      screen.getByText(t("mobileSignInBody", t("cloudOneDrive"), ONEDRIVE_EMAIL)),
    ).toBeTruthy();
    expect(screen.queryByLabelText(t("mobilePassword"))).toBeNull();
    expect(screen.queryByRole("note")).toBeNull();
  });

  it("signs in on the button, then asks until the computer lets it in", async () => {
    const { seen, user } = boot(onedrive);
    render(<App />);

    await user.click(await toSignIn(user));

    expect(
      await screen.findByRole("heading", { name: t("mobileInTitle") }, { timeout: 8000 }),
    ).toBeTruthy();
    const order = seen.map((one) => one.name).filter((one) => one !== "phone_standing");
    expect(order.indexOf("phone_join_signed")).toBeGreaterThan(order.indexOf("phone_scan"));
    expect(order.indexOf("phone_joined")).toBeGreaterThan(order.indexOf("phone_join_signed"));
    expect(count(seen, "phone_join")).toBe(0);
  });

  it("waits in the browser stage while the sign-in is open", async () => {
    const { user } = boot({ ...onedrive, phone_join_signed: () => new Promise(() => {}) });
    render(<App />);

    await user.click(await toSignIn(user));

    expect(
      await screen.findByRole("heading", { name: t("mobileSignInWaitTitle", t("cloudOneDrive")) }),
    ).toBeTruthy();
    expect(screen.getByText(t("mobileSignInWaitBody", t("cloudOneDrive")))).toBeTruthy();
  });

  it("says it was another account and names the one the computer uses", async () => {
    const { user } = boot({
      ...onedrive,
      phone_join_signed: () => Promise.reject({ code: "cloudOtherAccount", message: "x" }),
    });
    render(<App />);

    await user.click(await toSignIn(user));

    expect((await screen.findByRole("alert")).textContent).toBe(
      t("mobileSignInOtherAccount", t("cloudOneDrive"), ONEDRIVE_EMAIL),
    );
    expect(
      screen.getByRole("button", { name: t("mobileSignInGo", t("cloudOneDrive")) }),
    ).toBeTruthy();
  });

  it("stays silent when the sign-in was dropped by a cancel", async () => {
    const { user } = boot({
      ...onedrive,
      phone_join_signed: () => Promise.reject({ code: "cloudDropped" }),
    });
    render(<App />);

    await user.click(await toSignIn(user));
    await later(50);

    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("goes back to the button without a word when the page was closed unfinished", async () => {
    const { user } = boot({
      ...onedrive,
      phone_join_signed: () => Promise.reject({ code: "cloudClosed" }),
    });
    render(<App />);

    await user.click(await toSignIn(user));

    expect(
      await screen.findByRole("button", { name: t("mobileSignInGo", t("cloudOneDrive")) }),
    ).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("explains a denied sign-in and lets it be tried again", async () => {
    const { user } = boot({
      ...onedrive,
      phone_join_signed: () => Promise.reject({ code: "cloudDenied" }),
    });
    render(<App />);

    await user.click(await toSignIn(user));

    expect((await screen.findByRole("alert")).textContent).toBe(
      t("mobileSignInDenied", t("cloudOneDrive"), ONEDRIVE_EMAIL),
    );
    expect(
      (
        screen.getByRole("button", {
          name: t("mobileSignInGo", t("cloudOneDrive")),
        }) as HTMLButtonElement
      ).disabled,
    ).toBe(false);
  });

  it("disables the button and shows the not-offered note when this build lacks the cloud", async () => {
    const { seen, user } = boot({
      [SCAN]: () => ({ content: codeOf("onedrive") }),
      phone_scan: () => ({
        provider: "onedrive",
        email: ONEDRIVE_EMAIL,
        until: Date.now() + 300_000,
        offered: false,
        ready: true,
      }),
    });
    render(<App />);

    const button = (await toSignIn(user)) as HTMLButtonElement;

    expect(button.disabled).toBe(true);
    expect(screen.getByRole("note").textContent).toBe(
      t("mobileCloudNotOffered", t("cloudOneDrive")),
    );
    await user.click(button);
    expect(count(seen, "phone_join_signed")).toBe(0);
  });

  it("says a phone without Google Play services cannot reach Google Drive and opens nothing", async () => {
    const { seen, user } = boot({
      [SCAN]: () => ({ content: codeOf("google") }),
      phone_scan: () => ({
        provider: "google",
        email: ONEDRIVE_EMAIL,
        until: Date.now() + 300_000,
        offered: true,
        ready: false,
      }),
    });
    render(<App />);

    await user.click(await screen.findByRole("button", { name: t("mobileJoinAsk") }));
    const button = (await screen.findByRole("button", {
      name: t("mobileSignInGo", t("cloudGoogle")),
    })) as HTMLButtonElement;

    expect(button.disabled).toBe(true);
    expect(screen.getByRole("note").textContent).toBe(t("mobileGoogleNoServices"));
    await user.click(button);
    expect(count(seen, "phone_join_signed")).toBe(0);
  });

  it("words a sign-in refused for want of Google Play services", async () => {
    const { user } = boot({
      ...onedrive,
      phone_join_signed: () => Promise.reject({ code: "cloudNoServices" }),
    });
    render(<App />);

    await user.click(await toSignIn(user));

    expect((await screen.findByRole("alert")).textContent).toBe(t("mobileGoogleNoServices"));
  });

  it("takes down the join on Cancel while the browser is open", async () => {
    const { seen, user } = boot({ ...onedrive, phone_join_signed: () => new Promise(() => {}) });
    render(<App />);

    await user.click(await toSignIn(user));
    expect(
      await screen.findByRole("heading", { name: t("mobileSignInWaitTitle", t("cloudOneDrive")) }),
    ).toBeTruthy();
    await user.click(screen.getByRole("button", { name: t("cancel") }));

    expect(await screen.findByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
    expect(count(seen, "phone_join_cancel")).toBe(1);
  });

  it("does not take down the join on Cancel at the sign-in", async () => {
    const { seen, user } = boot(onedrive);
    render(<App />);

    await toSignIn(user);
    await user.click(screen.getByRole("button", { name: t("cancel") }));

    expect(await screen.findByRole("button", { name: t("mobileJoinAsk") })).toBeTruthy();
    expect(count(seen, "phone_join_cancel")).toBe(0);
  });

  it("still asks for the password on a WebDAV code", async () => {
    const { user } = boot({ [SCAN]: () => ({ content: codeOf("webdav") }) });
    render(<App />);

    const field = await toPassword(user);

    expect(field).toBeTruthy();
    expect(
      screen.queryByRole("button", { name: t("mobileSignInGo", t("cloudOneDrive")) }),
    ).toBeNull();
  });
});
