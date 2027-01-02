// Tools for whoever watches: to put a wall into a river, dig a ditch, heap up a bank or set pillars, and to read
// what the ground of a plot carries. The island takes it as if people had done it.

import { el } from "./dom.js";
import { FRESH, SEA } from "./names.js";

/** Each tool, and what the engine calls what it does. */
export const SHAPES = { Wall: 0, Dig: 1, Raise: 2, Pillars: 3, Clear: 4 };
/** What needs how many firm patches of 16, as in the engine. */
const NEEDS = [[16, "a full house"], [12, "a hut or a tower"], [8, "a windbreak or a field"]];

const SAYS = {
  Wall: "Tap a river to block it.",
  Dig: "Tap land to lower it.",
  Raise: "Tap land or water to raise it.",
  Pillars: "Tap water to build over it.",
  Clear: "Tap what you made to remove it.",
};
const REFUSED = {
  Wall: "No wall fits there.",
  Dig: "Can't dig here.",
  Raise: "Can't raise this.",
  Pillars: "Too far from land.",
  Clear: "Nothing to remove.",
};

export class Shaping {
  /** `box`: where the tools go. `closed` is called when they close. */
  constructor(box, closed) {
    Object.assign(this, { box, closed, tool: null });
    this.tools = Object.keys(SHAPES).map((name) => el("button", { onclick: () => this.choose(name) }, name));
    this.word = el("p", { role: "status" });
    box.replaceChildren(el("div", { role: "group", "aria-label": "Shape the land" }, ...this.tools), this.word);
    this.choose(null);
  }

  open(on) {
    this.choose(on ? "Wall" : null);
  }

  choose(name) {
    this.tool = name;
    this.box.hidden = !name;
    for (const b of this.tools) b.setAttribute("aria-pressed", String(b.textContent === name));
    if (name) this.word.textContent = SAYS[name];
    else this.closed();
  }

  /** Says what came of a tap on tile t, and what the ground carries now: see `shape` in beside.js. */
  tell(t, land, { done, firm }) {
    const { tool } = this;
    this.word.textContent = [!done && REFUSED[tool], done && tool === "Wall" ? "Blocked." : carries(firm, land, t), done && tool === "Dig" && above(land, t)]
      .filter(Boolean)
      .join(" ");
  }
}

/** How far tile t still lies above the nearest river, in words, or nothing where there is none near. */
function above({ width: w, level, kind }, t) {
  if (kind[t] === FRESH) return "Water runs in.";
  let [near, far] = [-1, 9];
  for (let n = 0; n < kind.length; n++) {
    const away = Math.abs((n % w) - (t % w)) + Math.abs(((n / w) | 0) - ((t / w) | 0));
    if (kind[n] === FRESH && away < far) [near, far] = [n, away];
  }
  if (near < 0) return "";
  const steps = level[t] - level[near];
  return steps > 0 ? `${steps} above water.` : "Deep enough for water.";
}

/** What the ground on tile t carries, in words. */
function carries(firm, land, t) {
  const wet = [SEA, FRESH].includes(land.kind[t]) && firm === 0;
  if (wet) return "Open water: needs pillars.";
  const best = NEEDS.find(([least]) => firm >= least);
  return best ? `Carries ${best[1]}.` : "Too soft to build on.";
}
