import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const ipc = vi.hoisted(() => ({
  calls: [] as string[],
  settings: { quiet: [] as unknown } as unknown,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.calls.push(cmd);
    return ipc.settings instanceof Error
      ? Promise.reject(ipc.settings)
      : Promise.resolve(ipc.settings);
  },
}));

const started: number[] = [];
const stopped: number[] = [];
const pitches: number[] = [];
const connected: unknown[] = [];

class FakeGain {
  gain = {
    setValueAtTime: vi.fn(),
    linearRampToValueAtTime: vi.fn(),
    exponentialRampToValueAtTime: vi.fn(),
  };
  connect = vi.fn((to: unknown) => {
    connected.push(to);
    return to;
  });
}

class FakeOscillator {
  type = "";
  frequency = {
    set value(hz: number) {
      pitches.push(hz);
    },
    get value() {
      return 0;
    },
  };
  connect = vi.fn((to: unknown) => to);
  start = vi.fn((at: number) => started.push(at));
  stop = vi.fn((at: number) => stopped.push(at));
}

class FakeAudio {
  static made = 0;
  state = "running";
  currentTime = 0;
  destination = "speakers";
  resume = vi.fn();
  constructor() {
    FakeAudio.made += 1;
  }
  createGain() {
    return new FakeGain();
  }
  createOscillator() {
    return new FakeOscillator();
  }
}

describe("the chime", () => {
  beforeEach(() => {
    started.length = 0;
    stopped.length = 0;
    pitches.length = 0;
    connected.length = 0;
    FakeAudio.made = 0;
    vi.stubGlobal("AudioContext", FakeAudio);
    vi.resetModules();
  });

  it("plays a rising figure when a task is filed", async () => {
    const { play } = await import("../chime");

    play("filed");

    expect(started).toHaveLength(3);
    expect(started[0]).toBeLessThan(started[1]);
    expect(started[1]).toBeLessThan(started[2]);
    expect(pitches).toEqual([...pitches].sort((a, b) => a - b));
  });

  it("lets each note still be ringing when the next arrives", async () => {
    const { play } = await import("../chime");

    play("filed");

    const apart = started[1] - started[0];
    expect(apart).toBeGreaterThan(0);
    expect(apart).toBeLessThan(0.2);
    expect(stopped[0]).toBeGreaterThan(started[2]);
  });

  it("plays a longer figure for a reminder", async () => {
    const { play } = await import("../chime");

    play("due");

    expect(started).toHaveLength(3);
    expect(started[0]).toBeLessThan(started[2]);
  });

  it("reuses one audio context instead of leaking one per sound", async () => {
    const { play } = await import("../chime");

    play("filed");
    play("filed");
    play("due");

    expect(FakeAudio.made).toBe(1);
  });

  it("wakes a suspended context", async () => {
    class Asleep extends FakeAudio {
      state = "suspended";
    }
    vi.stubGlobal("AudioContext", Asleep);
    vi.resetModules();
    const { play } = await import("../chime");

    play("due");

    expect(started).toHaveLength(3);
  });

  it("stays quiet where there is no audio at all", async () => {
    vi.stubGlobal("AudioContext", undefined);
    vi.resetModules();
    const { play } = await import("../chime");

    expect(() => play("filed")).not.toThrow();
  });

  it("ignores a tone it does not know", async () => {
    const { heard } = await import("../chime");

    expect(heard("filed")).toBe(true);
    expect(heard("due")).toBe(true);
    expect(heard("explosion")).toBe(false);
    expect(heard(undefined)).toBe(false);
  });

  it("keeps the two shapes distinct", async () => {
    const { play } = await import("../chime");

    play("due");
    const ticks = stopped[0] - started[0];
    started.length = 0;
    stopped.length = 0;
    play("filed");
    const rings = stopped[0] - started[0];

    expect(rings).toBeGreaterThan(ticks);
  });
});

describe("muting the chime", () => {
  beforeEach(() => {
    started.length = 0;
    FakeAudio.made = 0;
    vi.stubGlobal("AudioContext", FakeAudio);
    vi.resetModules();
  });

  it("rings unless the quiet list holds the chime", async () => {
    const { ring, heed } = await import("../chime");

    ring("done");
    const notes = started.length;
    expect(notes).toBeGreaterThan(0);

    heed(["chime"]);
    started.length = 0;
    ring("done");
    expect(started).toHaveLength(0);

    heed(["banner"]);
    ring("done");
    expect(started).toHaveLength(notes);
  });

  it("does not stop play itself, which the page calls for its own sounds", async () => {
    const { play, heed } = await import("../chime");
    heed(["chime"]);
    play("due");
    expect(started.length).toBeGreaterThan(0);
  });
});

describe("getting the audio ready", () => {
  class Asleep extends FakeAudio {
    state = "suspended";
  }
  let stop: () => void = () => {};

  const gesture = (kind: string) => window.dispatchEvent(new Event(kind));

  beforeEach(() => {
    started.length = 0;
    FakeAudio.made = 0;
    ipc.calls.length = 0;
    ipc.settings = { quiet: [] };
    vi.stubGlobal("AudioContext", Asleep);
    vi.resetModules();
  });

  afterEach(() => stop());

  it("reads the settings once and heeds a quiet chime", async () => {
    ipc.settings = { quiet: ["chime"] };
    const { prepare, ring } = await import("../chime");

    stop = prepare();
    await vi.waitFor(() => expect(ipc.calls).toEqual(["settings"]));
    await new Promise((done) => setTimeout(done, 0));
    ring("done");

    expect(started).toHaveLength(0);
  });

  it("keeps ringing when the settings cannot be read or hold no list", async () => {
    const { prepare, ring } = await import("../chime");

    ipc.settings = new Error("gone");
    stop = prepare();
    await new Promise((done) => setTimeout(done, 0));
    stop();
    ipc.settings = undefined;
    stop = prepare();
    await new Promise((done) => setTimeout(done, 0));
    ring("done");

    expect(started.length).toBeGreaterThan(0);
  });

  it("resumes a suspended context once, on either first gesture", async () => {
    const resume = vi.fn();
    class Spy extends FakeAudio {
      state = "suspended";
      resume = resume;
    }
    vi.stubGlobal("AudioContext", Spy);
    vi.resetModules();
    const { prepare } = await import("../chime");
    stop = prepare();

    gesture("keydown");
    gesture("pointerdown");
    gesture("keydown");

    expect(resume).toHaveBeenCalledOnce();
  });

  it("does not resume a context that is already running", async () => {
    const resume = vi.fn();
    class Running extends FakeAudio {
      resume = resume;
    }
    vi.stubGlobal("AudioContext", Running);
    vi.resetModules();
    const { prepare } = await import("../chime");
    stop = prepare();

    gesture("pointerdown");

    expect(resume).not.toHaveBeenCalled();
  });

  it("stops listening when cleaned up", async () => {
    const resume = vi.fn();
    class Spy extends FakeAudio {
      state = "suspended";
      resume = resume;
    }
    vi.stubGlobal("AudioContext", Spy);
    vi.resetModules();
    const { prepare } = await import("../chime");
    prepare()();

    gesture("pointerdown");

    expect(resume).not.toHaveBeenCalled();
  });
});
