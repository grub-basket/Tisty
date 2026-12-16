import { describe, expect, it } from "vitest";
import { literalOf } from "../ui/pageLiterals";
import { recorded, type Turn, type Turns, turnOf, turnsAnew } from "../ui/pageWriter";

// Keys typed at the end of a text, one every `gap` ms, as the page records them.
const typedAt = (turns: Turns, text: string, keys: string, start = 0, gap = 50) => {
  let now = text;
  let clock = start;
  for (const key of Array.from(keys)) {
    const turn: Turn = {
      from: now.length,
      removed: "",
      added: key,
      at: now.length,
      after: now.length + key.length,
      typed: clock,
    };
    recorded(turns, turn);
    now += key;
    clock += gap;
  }
  return now;
};

const steps = (turns: Turns) => turns.undone.map((turn) => turn.added);

const taken = (text: string, turn: Turn) => {
  expect(text.slice(turn.from, turn.from + turn.added.length)).toBe(turn.added);
  return text.slice(0, turn.from) + turn.removed + text.slice(turn.from + turn.added.length);
};

const reversed = (turn: Turn): Turn => ({
  ...turn,
  removed: turn.added,
  added: turn.removed,
});

const undoAll = (turns: Turns, text: string) => {
  let now = text;
  for (let top = turns.undone.pop(); top; top = turns.undone.pop()) {
    now = taken(now, top);
    turns.redone.push(reversed(top));
  }
  return now;
};

const redoAll = (turns: Turns, text: string) => {
  let now = text;
  for (let top = turns.redone.pop(); top; top = turns.redone.pop()) {
    now = taken(now, top);
    turns.undone.push(reversed(top));
  }
  return now;
};

describe("undo by short stretches", () => {
  it("ends a step after five words, so the sixth starts another", () => {
    const turns = turnsAnew();
    typedAt(turns, "", "uno dos tres cuatro cinco seis siete");
    expect(steps(turns)).toEqual(["uno dos tres cuatro cinco", " seis siete"]);
  });

  it("keeps four words and the start of a fifth in one step", () => {
    const turns = turnsAnew();
    typedAt(turns, "", "uno dos tres cuatro cinc");
    expect(steps(turns)).toEqual(["uno dos tres cuatro cinc"]);
  });

  it("ends a step at a comma, before the space after it", () => {
    const turns = turnsAnew();
    typedAt(turns, "", "Hola, mundo");
    expect(steps(turns)).toEqual(["Hola,", " mundo"]);
  });

  it("does not cut inside a word, and leaves the space after a stop to the next step", () => {
    const turns = turnsAnew();
    typedAt(turns, "", "Hola,");
    expect(steps(turns)).toEqual(["Hola,"]);
    typedAt(turns, "Hola,", " ");
    expect(steps(turns)).toEqual(["Hola,", " "]);
    const words = turnsAnew();
    typedAt(words, "", "palabra");
    expect(steps(words)).toEqual(["palabra"]);
  });

  it("ends a step on a pause of more than a second", () => {
    const turns = turnsAnew();
    const text = typedAt(turns, "", "hola", 0, 50);
    typedAt(turns, text, "ya", 150 + 1001, 50);
    expect(steps(turns)).toEqual(["hola", "ya"]);
    const close = turnsAnew();
    const kept = typedAt(close, "", "hola", 0, 50);
    typedAt(close, kept, "ya", 150 + 1000, 50);
    expect(steps(close)).toEqual(["holaya"]);
  });

  it("ends a step after a full-width stop", () => {
    const turns = turnsAnew();
    typedAt(turns, "", "你好，世界");
    expect(steps(turns)).toEqual(["你好，", "世界"]);
  });

  it("cuts unspaced text at twenty characters", () => {
    const turns = turnsAnew();
    typedAt(turns, "", "a".repeat(25));
    expect(steps(turns)).toEqual(["a".repeat(20), "a".repeat(5)]);
  });

  it("lets the rest of a word join a line begun under a block", () => {
    const turns = turnsAnew();
    turns.undone.push({ from: 4, removed: "", added: "\n\na", at: 4, after: 7, typed: 0 });
    typedAt(turns, "hola\n\na", "bc", 50);
    expect(steps(turns)).toEqual(["\n\nabc"]);
  });

  it("keeps an Enter step on its own", () => {
    for (const enter of ["\n\n", "\n- "]) {
      const turns = turnsAnew();
      turns.undone.push({
        from: 4,
        removed: "",
        added: enter,
        at: 4,
        after: 4 + enter.length,
        typed: 0,
      });
      typedAt(turns, `hola${enter}`, "b", 50);
      expect(steps(turns)).toEqual([enter, "b"]);
    }
    const before = turnsAnew();
    typedAt(before, "", "hola");
    recorded(before, { from: 4, removed: "", added: "\n\n", at: 4, after: 6, typed: 300 });
    expect(steps(before)).toEqual(["hola", "\n\n"]);
  });

  it("still joins keys deleted one after another", () => {
    const turns = turnsAnew();
    const text = "hola mundo";
    recorded(turns, { ...turnOf(text, "hola mund"), typed: 0 });
    recorded(turns, { ...turnOf("hola mund", "hola mun"), typed: 40 });
    recorded(turns, { ...turnOf("hola mun", "hola mu"), typed: 80 });
    expect(turns.undone).toHaveLength(1);
    expect(turns.undone[0].removed).toBe("ndo");
    expect(turns.undone[0].from).toBe(7);
  });
});

