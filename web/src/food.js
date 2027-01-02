// Food that lies on the ground, is stored at a home or passes from hand to hand. A little is a small heap. More of it
// stands in baskets, and dry grain in sacks and sheaves, beside the home of whoever's it is. The more there is, the more
// of them stand there: none of them ever grows.

import { Model, Rows } from "./gl.js";
import { COPY, OF_STRAW, STANDING, Solid, around, made, own, programs } from "./solids.js";
import { clings, swims } from "./fish.js";
import { FRESH } from "./names.js";
import { outside, seen } from "./room.js";
import { chance, mix, rgb } from "./theme.js";

/** What each of the eight looks of plant bears. */
export const FRUIT = [
  "#c8625a", "#6688c4", "#d3a650", "#8f7dc0", "#a5bf62", "#d98d76", "#e6e6e2", "#5aa89c",
];
const MEAT = "#b8434a";
const FISH = "#a9bcc6";
/** The colour of food by its look, from 0 to 1. The last are meat and fish. */
export const FOOD = [...FRUIT, MEAT, FISH].map((hex) => rgb(hex).map((c) => c / 255));
const GRAIN = [0.89, 0.7, 0.26]; // the colour of dry grain
const SIZE = 0.17; // of a heap that holds one unit of biomass, in tiles
const HEAPED = 2; // biomass from which on it is no heap any more, but stands in baskets or sacks
const LYING = [4, 5]; // biomass for each of those on open ground, and how many there are at most
const HUNG = 6; // biomass up to which all that a home has hangs under its eaves, see doors.js
const [HALF_FULL, EACH] = [12, 2]; // a home with so much more has this many of them, and one with three times as much twice as many
export const MOST = 12; // at one home, however much it has
const LARGE = 0.94; // of the measures below
const STEP = 0.215; // tiles between two of them
const UP = 0.14; // how high one lies on two others
const WIDE = 0.1; // tiles from the middle of one to its side
export const STOOD = 0.1; // the same as others see it who go around them
const REACH = 1.4; // tiles from the eaves within which they stand
const FRONT = [0.25, 0.2, 0.62]; // tiles behind and before the front of a home, and to both sides of its door: for its firewood and its buckets

function heap() {
  const solid = new Solid();
  const lump = { sides: 6, rows: 3 };
  for (const [x, z] of around(6, 0.55)) solid.ball([x, 0.2, z], [0.36, 0.3, 0.36], own("#e9e2ec"), lump);
  for (const [x, z] of around(3, 0.26, 0.5)) solid.ball([x, 0.55, z], [0.34, 0.3, 0.34], own(), lump);
  return solid.ball([0, 0.85, 0], [0.3, 0.26, 0.3], own(), lump);
}

/** Of cloth, full, with its neck tied. */
export function sack() {
  const [cloth, fold, cord] = ["#dcc79d", "#c7ae80", "#8a6238"];
  const solid = new Solid().turned([[0.07, 0], [0.1, 0.02], [0.108, 0.07], [0.092, 0.125], [0.045, 0.158], [0.028, 0.168]], cloth, { sides: 9, deep: 0.88 });
  solid.turned([[0.03, 0.16], [0.033, 0.172], [0.027, 0.18]], cord, { sides: 7 });
  return solid.turned([[0.026, 0.176], [0.05, 0.207], [0.012, 0.2]], fold, { sides: 7 });
}

/** Woven, with what is in it heaped up over its rim. */
export function basket() {
  const solid = new Solid().turned([[0.07, 0], [0.095, 0.05], [0.108, 0.105]], made("#b58a55", OF_STRAW), { sides: 10 });
  solid.turned([[0.109, 0.095], [0.119, 0.108], [0.107, 0.12], [0.085, 0.108]], "#8f6a3e", { sides: 10 });
  const ball = { sides: 6, rows: 4 };
  for (const [x, z] of around(5, 0.06)) solid.ball([x, 0.117, z], [0.036, 0.034, 0.036], own(), ball);
  return solid.ball([0, 0.145, 0], [0.042, 0.038, 0.042], own("#fff6ee"), ball);
}

/** Ears of grain bound in the middle, which stand by themselves. */
export function sheaf() {
  const [straw, ears] = [made("#d9bd72", OF_STRAW), made("#e3b341", OF_STRAW)];
  const solid = new Solid().turned([[0.085, 0], [0.04, 0.13], [0.05, 0.19], [0.085, 0.25]], straw, { sides: 9 });
  solid.turned([[0.044, 0.115], [0.05, 0.13], [0.045, 0.145]], "#9a6f38", { sides: 8 });
  for (const [x, z] of [...around(6, 0.07), [0, 0]]) solid.rod([x * 0.8, 0.22, z * 0.8], [x * 1.5, 0.34, z * 1.5], [0.03, 0.004], ears, { sides: 4, caps: false });
  return solid;
}

