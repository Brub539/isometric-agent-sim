// How many people can be in or at a thing at once, for whoever watches: the engine's table (constants/limits.rs), a way
// to change each number on the island as it lives, and what is taken by now where somebody taps.

import { el } from "./dom.js";
import { BUILDINGS, PLANNED } from "./grid.js";

/** What people use today, in the order of the engine's table, and how it is spoken of when it is tapped. */
export const LIMITS = [
  ["In a windbreak", "Windbreak"],
  ["In a hut", "Hut"],
  ["In a house", "House"],
  ["In a store", "Store"],
  ["On one bed of a field", "Field bed"],
  ["On a whole field", "Field"],
  ["At a wild plant", "Wild plant"],
  ["At food on the ground", "Food on the ground"],
  ["Cutting the trees of a square", "Trees"],
  ["Cutting stone at one place", "Rock"],
  ["Digging ore at one vein", "Iron"],
  ["Building a windbreak or hut", "Building site"],
  ["Building a house", "Building site"],
  ["Raising a piece of wall", "Wall"],
  ["Drinking at one square of shore", "Shore"],
  ["Around a fire", "Fire"],
];
const MOST = 16; // the engine keeps no more places at one thing than that
const INSIDE = 4; // so many of the first are about who is in a building

/** The limits as the engine tells of them: proposed, in force, and for what is planned inside and at work. */
export function limitsOf(numbers) {
  const pair = (k) => [numbers[2 * k], numbers[2 * k + 1]];
  return {
    today: LIMITS.map(([name], k) => ({ name, proposed: pair(k)[0], most: pair(k)[1] })),
    planned: BUILDINGS.slice(PLANNED).map(({ name }, k) => ({ name, inside: pair(LIMITS.length + k)[0], work: pair(LIMITS.length + k)[1] })),
  };
}

/** One line about a tapped thing, or null. */
export function aboutPlaces(places) {
  if (!places) return null;
  const [what, taken, most] = places;
  const free = most - taken;
  const said = what < INSIDE ? `${taken} inside, room for ${most}` : `${taken} of ${most} places taken`;
  return `${LIMITS[what][1]}: ${said}${free <= 0 ? ", full" : ""}`;
}

export class Limiting {
  /** `box`: where the panel goes. `button` opens and closes it. `act`: more(...calls), ask(...call), build(call). */
  constructor(box, button, act) {
    Object.assign(this, { box, button, act, on: false, limited: true, changed: new Map() });
    this.word = el("p", { role: "status" });
    this.off = el("button", { onclick: () => this.switch(!this.limited) });
    this.usual = el("button", { onclick: () => this.reset() }, "Proposed numbers");
    this.list = el("ul");
    this.later = el("ul", { class: "later" });
    const plans = el("details", {}, el("summary", {}, "Planned buildings"), this.later);
    box.replaceChildren(el("div", { role: "group", "aria-label": "Limits" }, this.off, this.usual), this.word, el("div", { class: "rows" }, this.list, plans));
    button.onclick = () => this.open(!this.on);
    this.open(false);
  }

  open(on) {
    this.on = on;
    this.box.hidden = !on;
    document.body.classList.toggle("limiting", on);
    this.button.setAttribute("aria-pressed", String(on));
    if (on) this.look();
  }

  async look() {
    if (!(await this.act.more(["limits"]))) return;
    const numbers = this.act.ask("limits");
    if (!numbers) return;
    const { today, planned } = limitsOf(numbers);
    this.today = today;
    this.off.textContent = this.limited ? "Switch limits off" : "Switch limits on";
    this.off.setAttribute("aria-pressed", String(!this.limited));
    this.usual.disabled = !this.changed.size;
    this.word.textContent = this.limited ? "The most people at once. Small children always fit in with their family." : "Limits are off: any number of people crowd onto one thing.";
    this.list.replaceChildren(...today.map((limit, k) => this.row(limit, k)));
    this.later.replaceChildren(...planned.map(({ name, inside, work }) => el("li", {}, el("span", {}, name), el("b", {}, [inside && `${inside} inside`, `${work} at work`].filter(Boolean).join(", ")))));
  }

  row({ name, most }, k) {
    const step = (by, sign, says) => el("button", { "aria-label": `${says}: ${name.toLowerCase()}`, disabled: this.limited && most + by >= 1 && most + by <= MOST ? undefined : "", onclick: () => this.set(k, most + by) }, sign);
    return el("li", {}, el("span", {}, name), step(-1, "−", "One fewer"), el("b", {}, this.limited ? most || "any" : "any"), step(1, "+", "One more"));
  }

  async set(k, most) {
    this.changed.set(k, most);
    await this.act.build(["limit", k, most]);
    await this.look();
  }

  async reset() {
    for (const k of this.changed.keys()) await this.act.build(["limit", k, this.today[k].proposed]);
    this.changed.clear();
    await this.look();
  }

  async switch(on) {
    this.limited = on;
    await this.act.build(["limiting", on ? 1 : 0]);
    await this.look();
  }

  /** On a new island everything is as it was set on the last. */
  async again() {
    for (const [k, most] of this.changed) await this.act.build(["limit", k, most]);
    if (!this.limited) await this.act.build(["limiting", 0]);
    if (this.on) await this.look();
  }
}