describe("one step per action", () => {
  it("types a short stretch as one step", () => {
    const turns = turnsAnew();
    const text = typedAt(turns, "", "dos palabras");
    expect(turns.undone).toHaveLength(1);
    expect(undoAll(turns, text)).toBe("");
  });

  it("records a conversion as two steps, the key as typed and then the conversion", () => {
    const turns = turnsAnew();
    const was = "hola\n\n-";
    const now = "hola\n\n- ";
    const turn: Turn = { from: 7, removed: "", added: " ", at: 7, after: 8, typed: 10 };
    const plain = literalOf(now, turn);
    expect(plain).toBe("hola\n\n\\- ");
    recorded(turns, turn, was, undefined, plain);
    expect(turns.undone).toHaveLength(2);
    expect(turns.undone[0].added).toBe("\\- ");
    expect(turns.undone[1]).toMatchObject({ from: 6, removed: "\\", added: "" });
    expect(taken(now, turns.undone[1])).toBe(plain);
  });

  it("merges the key as typed into the running group and still converts apart", () => {
    const turns = turnsAnew();
    const was = typedAt(turns, "", "ver **a*");
    const turn: Turn = { from: 8, removed: "", added: "*", at: 8, after: 9, typed: 500 };
    const next = `${was}*`;
    const plain = literalOf(next, turn);
    expect(plain).toBe("ver \\*\\*a**");
    recorded(turns, turn, was, undefined, plain);
    expect(turns.undone).toHaveLength(2);
    expect(turns.undone[0].added).toBe("ver \\*\\*a**");
    expect(taken(next, turns.undone[1])).toBe(plain);
    expect(undoAll(turns, next)).toBe("");
  });
});

describe("what the review of the conversions found", () => {
  it("leaves a tag typed long before as it is when a key is typed after it", () => {
    const turn: Turn = { from: 10, removed: "", added: ".", at: 10, after: 11, typed: 5000 };
    expect(literalOf("Hola #idea.", turn)).toBeUndefined();
  });

  it("takes a box back to its keys and then away, in two steps", () => {
    const turns = turnsAnew();
    const was = typedAt(turns, "", "[ ]");
    const turn: Turn = { from: 0, removed: "[ ]", added: "- [ ] ", at: 3, after: 6, typed: 150 };
    recorded(turns, turn, was, { text: "[ ] ", at: 4 });
    expect(turns.undone).toHaveLength(2);
    expect(undoAll(turns, "- [ ] ")).toBe("");
  });

  it("puts the caret after the keys as typed when a fence is taken back", () => {
    const turns = turnsAnew();
    const was = "``";
    const now = "```\n\n```";
    const turn: Turn = { from: 2, removed: "", added: "`\n\n```", at: 2, after: 4, typed: 10 };
    recorded(turns, turn, was, { text: "\\```", at: 4 });
    expect(turns.undone[turns.undone.length - 1]).toMatchObject({ at: 4, after: 4 });
    expect(taken(now, turns.undone[turns.undone.length - 1])).toBe("\\```");
  });

  it("takes a lone backtick after a closed code span as no conversion", () => {
    const now = "`x` y`";
    expect(literalOf(now, { from: 5, removed: "", added: "`" })).toBeUndefined();
  });

  it("keeps a full-width opening bracket in the stretch it starts", () => {
    const turns = turnsAnew();
    typedAt(turns, "", "\u5f7c\u306f\u300c\u3053\u3093");
    expect(steps(turns)).toEqual(["\u5f7c\u306f\u300c\u3053\u3093"]);
  });
});

// A small seeded generator, so the walk is the same on every run.
const seeded = (seed: number) => {
  let state = seed >>> 0;
  return () => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return state / 2 ** 32;
  };
};

const PIECES = [
  "a",
  "b",
  "z",
  "hola",
  "mundo",
  " ",
  " ",
  ",",
  ". ",
  "- ",
  "* ",
  "## ",
  "> ",
  "1. ",
  "- [ ] ",
  "**a**",
  "*a*",
  "_a_",
  "~~a~~",
  "`a`",
  "#tag ",
  "$x$",
  "[x](url)",
  "\n",
  "\n\n",
  "你好，",
  "2*3",
  "snake_case_",
  "\\#ya ",
  "~",
  "$",
  "#",
  "*",
  "_",
  "`",
];

describe("undo and redo through typed keys and conversions", () => {
  it("returns the first Markdown on undoing everything and the last on redoing", () => {
    let converted = 0;
    for (let seed = 1; seed <= 200; seed += 1) {
      const random = seeded(seed);
      const turns = turnsAnew();
      const first = random() < 0.5 ? "" : "inicio\n\n";
      let text = first;
      let clock = 0;
      const count = 5 + Math.floor(random() * 40);
      for (let at = 0; at < count; at += 1) {
        const piece = PIECES[Math.floor(random() * PIECES.length)];
        for (const key of Array.from(piece)) {
          clock += random() < 0.1 ? 1500 : 60;
          if (random() < 0.05 && text.length > first.length) {
            const was = text;
            text = text.slice(0, -1);
            recorded(turns, { ...turnOf(was, text), typed: clock }, was);
            continue;
          }
          const was = text;
          text = `${was}${key}`;
          const turn: Turn = {
            from: was.length,
            removed: "",
            added: key,
            at: was.length,
            after: text.length,
            typed: clock,
          };
          const plain = literalOf(text, turn);
          if (plain !== undefined) converted += 1;
          recorded(turns, turn, was, undefined, plain);
        }
      }
      const last = text;
      expect(undoAll(turns, last), `seed ${seed}`).toBe(first);
      expect(redoAll(turns, first), `seed ${seed}`).toBe(last);
    }
    expect(converted).toBeGreaterThan(100);
  });
});
