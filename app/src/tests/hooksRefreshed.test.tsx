import { afterEach, describe, expect, it, vi } from "vitest";

type Round = () => Promise<unknown>;
type Agent = { id: string; name: string };

const cursor: Agent = { id: "cursor", name: "Cursor" };
const gemini: Agent = { id: "gemini-cli", name: "Gemini CLI" };
const others: Agent = { id: "claude-code", name: "Claude Code" };
const codex: Agent = { id: "codex", name: "Codex" };

const load = async (round: Round) => {
  vi.resetModules();
  const hooksRound = vi.fn(round);
  vi.doMock("../api/mcp", () => ({ hooksRound }));
  const testing = await import("@testing-library/react");
  const clicking = (await import("@testing-library/user-event")).default;
  const locales = await import("../locales");
  locales.adopt("en");
  const mod = await import("../ui/HooksRefreshed");
  return { hooksRound, testing, clicking, Notice: mod.default, said: mod.refreshedSaid };
};

const settled = <T,>() => {
  let resolve: (value: T) => void = () => {};
  const promise = new Promise<T>((done) => {
    resolve = done;
  });
  return { promise, resolve };
};

describe("the notice that Tisty brought its hooks up to date", () => {
  afterEach(() => {
    vi.doUnmock("../core");
    vi.resetModules();
  });

  it("names the one agent it brought up to date and why", async () => {
    const { testing, Notice } = await load(() => Promise.resolve([cursor]));

    testing.render(<Notice />);

    const status = await testing.screen.findByRole("status");
    expect(status.textContent).toContain("Tisty brought its hooks in Cursor up to date");
    expect(status.textContent).toContain("They were as an older Tisty left them.");
    expect(status.textContent).toContain("Any you changed by hand stay as they were.");
    testing.cleanup();
  });

  it("counts the agents when there are several", async () => {
    const { testing, Notice } = await load(() => Promise.resolve([cursor, gemini, others]));

    testing.render(<Notice />);

    const status = await testing.screen.findByRole("status");
    expect(status.textContent).toContain("Tisty brought its hooks in 3 agents up to date");
    expect(status.textContent).not.toContain("Cursor");
    testing.cleanup();
  });

  it("says how it counts one, two and many", async () => {
    const { said } = await load(() => Promise.resolve([]));

    expect(said([cursor])).toBe("Tisty brought its hooks in Cursor up to date");
    expect(said([cursor, gemini])).toBe("Tisty brought its hooks in 2 agents up to date");
    expect(said([cursor, gemini, others, cursor])).toBe(
      "Tisty brought its hooks in 4 agents up to date",
    );
  });

  it("shows nothing when there was nothing to bring up to date", async () => {
    const { testing, Notice, hooksRound } = await load(() => Promise.resolve([]));

    const { container } = testing.render(<Notice />);
    await testing.waitFor(() => expect(hooksRound).toHaveBeenCalledTimes(1));
    await Promise.resolve();

    expect(container.innerHTML).toBe("");
    expect(testing.screen.queryByRole("status")).toBeNull();
    testing.cleanup();
  });

  it("shows nothing and does not complain when the round fails", async () => {
    const { testing, Notice, hooksRound } = await load(() => Promise.reject(new Error("no door")));

    const { container } = testing.render(<Notice />);
    await testing.waitFor(() => expect(hooksRound).toHaveBeenCalledTimes(1));
    await Promise.resolve();
    await Promise.resolve();

    expect(container.innerHTML).toBe("");
    testing.cleanup();
  });

  it("shows nothing when the answer is not a list", async () => {
    for (const answer of [undefined, null, "Cursor", { length: 1 }]) {
      const { testing, Notice, hooksRound } = await load(() => Promise.resolve(answer));

      const { container } = testing.render(<Notice />);
      await testing.waitFor(() => expect(hooksRound).toHaveBeenCalledTimes(1));
      await Promise.resolve();

      expect(container.innerHTML, String(answer)).toBe("");
      testing.cleanup();
    }
  });

  it("goes away with Got it and stays away on the next mount", async () => {
    const { testing, clicking, Notice, hooksRound } = await load(() => Promise.resolve([cursor]));

    const first = testing.render(<Notice />);
    const gotIt = await testing.screen.findByRole("button", { name: "Got it" });
    expect(gotIt.className).toContain("border-hair");
    await clicking.click(gotIt);

    expect(testing.screen.queryByRole("status")).toBeNull();
    first.unmount();
    const second = testing.render(<Notice />);
    await testing.waitFor(() => expect(hooksRound).toHaveBeenCalledTimes(1));
    await Promise.resolve();

    expect(second.container.innerHTML).toBe("");
    testing.cleanup();
  });

  it("asks only once however many times it is mounted", async () => {
    const { testing, Notice, hooksRound } = await load(() => Promise.resolve([cursor]));

    const first = testing.render(<Notice />);
    await testing.screen.findByRole("status");
    first.unmount();
    const second = testing.render(<Notice />);
    const third = testing.render(<Notice />);

    await testing.waitFor(() => expect(testing.screen.getAllByRole("status")).toHaveLength(2));
    expect(hooksRound).toHaveBeenCalledTimes(1);
    second.unmount();
    third.unmount();
    testing.cleanup();
  });

  it("asks once even when two are mounted before the answer comes", async () => {
    const answer = settled<Agent[]>();
    const { testing, Notice, hooksRound } = await load(() => answer.promise);

    testing.render(
      <>
        <Notice />
        <Notice />
      </>,
    );
    answer.resolve([cursor]);

    await testing.waitFor(() => expect(testing.screen.getAllByRole("status")).toHaveLength(2));
    expect(hooksRound).toHaveBeenCalledTimes(1);
    testing.cleanup();
  });

  it("does not draw anything for a mount that was gone before the answer came", async () => {
    const answer = settled<Agent[]>();
    const { testing, Notice, hooksRound } = await load(() => answer.promise);
    const errors = vi.spyOn(console, "error").mockImplementation(() => {});

    const gone = testing.render(<Notice />);
    gone.unmount();
    answer.resolve([cursor]);
    await Promise.resolve();
    await Promise.resolve();

    expect(hooksRound).toHaveBeenCalledTimes(1);
    expect(testing.screen.queryByRole("status")).toBeNull();
    expect(errors).not.toHaveBeenCalled();
    errors.mockRestore();
    const later = testing.render(<Notice />);
    expect(await testing.screen.findByRole("status")).toBeTruthy();
    later.unmount();
    testing.cleanup();
  });

  it("tells to approve the hooks in Codex when Codex is among them", async () => {
    const { testing, Notice } = await load(() => Promise.resolve([cursor, codex]));

    testing.render(<Notice />);

    const status = await testing.screen.findByRole("status");
    expect(status.textContent).toContain("Approve it in Codex with /hooks.");
    testing.cleanup();
  });

  it("does not tell it when Codex is not among them", async () => {
    const { testing, Notice } = await load(() => Promise.resolve([cursor, gemini]));

    testing.render(<Notice />);

    const status = await testing.screen.findByRole("status");
    expect(status.textContent).not.toContain("/hooks");
    testing.cleanup();
  });

  it("tells it for a Codex alone as well", async () => {
    const { testing, Notice } = await load(() => Promise.resolve([codex]));

    testing.render(<Notice />);

    const status = await testing.screen.findByRole("status");
    expect(status.textContent).toContain("Tisty brought its hooks in Codex up to date");
    expect(status.textContent).toContain("Approve it in Codex with /hooks.");
    testing.cleanup();
  });

  it("draws nothing while it is not shown but still runs the round once, and shows it when it is", async () => {
    const { testing, Notice, hooksRound } = await load(() => Promise.resolve([cursor]));

    const view = testing.render(<Notice shown={false} />);
    await testing.waitFor(() => expect(hooksRound).toHaveBeenCalledTimes(1));
    await Promise.resolve();
    await Promise.resolve();

    expect(view.container.innerHTML).toBe("");
    expect(testing.screen.queryByRole("status")).toBeNull();

    view.rerender(<Notice shown={true} />);

    const status = await testing.screen.findByRole("status");
    expect(status.textContent).toContain("Cursor");
    expect(hooksRound).toHaveBeenCalledTimes(1);
    testing.cleanup();
  });

  it("hides again when it stops being shown and keeps what it found", async () => {
    const { testing, Notice, hooksRound } = await load(() => Promise.resolve([cursor]));

    const view = testing.render(<Notice />);
    await testing.screen.findByRole("status");
    view.rerender(<Notice shown={false} />);

    expect(testing.screen.queryByRole("status")).toBeNull();
    view.rerender(<Notice shown={true} />);
    expect(await testing.screen.findByRole("status")).toBeTruthy();
    expect(hooksRound).toHaveBeenCalledTimes(1);
    testing.cleanup();
  });
});
