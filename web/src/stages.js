// How much a village may have, and what it takes to move on to the next stage, among the settings of the world: the engine's tables
// (constants/earned.rs and constants/rise.rs) and a way to change each number on the island as it lives.

import { el } from "./dom.js";
import { GROWN_TO, OPENINGS } from "./names.js";

/** What there is a limit on, and what can raise one, in the order of the engine's tables. */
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
export const UPGRADES = [...OPENINGS, "Hall", "Stewards' room", "Storeroom", "Workshop", "Cellar", "Sleeping loft", "Tower", "Vault"];
const START = UPGRADES.length;
const CEILING = START + 1;
const HOMES = 1; // what each room of the center adds stands in its own table
/** What it takes to get to a stage, in the order of the engine's table (constants/rise.rs), and by how much a press changes it. */
export const ASKED = ["Grown people", "Hall and its rooms", "Rooms of stone", "Upgrades it has, %"];
const ASKS_BY = [1, 1, 1, 10];
const ASKS_MOST = [999, 8, 8, 100];
const MOST = 999;
const by = (most) => (most < 20 ? 1 : most < 60 ? 5 : 10);

export class Growing {
  /** A panel among the settings: see settings.js. `act`: more(...calls), ask(...call), build(call). */
  constructor(act) {
    Object.assign(this, { act, box: el("div", { class: "limits" }), on: true, kind: 0, stage: 2, changed: new Map() });
    this.word = el("p", { role: "status" });
    this.off = el("button", { onclick: () => this.switch(!this.on) });
    this.usual = el("button", { onclick: () => this.reset() }, "Reset");
    this.kinds = el("select", { "aria-label": "What there is a limit on", onchange: () => ((this.kind = this.kinds.selectedIndex), this.show()) }, ...COUNTED.map((name) => el("option", {}, name)));
    this.stages = el("select", { "aria-label": "Stage of the village", onchange: () => ((this.stage = this.stages.selectedIndex + 1), this.show()) }, ...GROWN_TO.slice(1).map((name) => el("option", {}, `To become a ${name.toLowerCase()}`)));
    this.list = el("ul");
    this.asked = el("ul");
    this.box.replaceChildren(el("div", { role: "group", "aria-label": "What a village takes on" }, this.off, this.usual), this.word, this.kinds, el("div", { class: "rows" }, this.list), this.stages, el("div", { class: "rows" }, this.asked));
    this.stages.selectedIndex = this.stage - 1;
  }

  look = async () => {
    if (!(await this.act.more(["earned"], ["stage_asks"]))) return;
    const pairs = (numbers, rows, each) => rows.map((_, r) => Array.from({ length: each }, (_, k) => [0, 1].map((now) => numbers[2 * (r * each + k) + now])));
    const [earned, asks] = [this.act.ask("earned"), this.act.ask("stage_asks")];
    if (!earned || !asks) return;
    this.earned = pairs(earned, COUNTED, CEILING + 1);
    this.asks = pairs(asks, GROWN_TO, ASKED.length);
    this.show();
  };

  show() {
    this.off.textContent = this.on ? "Turn off" : "Turn on";
    this.off.setAttribute("aria-pressed", String(!this.on));
    this.usual.disabled = !this.changed.size;
    this.word.textContent = this.on ? "Only upgrades raise a limit" : "No limits";
    const limits = this.earned[this.kind];
    const adds = UPGRADES.map((name, k) => [name, k]).filter(([, k]) => limits[k].some(Boolean));
    const line = (name, what) => this.row(name, limits[what][1], by, MOST, ["earn", this.kind, what]);
    const homes = this.kind === HOMES ? [el("li", {}, "Each room of the hall adds some")] : [];
    this.list.replaceChildren(...(this.kind === HOMES ? homes : [line("At the start", START), ...adds.map(([name, k]) => line(`${name} adds`, k))]), line("At most", CEILING));
    this.asked.replaceChildren(...this.asks[this.stage].map(([, much], k) => this.row(ASKED[k], much, () => ASKS_BY[k], ASKS_MOST[k], ["stage_ask", this.stage, k])));
  }

  row(name, much, by, most, call) {
    const step = (to, sign, says) => el("button", { "aria-label": `${says}: ${name.toLowerCase()}`, disabled: this.on && to !== much && to <= most ? undefined : "", onclick: () => this.set(call, to) }, sign);
    return el("li", {}, el("span", {}, name), step(Math.max(0, much - by(much - 1)), "−", "Fewer"), el("b", {}, String(much)), step(Math.min(most, much + by(much)), "+", "More"));
  }

  async set(call, much) {
    this.changed.set(String(call), [...call, much]);
    await this.act.build([...call, much]);
    await this.look();
  }

  async reset() {
    for (const [call, row, k] of this.changed.values()) await this.act.build([call, row, k, (call === "earn" ? this.earned : this.asks)[row][k][0]]);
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
    for (const line of this.changed.values()) await this.act.build(line);
    if (!this.on) await this.act.build(["staging", 0]);
    if (this.earned) await this.look();
  };
}
