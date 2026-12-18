import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { adopt, t } from "../locales";
import { LetThemIn } from "../ui/Admitting";

vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PHONE_JOINING: false,
}));

const ipc = vi.hoisted(() => ({ calls: [] as string[] }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.calls.push(cmd);
    return Promise.resolve(cmd === "admitting_look" ? [] : null);
  },
}));

beforeEach(() => {
  adopt("en");
  ipc.calls.length = 0;
});

describe("letting a new computer in with the phone flag off", () => {
  it("offers no phone and no QR, only the computer that asks", async () => {
    const view = render(<LetThemIn onClose={() => {}} />);

    expect(await screen.findByText(t("admitStillLooking"))).toBeTruthy();
    expect(screen.queryByText(t("admitPhone"))).toBeNull();
    expect(screen.queryByText(t("admitOtherComputer"))).toBeNull();
    expect(screen.queryByRole("img", { name: t("admitPhoneQr") })).toBeNull();

    view.unmount();
    expect(ipc.calls).toContain("admitting_look");
    expect(ipc.calls.filter((cmd) => cmd.startsWith("admitting_invite"))).toEqual([]);
    expect(ipc.calls).not.toContain("admitting_uninvite");
  });
});
