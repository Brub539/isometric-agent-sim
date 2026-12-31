// Tools for whoever watches: to put a wall into a river, dig a ditch, heap up a bank or set pillars, and to read
// what the ground of a plot carries. The island takes it as if people had done it.

import { el } from "./dom.js";
import { FRESH, SEA } from "./names.js";

/** Each tool, and what the engine calls what it does. */
const SHAPES = { Wall: 0, Dig: 1, Raise: 2, Pillars: 3, House: 5, Clear: 4 };
/** What needs how many firm patches of 16, as in the engine. */
const NEEDS = [[16, "a full house"], [12, "a hut or a tower"], [8, "a windbreak or a field"]];

const SAYS = {
  Wall: "Tap a river to wall it off. The water looks for another way.",
  Dig: "Tap land to dig it one step lower. Water runs into a ditch that joins a river.",
  Raise: "Tap land to heap it one step higher, or a river to fill it in.",
  Pillars: "Tap water or a soft shore to set a floor on pillars.",
  House: "Tap a plot. A full house needs all 16 patches firm, a hut 12, a windbreak 8.",
  Clear: "Tap something you made to take it away again.",
};
const REFUSED = {
  Wall: "No wall fits there.",
  Dig: "That can't be dug: it is water, rock or built on, or as low as it goes.",
  Raise: "That can't be raised: a building or a cliff is in the way.",
  Pillars: "Pillars reach only one plot out from land, or from another floor.",
  House: "No home fits here.",
  Clear: "There is nothing to clear on that plot.",
};

export class Shaping {
  /** `box`: where the tools go. `button`: opens and closes them. `closed` is called when they close. */
  constructor(box, button, engine, closed) {
    Object.assign(this, { box, button, engine, closed, tool: null });
    this.tools = Object.keys(SHAPES).map((name) => el("button", { onclick: () => this.choose(name) }, name));
    this.word = el("p", { role: "status" });
    box.replaceChildren(el("div", { role: "group", "aria-label": "Shape the land" }, ...this.tools), this.word);
    button.onclick = () => this.choose(this.tool ? null : "Wall");
    this.choose(null);
  }

  choose(name) {
    this.tool = name;
    this.box.hidden = !name;
    document.body.classList.toggle("shaping", !!name);
    this.button.setAttribute("aria-pressed", String(!!name));
    for (const b of this.tools) b.setAttribute("aria-pressed", String(b.textContent === name));
    if (name) this.word.textContent = SAYS[name];
    else this.closed();
  }

  /** A tap on tile t. True if the island allowed it: then it has to be looked at anew before `tell`. */
  use(t) {
    return this.engine.shape(SHAPES[this.tool], t);
  }

  /** Says what came of it, and what the ground carries now. */
  tell(t, land, done) {
    const { tool } = this;
    const firm = this.engine.firm(t);
    this.word.textContent = [!done && REFUSED[tool], done && tool === "Wall" ? "The water looks for its way now." : carries(firm, land, t), done && tool === "Dig" && above(land, t)]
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
  return steps > 0 ? `Still ${steps} ${steps > 1 ? "steps" : "step"} above the water.` : "Deep enough for water, once the ditch reaches it.";
}

/** What the ground on tile t carries, in words. */
function carries(firm, land, t) {
  const wet = [SEA, FRESH].includes(land.kind[t]) && firm === 0;
  if (wet) return "Open water: 0 of 16 patches are firm, so nothing can stand here without pillars.";
  const best = NEEDS.find(([least]) => firm >= least);
  return `${firm} of 16 patches are firm: ${best ? `enough for ${best[1]}` : "too few for any building"}.`;
}
