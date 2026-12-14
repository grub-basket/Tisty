import { describe, expect, it } from "vitest";
import { rebasedOver } from "../ui/pageHistory";
import { recorded, type Turn, type Turns, turnOf, turnsAnew } from "../ui/pageWriter";

// A person's steps, one after the other, as the page records them.
const walked = (...texts: string[]) => {
  const turns = turnsAnew();
  for (let at = 1; at < texts.length; at += 1) recorded(turns, turnOf(texts[at - 1], texts[at]));
  return turns;
};

const taken = (text: string, turn: Turn) => {
  expect(text.slice(turn.from, turn.from + turn.added.length)).toBe(turn.added);
  return text.slice(0, turn.from) + turn.removed + text.slice(turn.from + turn.added.length);
};

// Ctrl+Z until nothing is left, the text after each step; a step that does not find its words fails.
const undoneAll = (turns: Turns, text: string) => {
  const seen: string[] = [];
  let now = text;
  for (let top = turns.undone.pop(); top; top = turns.undone.pop()) {
    now = taken(now, top);
    seen.push(now);
  }
  return seen;
};

const BASE = "alpha\n\nbeta\n\ngamma\n";

describe("rebasedOver", () => {
  it("keeps two steps on opposite sides of the change, each undone with the change intact", () => {
    const one = BASE.replace("alpha", "alpha uno");
    const two = one.replace("gamma", "gamma dos");
    const turns = walked(BASE, one, two);
    const agent = two.replace("beta", "beta agente");

    rebasedOver(turns, two, agent);

    expect(turns.undone).toHaveLength(2);
    expect(undoneAll(turns, agent)).toEqual([
      agent.replace("gamma dos", "gamma"),
      "alpha\n\nbeta agente\n\ngamma\n",
    ]);
  });

  it("shifts every step when the change comes before all of them", () => {
    const one = BASE.replace("beta", "beta uno");
    const two = one.replace("gamma", "gamma dos");
    const turns = walked(BASE, one, two);
    const agent = `intro del agente\n\n${two}`;

    rebasedOver(turns, two, agent);

    expect(undoneAll(turns, agent)).toEqual([
      `intro del agente\n\n${one}`,
      `intro del agente\n\n${BASE}`,
    ]);
    expect(turns.undone.length).toBe(0);
  });

  it("leaves every step where it is when the change comes after all of them", () => {
    const one = BASE.replace("alpha", "alpha uno");
    const two = one.replace("beta", "beta dos");
    const turns = walked(BASE, one, two);
    const before = JSON.stringify(turns.undone);
    const agent = `${two}\ncola del agente\n`;

    rebasedOver(turns, two, agent);

    expect(JSON.stringify(turns.undone)).toBe(before);
    expect(undoneAll(turns, agent)).toEqual([
      `${one}\ncola del agente\n`,
      `${BASE}\ncola del agente\n`,
    ]);
  });

  it("drops the top step the change lands in and keeps the older one that is clear of it", () => {
    const one = BASE.replace("alpha", "alpha uno");
    const two = one.replace("gamma", "gamma dos");
    const turns = walked(BASE, one, two);
    const agent = two.replace("gamma dos", "GAMMA del agente");

    rebasedOver(turns, two, agent);

    expect(turns.undone).toHaveLength(1);
    expect(undoneAll(turns, agent)).toEqual([BASE.replace("gamma", "GAMMA del agente")]);
  });

  it("drops a step in the middle and keeps the ones above and below it that are clear", () => {
    const one = BASE.replace("alpha", "alpha uno");
    const two = one.replace("beta", "beta dos");
    const three = two.replace("gamma", "gamma tres");
    const turns = walked(BASE, one, two, three);
    const agent = three.replace("beta dos", "BETA del agente");

    rebasedOver(turns, three, agent);

    expect(turns.undone).toHaveLength(2);
    expect(undoneAll(turns, agent)).toEqual([
      agent.replace("gamma tres", "gamma"),
      "alpha\n\nBETA del agente\n\ngamma\n",
    ]);
  });

  it("lets an older step that the merged change reaches go too, and keeps the one below it", () => {
    const one = BASE.replace("alpha", "alpha uno");
    const two = one.replace("beta", "beta dos");
    const three = two.replace("beta dos", "beta dos tres");
    const turns = walked(BASE, one, two, three);
    const agent = three.replace("beta dos tres", "BETA");

    rebasedOver(turns, three, agent);

    expect(undoneAll(turns, agent)).toEqual(["alpha\n\nBETA\n\ngamma\n"]);
  });

  it("carries the redo stack over the change too, after some undos", () => {
    const one = BASE.replace("alpha", "alpha uno");
    const two = one.replace("gamma", "gamma dos");
    const turns = walked(BASE, one, two);
    // Ctrl+Z once: the text is back to `one` and the step waits in the redo stack.
    const top = turns.undone.pop() as Turn;
    turns.redone.push({ from: top.from, removed: top.added, added: top.removed, at: top.at });
    const agent = one.replace("beta", "beta agente");

    rebasedOver(turns, one, agent);

    expect(turns.undone).toHaveLength(1);
    expect(turns.redone).toHaveLength(1);
    const again = turns.redone[0];
    expect(agent.slice(again.from, again.from + again.added.length)).toBe(again.added);
    const redone =
      agent.slice(0, again.from) + again.removed + agent.slice(again.from + again.added.length);
    expect(redone).toBe(agent.replace("gamma", "gamma dos"));
    expect(undoneAll(turns, agent)).toEqual(["alpha\n\nbeta agente\n\ngamma\n"]);
  });

  it("drops a redo step the change lands in, and keeps the one below it", () => {
    const one = BASE.replace("alpha", "alpha uno");
    const two = one.replace("beta", "BETA");
    const turns = walked(BASE, one, two);
    // Ctrl+Z once: the text is back to `one`; the step waits in the redo stack and holds the words "beta".
    const top = turns.undone.pop() as Turn;
    turns.redone.push({ from: top.from, removed: top.added, added: top.removed, at: top.at });
    expect(turns.redone[0].added).toBe("beta");
    const agent = one.replace("beta", "bola del agente");

    rebasedOver(turns, one, agent);

    expect(turns.redone).toHaveLength(0);
    expect(undoneAll(turns, agent)).toEqual([agent.replace("alpha uno", "alpha")]);
  });

  describe("at the edges of a step", () => {
    const base = "uno dos tres";
    const typed = "uno dos XX tres";

    it("keeps a step when the change inserts exactly at its end", () => {
      const turns = walked(base, typed);
      const [step] = turns.undone;
      const end = step.from + step.added.length;
      const agent = `${typed.slice(0, end)}YY${typed.slice(end)}`;

      rebasedOver(turns, typed, agent);

      expect(turns.undone).toHaveLength(1);
      expect(turns.undone[0].from).toBe(step.from);
      expect(undoneAll(turns, agent)).toEqual(["uno dos YYtres"]);
    });

    it("keeps a step when the change inserts exactly at its start, moved after the words", () => {
      const turns = walked(base, typed);
      const [step] = turns.undone;
      const agent = `${typed.slice(0, step.from)}YY${typed.slice(step.from)}`;

      rebasedOver(turns, typed, agent);

      expect(turns.undone).toHaveLength(1);
      expect(turns.undone[0].from).toBe(step.from + 2);
      expect(undoneAll(turns, agent)).toEqual(["uno dos YYtres"]);
    });

    it("keeps an older step whose end the change touches from below", () => {
      const one = "aaa bbb ccc";
      const two = "aaa bbb ccc ddd";
      const turns = walked(one, "aaa XX bbb ccc", "aaa XX bbb ccc ddd");
      expect(two).toContain("ddd");
      const text = "aaa XX bbb ccc ddd";
      const agent = `${text}\n\nagente\n`;

      rebasedOver(turns, text, agent);

      expect(undoneAll(turns, agent)).toEqual([
        "aaa XX bbb ccc\n\nagente\n",
        "aaa bbb ccc\n\nagente\n",
      ]);
    });
  });

  it("carries a step that only removed words, and the change after it", () => {
    const one = BASE.replace("beta\n\n", "");
    const turns = walked(BASE, one);
    expect(turns.undone[0].added).toBe("");
    const agent = `${one}\ncola\n`;

    rebasedOver(turns, one, agent);

    expect(undoneAll(turns, agent)).toEqual([`${BASE}\ncola\n`]);
  });

  it("carries a removal when the change comes before it", () => {
    const one = BASE.replace("gamma", "");
    const turns = walked(BASE, one);
    expect(turns.undone[0].added).toBe("");
    const agent = `agente\n\n${one}`;

    rebasedOver(turns, one, agent);

    expect(undoneAll(turns, agent)).toEqual([`agente\n\n${BASE}`]);
  });

  it("carries the caret of a step, at before and after, with the change", () => {
    const one = BASE.replace("beta", "beta uno");
    const at = one.indexOf("uno");
    const turns = turnsAnew();
    recorded(turns, turnOf(BASE, one, at, at + 3));
    const agent = `intro\n\n${one}`;

    rebasedOver(turns, one, agent);

    const [step] = turns.undone;
    expect(step.at).toBe(at + "intro\n\n".length);
    expect(step.after).toBe(at + 3 + "intro\n\n".length);
    expect(step.from).toBe(turnOf(BASE, one).from + "intro\n\n".length);
  });

  it("leaves a step's caret alone when the change comes after it", () => {
    const one = BASE.replace("alpha", "alpha uno");
    const at = one.indexOf("uno");
    const turns = turnsAnew();
    recorded(turns, turnOf(BASE, one, at, at + 3));

    rebasedOver(turns, one, `${one}\ncola\n`);

    expect(turns.undone[0]).toMatchObject({ at, after: at + 3 });
  });

  it("clears the text left aside and does nothing when nothing changed", () => {
    const one = BASE.replace("alpha", "alpha uno");
    const turns = walked(BASE, one);
    turns.left = "algo";
    const before = JSON.stringify(turns.undone);

    rebasedOver(turns, one, one);

    expect(turns.left).toBeUndefined();
    expect(JSON.stringify(turns.undone)).toBe(before);
  });
});
