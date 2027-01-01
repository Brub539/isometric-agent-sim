// Herds that people move together: where the herd is, where it is to go, the way there and who stands where, as marks on
// the island. And a panel to send people to drive a herd: tap it, then tap where it should go.

import { el } from "./dom.js";
import { Model, Rows } from "./gl.js";
import { CATTLE } from "./names.js";
import { Solid, own, programs } from "./solids.js";
import { rgb } from "./theme.js";

const WIDE = 8;
const HEAD = 9; // numbers after the first and before those of each who takes part: see `plans` in the engine
const COLOURS = { herd: "#ff8c2b", way: "#ffffff", goal: "#35d07f", drives: "#3fc1ff", waits: "#c38bff" };
const NEAR = 1.2; // tiles from a tap within which an animal is meant
const HERD = 4; // tiles around it in which the others belong to it, as in the engine
const STAYS = 6000; // milliseconds for which it says what came of it

/** Why nobody goes, in the order of `Why` in the engine. */
const WHY = [
  "",
  "There are no wild cattle there any more.",
  "Moving herds together is switched off on this island.",
  "That pen is full.",
  "That is too far to drive them before dark.",
  "There is no way for cattle from here to there: water, cliffs, walls or homes are between.",
  "It gets dark soon. Ask again in the morning.",
  "It takes three people near the herd who are grown, awake, fed and well. There are fewer now.",
];

/** What the engine tells about all plans, as objects. */
export function plansOf(numbers) {
  const all = [];
  for (let at = 0; numbers && at + HEAD < numbers.length; ) {
    const [long, stage, aim, x, y, spread, u, v, n, steps] = numbers.subarray(at, at + HEAD + 1);
    const posts = Array.from({ length: n }, (_, k) => numbers.subarray(at + HEAD + 1 + 3 * k, at + HEAD + 4 + 3 * k)).map(([px, py, waits]) => [px, py, waits > 0]);
    const from = at + HEAD + 1 + 3 * n;
    const way = Array.from({ length: steps }, (_, k) => [numbers[from + 2 * k], numbers[from + 2 * k + 1]]);
    all.push({ stage, aim, herd: [x, y, spread], goal: [u, v], posts, way });
    at += long + 1;
  }
  return all;
}

const over = (least, lift) => `
void main() {
  vec3 p = point;
  p.y += ${lift};
  settle(p, facing, visible(spot.w, ${least}.0));
}`;

function ring() {
  const solid = new Solid();
  const at = (k, reach) => [reach * Math.sin((k * Math.PI) / 16), 0, reach * Math.cos((k * Math.PI) / 16)];
  for (let k = 0; k < 32; k++) if (k % 4 < 3) solid.face([at(k, 0.86), at(k, 1), at(k + 1, 1), at(k + 1, 0.86)], own());
  return solid;
}

function flag() {
  const solid = new Solid().rod([0, 0, 0], [0, 2.2, 0], [0.07, 0.05], own("#ffffff", 0.2), { sides: 6 });
  return solid.face([[0, 2.2, 0], [0, 1.3, 0], [1.1, 1.75, 0]], own()).face([[0, 2.2, 0], [1.1, 1.75, 0], [0, 1.3, 0]], own());
}

const stud = () => new Solid().ball([0, 0.2, 0], [0.5, 0.3, 0.5], own(), { sides: 8, rows: 4 });
const post = () => new Solid().rod([0, 0, 0], [0, 0.95, 0], [0.34, 0], own(), { sides: 6, caps: false });

export class Drives {
  constructor(gl) {
    this.gl = gl;
    const kind = (solid, shape) => ({ lit: programs(gl, shape, { plain: true }).lit, model: new Model(gl, solid, WIDE), rows: new Rows(WIDE) });
    this.kinds = { herd: kind(ring(), over(9, "0.0")), way: kind(stud(), over(8, "0.0")), posts: kind(post(), over(20, "0.1 * sin(time * 2.6 + spot.x)")), goal: kind(flag(), over(26, "0.0")) };
  }

