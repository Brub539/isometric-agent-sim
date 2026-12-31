// The grid on the island, for whoever watches: which squares are free for a building, why one is not, and a way to
// put it there. The engine decides, by the same rules as for people.

import { el } from "./dom.js";
import { BUILDINGS, MARKS, PLANNED, judged, large, mark, painted, say, table } from "./grid.js";
import { SHAPES } from "./shaping.js";

const AGAIN = 12; // ticks after which the squares are asked for anew
const ANY = 4; // ways for a door: whichever suits the place
const WAYS = ["any side", "south", "east", "north", "west"]; // as the island lies at first: +y is towards whoever looks
const TAKEN = new Set([5, 6, 7]); // reasons that stand there and can be taken away

export class Placing {
  /** `box`: where the panel goes. `button`: opens and closes it. `act`: more(...calls), ask(...call), build(call), shape(what, t). */
  constructor(box, button, act, closed) {
    Object.assign(this, { box, button, act, closed, on: false, what: 2, way: ANY, place: null, tick: -Infinity, version: 0 });
    const option = (k) => el("option", { value: k }, BUILDINGS[k].name);
    const all = [...BUILDINGS.keys()];
    this.choose = el("select", { "aria-label": "Building", onchange: () => this.pick(+this.choose.value) });
    this.choose.append(el("optgroup", { label: "Built today" }), el("optgroup", { label: "Planned" }));
    all.forEach((k) => this.choose.children[k < PLANNED ? 0 : 1].append(option(k)));
    this.choose.value = this.what;
    this.turn = el("button", { onclick: () => this.pick(this.what, (this.way + 1) % 5) });
    this.put = el("button", { class: "act", onclick: () => this.does() });
    this.word = el("p", { role: "status" });
    const key = [["fits", "It fits here"], ["room", "Free, too little room"], ["taken", "Taken"], ["unfit", "Won't carry it"]];
    this.key = el("ul", {}, ...key.map(([name, text]) => el("li", { class: name }, text)));
    box.replaceChildren(el("div", { role: "group", "aria-label": "Place a building" }, this.choose, this.turn, this.put), this.word, this.key);
    button.onclick = () => this.open(!this.on);
    this.open(false);
  }

  open(on) {
    Object.assign(this, { on, place: null, squares: null, tick: -Infinity });
    this.box.hidden = !on;
    document.body.classList.toggle("placing", on);
    this.button.setAttribute("aria-pressed", String(on));
    this.version++;
    if (on) this.pick(this.what);
    else this.closed();
  }

  /** Trees are cut short while the grid shows on the island. */
  get low() {
    return this.on;
  }

  get building() {
    return this.sizes?.[this.what] ?? { ...BUILDINGS[this.what], size: BUILDINGS[this.what].sizes[0] };
  }

  /** Another building, or the same turned. */
  async pick(what, way = this.way) {
    Object.assign(this, { what, way });
    this.turn.textContent = way === ANY ? "Turn" : `Door ${WAYS[way + 1]}`;
    this.turn.setAttribute("aria-label", `Door to ${WAYS[(way + 1) % 5]}. Tap to turn`);
    const { t } = this.place ?? {};
    await this.look(true);
    if (t !== undefined) return this.judge(t);
    this.tell(null);
  }

  /** After every look at the island. Asks for the squares again now and then, or at once. */
  async look(now, tick = this.tick) {
    if (!this.on || (!now && tick - this.tick < AGAIN && tick >= this.tick)) return;
    this.tick = tick;
    const { what, way } = this;
    const call = ["squares", what, way];
    if (!(await this.act.more(call, ["sizes"])) || !this.on || what !== this.what || way !== this.way) return;
    [this.squares, this.sizes] = [this.act.ask(...call), table(this.act.ask("sizes"))];
    this.paint();
  }

  /** The picture of the squares for the ground: see terrain.js. */
  paint() {
    if (!this.squares) return;
    this.picture = painted(this.squares);
    const { place } = this;
    if (place) mark(this.picture, place, this.act.width(), place.fits ? MARKS.good : MARKS.bad, place.fits && this.building.door);
    this.version++;
  }

  /** What a tap on tile t comes to. */
  async judge(t) {
    const call = ["judge", this.what, t, this.way];
    if (!(await this.act.more(call)) || !this.on) return;
    this.place = { t, ...judged(this.act.ask(...call), this.act.width()) };
    this.tell(this.place);
    this.paint();
  }

  tell(place, text) {
    const { building } = this;
    const free = `Tap a square to see whether a ${building.name.toLowerCase()} fits. It takes ${large(building.size)}.`;
    this.word.textContent = text ?? (place ? say(building, place) : free);
    const away = place && !place.fits && TAKEN.has(place.why);
    this.put.textContent = away ? "Take away" : "Put here";
    this.put.disabled = !place || (!place.fits && !away);
  }

  /** Puts the building where it was judged to fit, or takes away what stands there. */
  async does() {
    const { place, what, building } = this;
    if (!place) return;
    const done = place.fits ? await this.act.build(["put_up", what, place.t, place.way]) : await this.act.shape(SHAPES.Clear, place.tile);
    this.place = null;
    const failed = place.fits ? "Somebody was faster: that place is taken by now." : "Somebody lives there, so it stays.";
    const good = place.fits ? `The ${building.name.toLowerCase()} stands.` : "It is gone.";
    this.tell(null, done ? `${good} Tap another square.` : failed);
    await this.look(true);
  }
}
