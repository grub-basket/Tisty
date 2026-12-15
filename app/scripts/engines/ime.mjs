const INITIAL = [..."ㄱㄲㄴㄷㄸㄹㅁㅂㅃㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎ"];
const MEDIAL = [..."ㅏㅐㅑㅒㅓㅔㅕㅖㅗㅘㅙㅚㅛㅜㅝㅞㅟㅠㅡㅢㅣ"];
const FINAL = ["", ..."ㄱㄲㄳㄴㄵㄶㄷㄹㄺㄻㄼㄽㄾㄿㅀㅁㅂㅄㅅㅆㅇㅈㅊㅋㅌㅍㅎ"];
const FIRST = 0xac00;
const SYLLABLES = 11172;
const PROCESSED = 229;

const syllableOf = ({ initial, medial, final = "" }) =>
  String.fromCharCode(FIRST + (INITIAL.indexOf(initial) * 21 + MEDIAL.indexOf(medial)) * 28 + FINAL.indexOf(final));

const shownOf = (open) => (open.medial ? syllableOf(open) : open.initial);

const jamoOf = (syllable) => {
  const at = syllable.charCodeAt(0) - FIRST;
  if (at < 0 || at >= SYLLABLES) return [syllable];
  const final = FINAL[at % 28];
  return [INITIAL[Math.floor(at / 588)], MEDIAL[Math.floor((at % 588) / 28)], ...(final ? [final] : [])];
};

export const hangulSteps = (word) => {
  const steps = [];
  let open = null;
  const grew = (now) => {
    open = now;
    steps.push({ set: shownOf(open) });
  };
  const confirmed = (done, now) => {
    open = now;
    steps.push({ commit: done, set: shownOf(open) });
  };
  for (const jamo of [...word].flatMap(jamoOf)) {
    const vowel = MEDIAL.includes(jamo);
    if (!vowel && !INITIAL.includes(jamo)) throw new Error(`${jamo} is not a jamo the Korean steps type`);
    if (!open) grew(vowel ? { medial: jamo } : { initial: jamo });
    else if (vowel && open.final) confirmed(syllableOf({ ...open, final: "" }), { initial: open.final, medial: jamo });
    else if (vowel && !open.medial) grew({ ...open, medial: jamo });
    else if (!vowel && open.medial && !open.final) grew({ ...open, final: jamo });
    else confirmed(shownOf(open), vowel ? { medial: jamo } : { initial: jamo });
  }
  return steps;
};

const nativeIme = async (page) => {
  const link = await page.context().newCDPSession(page);
  const text = (said) => ({ text: said, selectionStart: said.length, selectionEnd: said.length });
  return {
    set: (said) => link.send("Input.imeSetComposition", text(said)),
    commit: (said) => link.send("Input.insertText", { text: said }),
    cancel: () => link.send("Input.imeSetComposition", text("")),
  };
};

const stagedIme = (frame) => ({
  set: (said) => frame.evaluate(staged, ["set", said]),
  commit: (said) => frame.evaluate(staged, ["commit", said]),
  cancel: () => frame.evaluate(staged, ["cancel", ""]),
});

// Runs in the sheet's frame: WebKit has no protocol for an input method, so its events and edits are made by hand.
function staged([what, said]) {
  const sheet = document.querySelector(".page");
  const held = (window.stagedComposition ??= { open: null });
  const send = (event) => sheet.dispatchEvent(event);
  const input = (type, data) =>
    send(new InputEvent(type, { inputType: "insertCompositionText", data, isComposing: true, bubbles: true }));
  const begun = () => {
    const range = document.getSelection().getRangeAt(0);
    let node = range.startContainer;
    let at = range.startOffset;
    if (node.nodeType !== Node.TEXT_NODE) {
      const first = document.createTreeWalker(node.childNodes[at] ?? node, NodeFilter.SHOW_TEXT).nextNode();
      node = first ?? node.appendChild(document.createTextNode(""));
      at = 0;
    }
    send(new CompositionEvent("compositionstart", { data: "", bubbles: true }));
    held.open = { node, at, length: 0 };
  };
  const written = (data) => {
    if (!held.open) begun();
    const one = held.open;
    send(new CompositionEvent("compositionupdate", { data, bubbles: true }));
    input("beforeinput", data);
    one.node.replaceData(one.at, one.length, data);
    one.length = data.length;
    document.getSelection().collapse(one.node, one.at + one.length);
    input("input", data);
  };
  const ended = (data) => {
    held.open = null;
    send(new CompositionEvent("compositionend", { data, bubbles: true }));
  };
  if (what === "set") return written(said);
  if (what === "commit") {
    written(said);
    return ended(said);
  }
  if (!held.open) return;
  written("");
  ended("");
}

const isChromium = (page) => page.context().browser()?.browserType().name() === "chromium";

const keyTaken = (frame, name, composing = true) =>
  frame.evaluate(
    ([said, code, inside]) => {
      const target = document.activeElement ?? document.body;
      const init = { key: said, keyCode: code, bubbles: true, cancelable: true };
      target.dispatchEvent(new KeyboardEvent("keydown", { ...init, isComposing: inside }));
      target.dispatchEvent(new KeyboardEvent("keyup", init));
    },
    [name, PROCESSED, composing],
  );

export const imeOn = async (page, frame) => {
  const drive = isChromium(page) ? await nativeIme(page) : stagedIme(frame);
  const stepped = (step) =>
    Promise.all([
      ...(step.commit === undefined ? [] : [drive.commit(step.commit)]),
      ...(step.set === undefined ? [] : [drive.set(step.set)]),
    ]);
  const run = async (steps, after) => {
    for (const [at, step] of steps.entries()) {
      await keyTaken(frame, "Process");
      await stepped(step);
      await after?.(step, at);
    }
  };
  return { ...drive, key: (name, composing) => keyTaken(frame, name, composing), stepped, run };
};