/** How many things stand by a home that has so much food: some five for the largest families, and twice as many for a village. */
export const stored = (much) => (much <= HUNG ? 0 : Math.min(MOST, Math.ceil(EACH * Math.log2(1 + (much - HUNG) / HALF_FULL))));

export class Food {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    this.kinds = Object.fromEntries(Object.entries({ heap, sack, basket, sheaf }).map(([name, solid]) => [name, { model: new Model(gl, solid(), COPY), rows: new Rows(COPY) }]));
  }

  gather(view) {
    const { now, land, moves, camera, room } = view;
    const { heap: small } = this.kinds;
    for (const { rows } of Object.values(this.kinds)) rows.clear();
    [this.standing, this.groups] = [[], []];
    if (!camera.distant) {
      now.places.pile.forEach((t) => {
        if (now.pile_look[t] < 0 || swims(now, land, t) || clings(now, land, t)) return;
        const [x, y] = room.aside(...land.centre(t), WIDE);
        if (!camera.sees(x, y)) return;
        const [much, dry] = [now.pile[t], now.dry?.[t] ?? 0];
        const colour = mix(FOOD[now.pile_look[t]], GRAIN, dry);
        if (now.home[t] >= 0) this.beside(view, t, stored(much), dry, colour);
        else if (much < HEAPED) small.rows.add(x, land.at(x, y), y, SIZE * Math.cbrt(much), ...colour, t);
        else this.lying(view, t, Math.min(LYING[1], Math.ceil(much / LYING[0])), dry, colour);
      });
      for (const { from, to, part, look } of moves.handovers()) {
        const [x, y] = [from.x + (to.x - from.x) * part, from.y + (to.y - from.y) * part];
        const high = land.at(x, y) + 0.3 + 0.35 * Math.sin(part * Math.PI);
        small.rows.add(x, high, y, 0.09, ...FOOD[look], 0);
      }
    }
    for (const { model, rows } of Object.values(this.kinds)) model.load(rows, camera);
    // Whoever goes there goes around them: see standing() in scene.js.
    const stand = this.standing.map(([x, , y]) => `${x} ${y}`).join();
    if (stand !== this.stood) Object.assign(this, { stood: stand, stands: this.standing, heaps: this.groups, own: new Set([...this.standing.map(([x, , y]) => `${x} ${y}`), ...this.groups.map(([x, y]) => `${x} ${y}`)]) });
    view.goods = this.own;
  }

  /** Thing k of those that belong to tile t. Ears don't lie on top of others. */
  put(t, k, [x, high, y], dry, colour, top) {
    const name = chance(t, 60 + k) >= dry ? "basket" : !top && k % 4 === 2 ? "sheaf" : "sack";
    this.kinds[name].rows.add(x, high, y, LARGE * (0.92 + 0.16 * chance(t, 80 + k)), ...colour, chance(t, 100 + k) * 6.28);
  }

  lying({ land, room }, t, many, dry, colour) {
    const [x, y] = room.aside(...land.centre(t), 0.2 + WIDE);
    for (let k = 0; k < many; k++) {
      const [a, far] = [k * 2.4 + chance(t, 59) * 6.28, k ? 0.2 : 0];
      const [u, v] = [x + far * Math.sin(a), y + far * Math.cos(a)];
      this.put(t, k, [u, land.at(u, v), v], dry, colour);
    }
  }

  /** Close together beside the home on tile t. */
  beside(view, t, many, dry, colour) {
    const all = placesBy(view, t).food;
    const from = this.standing.length;
    for (let k = 0; k < Math.min(many, all.length); k++) {
      this.put(t, k, all[k].at, dry, colour, all[k].on);
      if (!all[k].on) this.standing.push(all[k].at);
    }
    // Between three of them nobody would find the way out: what lies close together is gone around as one.
    const near = this.standing.slice(from);
    if (near.length < 3) return;
    const [x, y] = [0, 2].map((side) => near.reduce((sum, at) => sum + at[side], 0) / near.length);
    const r = Math.max(...near.map(([u, , v]) => Math.hypot(u - x, v - y)));
    if (r < near.length * WIDE) this.groups.push([x, y, r]);
  }

  draw(scene) {
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, sway: 0, nearby: 1e4, clearing: [0, 0, 1, 0] });
    for (const { model } of Object.values(this.kinds)) if (model.copies) model.draw(scene);
  }
}