  gather({ now, land, camera }) {
    const { herd, way, posts, goal } = this.kinds;
    for (const { rows } of Object.values(this.kinds)) rows.clear();
    const put = ({ rows }, x, y, high, size, colour) => camera.sees(x, y) && rows.add(x, land.at(x, y) + high, y, size, ...rgb(colour).map((c) => c / 255), 0);
    for (const plan of now.plans ?? []) {
      const [x, y, spread] = plan.herd;
      put(herd, x, y, 0.25, spread + 1.2, COLOURS.herd);
      plan.way.forEach(([u, v]) => put(way, u, v, 0.05, 0.2, COLOURS.way));
      plan.posts.forEach(([u, v, waits]) => put(posts, u, v, 0.05, 0.5, waits ? COLOURS.waits : COLOURS.drives));
      put(goal, ...plan.goal, 0, 0.8, COLOURS.goal);
    }
    for (const { model, rows } of Object.values(this.kinds)) model.load(rows, camera);
  }

  /** They are signs and no things: see `veil`. */
  draw() {}

  /** Over all there is, so that no wood or hill hides where a herd is to go. */
  veil(scene) {
    const { gl } = this;
    const all = Object.values(this.kinds).filter(({ model }) => model.copies);
    if (!all.length) return;
    gl.disable(gl.DEPTH_TEST);
    for (const { lit, model } of all) {
      lit.use({ ...scene, snowy: 0 });
      model.draw(scene);
    }
    gl.enable(gl.DEPTH_TEST);
  }
}

/** The wild herd under a place on the island: its middle and how many it has, or null. */
export function herdAt(now, [x, y]) {
  const all = [];
  for (let a = 0; a < now.ax.length; a++)
    if (now.akind[a] === CATTLE && now.afood[a] > 0 && !(now.aowner?.[a] >= 0)) all.push([Math.hypot(now.ax[a] - x, now.ay[a] - y), a]);
  const nearest = all.reduce((best, one) => (one[0] < best[0] ? one : best), [NEAR, -1])[1];
  if (nearest < 0) return null;
  const at = [now.ax[nearest], now.ay[nearest]];
  return { at, many: all.filter(([, a]) => Math.hypot(now.ax[a] - at[0], now.ay[a] - at[1]) < HERD).length };
}

/** The panel. `send(x, y, t)` answers what the engine says. */
export class Driving {
  constructor(box, send) {
    Object.assign(this, { box, send, herd: null, picks: false });
    this.word = el("p", { role: "status" });
    this.go = el("button", { class: "act", onclick: () => this.pick() }, "Drive them…");
    this.leave = el("button", { onclick: () => this.offer(null) }, "Cancel");
    box.replaceChildren(this.word, el("div", {}, this.go, this.leave));
    this.offer(null);
  }

  /** Somebody tapped a herd, or something else. */
  offer(herd) {
    clearTimeout(this.ends);
    Object.assign(this, { herd, picks: false });
    this.show(herd && `${herd.many > 1 ? `${herd.many} wild cattle` : "A wild cow"}. People nearby can drive ${herd.many > 1 ? "them" : "it"} together.`, true);
  }

  show(text, asks) {
    this.box.hidden = !text;
    this.word.textContent = text || "";
    this.go.hidden = !asks;
    this.leave.hidden = !this.herd;
  }

  pick() {
    this.picks = true;
    this.show("Now tap where they should go: into a pen, or to any open ground.", false);
  }

  /** A tap on tile t while it waits for where to go. */
  async to(t) {
    const { at } = this.herd;
    Object.assign(this, { herd: null, picks: false });
    if (t === null || t < 0) return this.show("Tap a place on the island.", false);
    const answer = await this.send(...at, t);
    this.show(answer > 0 ? "They are on their way. Orange: the herd. Blue: who drives it. Purple: who waits at the end. Green flag: where it goes." : WHY[-answer - 1] || "They can't do that now.", false);
    this.ends = setTimeout(() => this.offer(null), (answer > 0 ? 2.5 : 1) * STAYS);
  }
}
