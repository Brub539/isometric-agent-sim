// How much a village takes on at each stage of its growth, among the settings of the world: the engine's table
// (constants/stages.rs) and a way to change each number on the island as it lives.

import { el } from "./dom.js";

/** By how many grown people live in a place, and what is counted there, in the order of the engine's table. */
export const AT_SIZE = ["Under 8 grown people", "8 to 11", "12 to 24", "25 to 49", "50 to 99", "100 and more"];
export const COUNTED = [
  "Fields of six beds",
  "Homes",
  "Homes being built at once",
  "Pieces of wall",
  "Pens",
  "Granaries",
  "Charcoal pits",
  "Smithies",
  "Watchtowers",
];
const MOST = 999;
const by = (most) => (most < 20 ? 1 : most < 60 ? 5 : 10);

export class Growing {
  /** A panel among the settings: see settings.js. `act`: more(...calls), ask(...call), build(call). */
  constructor(act) {
    Object.assign(this, { act, box: el("div", { class: "limits" }), on: true, size: 2, changed: new Map() });
    this.word = el("p", { role: "status" });
    this.off = el("button", { onclick: () => this.switch(!this.on) });
    this.usual = el("button", { onclick: () => this.reset() }, "Proposed numbers");
    this.sizes = el("select", { "aria-label": "Size of the village", onchange: () => ((this.size = this.sizes.selectedIndex), this.show()) }, ...AT_SIZE.map((name, k) => el("option", {}, k ? `${name} grown people` : name)));
    this.list = el("ul");
    this.box.replaceChildren(el("div", { role: "group", "aria-label": "What a village takes on" }, this.off, this.usual), this.word, this.sizes, el("div", { class: "rows" }, this.list));
    this.sizes.selectedIndex = this.size;
  }

  look = async () => {
    if (!(await this.act.more(["stages"]))) return;
    const numbers = this.act.ask("stages");
    if (!numbers) return;
    this.table = AT_SIZE.map((_, s) => COUNTED.map((_, k) => [0, 1].map((now) => numbers[2 * (s * COUNTED.length + k) + now])));
    this.show();
  };

  show() {
    this.off.textContent = this.on ? "Switch these off" : "Switch these on";
    this.off.setAttribute("aria-pressed", String(!this.on));
    this.usual.disabled = !this.changed.size;
    this.word.textContent = this.on ? "A village at its limit begins no more of that kind. Fields beyond it go wild. How many homes a village can have is up to its center." : "Off: a village of any size begins whatever its people like.";
    this.list.replaceChildren(...this.table[this.size].map(([, most], k) => this.row(k, most)));
  }

  row(k, most) {
    const less = Math.max(0, most - by(most - 1));
    const more = most + by(most);
    const step = (to, sign, says) => el("button", { "aria-label": `${says}: ${COUNTED[k].toLowerCase()}`, disabled: this.on && to !== most && to <= MOST ? undefined : "", onclick: () => this.set(this.size, k, to) }, sign);
    return el("li", {}, el("span", {}, COUNTED[k]), step(less, "−", "Fewer"), el("b", {}, this.on ? String(most) : "any"), step(more, "+", "More"));
  }

  async set(size, k, most) {
    this.changed.set(`${size},${k}`, [size, k, most]);
    await this.act.build(["stage_most", size, k, most]);
    await this.look();
  }

  async reset() {
    for (const [size, k] of this.changed.values()) await this.act.build(["stage_most", size, k, this.table[size][k][0]]);
    this.changed.clear();
    await this.look();
  }

  async switch(on) {
    this.on = on;
    await this.act.build(["staging", on ? 1 : 0]);
    await this.look();
  }

  /** On a new island everything is as it was set on the last. */
  again = async () => {
    for (const line of this.changed.values()) await this.act.build(["stage_most", ...line]);
    if (!this.on) await this.act.build(["staging", 0]);
    if (this.table) await this.look();
  };
}