/** Where things stand beside the home on tile t: its barrels, see mines.js, and then its food. */
export function placesBy(view, t) {
  const { now, room: { kept } } = view;
  if (!kept.has(t)) kept.set(t, spots(view, t));
  const all = kept.get(t);
  const ground = all.filter(({ on }) => !on);
  const barrels = new Set(ground.slice(0, Math.min(Math.ceil(ground.length / 2), Math.floor(now.barrels?.[now.home[t]] ?? 0))));
  return { barrels: [...barrels], food: all.filter((one) => !barrels.has(one) && !one.on?.some((n) => barrels.has(all[n]))) };
}

/** Where things can stand by a building, in the order in which they come: close together where there is most room, and a
 * second layer on the first. Nothing stands before a door, in water, on a field, on another terrace or at a neighbour's. */
function spots({ now, land, room, standing, solid, goods }, t) {
  const plot = room.near(...land.centre(t)).find((one) => outside(one, ...land.centre(t)) < 0);
  if (!plot) return [];
  const level = land.at(plot.x, plot.y);
  // Only where one gets to from the home without a step up or down and with dry feet.
  const under = land.tile(plot.x, plot.y);
  const linked = new Set([under]);
  for (const n of linked)
    for (const near of [n - 1, n + 1, n - land.width, n + land.width]) {
      const [x, y] = land.centre(near);
      if (land.kind[near] > FRESH && land.level[near] === land.level[under] && Math.abs(x - plot.x) < plot.wide + REACH + 1 && Math.abs(y - plot.y) < plot.deep + REACH + 1) linked.add(near);
    }
  const flag = standing.corner(t);
  const fits = (x, y) => {
    if (Math.hypot(x - flag[0], y - flag[1]) < WIDE + 0.04) return false;
    const [on, away] = [land.tile(x, y), outside(plot, x, y)];
    if (away < WIDE || away > REACH || !linked.has(on) || now.beds.has(on) || room.blocks(x, y, WIDE)) return false;
    const [side, ahead] = seen(plot, x, y);
    if (ahead > -FRONT[0] && ahead < FRONT[1] + WIDE && Math.abs(side) < FRONT[2]) return false;
    for (const [i, j] of [[WIDE, 0], [-WIDE, 0], [0, WIDE], [0, -WIDE]]) if (Math.abs(land.at(x + i, y + j) - level) > 0.05) return false;
    const stands = solid?.get(on) ?? [];
    for (let k = 0; k < stands.length; k += 3) if (!goods?.has(`${stands[k]} ${stands[k + 1]}`) && Math.hypot(x - stands[k], y - stands[k + 1]) < stands[k + 2] + WIDE) return false;
    return room.near(x, y).every((one) => one === plot || outside(one, x, y) > WIDE);
  };
  const half = STEP / 2;
  const [across, along] = [plot.wide + REACH, plot.deep + REACH].map((far) => Math.ceil(far / half));
  const free = [];
  for (let j = -along; j <= along; j++) for (let i = -across; i <= across; i++) if (fits(plot.x + i * half, plot.y + j * half)) free.push({ i, j });
  if (!free.length) return [];
  const far = (a, b) => Math.hypot(a.i - b.i, a.j - b.j);
  const space = (one) => free.filter((other) => far(one, other) < 4.5).length - far(one, { i: 0, j: 0 });
  const first = free.map((one) => [space(one), one]).reduce((best, one) => (one[0] > best[0] ? one : best))[1];
  const [found, ground, above] = [[], [], []];
  for (const one of free.sort((a, b) => far(a, first) - far(b, first) || a.j - b.j || a.i - b.i)) {
    if (ground.some((other) => far(one, other) < 1.99)) continue;
    const n = found.length;
    found.push({ at: [plot.x + one.i * half, level, plot.y + one.j * half] });
    // One more lies on every two that touch, unless one lies there.
    for (const other of ground) {
      const between = { i: (one.i + other.i) / 2, j: (one.j + other.j) / 2 };
      if (far(one, other) > 2.3 || ground.length < 2 || above.some((top) => far(between, top) < 1.9)) continue;
      found.push({ at: [plot.x + between.i * half, level + UP, plot.y + between.j * half], on: [other.n, n] });
      above.push(between);
    }
    ground.push({ ...one, n });
  }
  return found.slice(0, MOST);
}
