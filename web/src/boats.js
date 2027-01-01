// Boats: hulls as long as people made them, with benches, masts, sails turned to the wind, paddles that dip, and all
// that is in them. And the wind itself, for everything that it moves.

import { Model, Rows } from "./gl.js";
import { act } from "./names.js";
import { houseOf, lasts, named } from "./owners.js";
import { Solid, own, programs } from "./solids.js";
import { chance, clamp, rgb } from "./theme.js";

const WIDE = 36; // numbers for each boat
const MOST = 5; // lengths of hull
export const [HULL, BENCH, MAST, HOLD, ROOF] = Array(5).keys(); // parts, as in the engine
const KINDS = 5;
const [RODS, BAIT, SALT] = Array(3).keys(); // goods in its `lots`
const [BENCHES, MASTS, SAILS, HOLDS, CASKS, WOOD, STONE, FOOD, PADDLES, WATER, WAKE, , ROOFS, LINES, WHOLE, GEAR, SALTED, FILLED] = Array.from({ length: 18 }, (_, k) => 10 + 10 * k);
const CASK = 3; // biomass of food in a full barrel
const FISH = 9; // the look of fish as food
const PLANK = "#b98a58";
const DARK = "#7c5836";
const PALE = "#d8b483";
const FLOOR = 0.035; // above the water
const DAMP = 5; // how fast sails swing round
const ROW = act("Row");
export const SEAT = 0.02; // from the floor to somebody's feet

/** Half its length, and half its width, in tiles. */
export const halfLong = (n) => 0.42 + 0.36 * n;
const mastHigh = (n) => 1.25 + 0.13 * n;
export const halfWide = (n) => 0.26 + 0.045 * n;

/** Where things lie along a hull: `k` of `n`, from the bow back. */
const along = (n, k, of, share = 0.62) => halfLong(n) * share * (1 - (2 * (k + 0.5)) / of);

function hull(n) {
  const [long, wide] = [halfLong(n), halfWide(n)];
  const solid = new Solid();
  const round = (s) => (1 - Math.abs(2 * s - 1) ** 2.7) ** 0.8;
  const top = (s) => 0.17 + 0.03 * n ** 0.5 + 0.2 * Math.abs(2 * s - 1) ** 3;
  const [rows, columns] = [6 + 2 * n, 8];
  const place = (i, j) => {
    const [s, turn] = [j / rows, (i / columns - 0.5) * Math.PI];
    const w = Math.max(0.012, wide * round(s));
    const deep = -0.13 * round(s) ** 0.5;
    const up = 1 - Math.cos(turn);
    return [w * Math.sin(turn) * (1 - 0.12 * (1 - up)), deep + (top(s) - deep) * up ** 1.25, long * (1 - 2 * s)];
  };
  const at = (i, j) => {
    const [a, b, c] = [place(i, j), place(i + 0.05, j), place(i, Math.min(rows, j + 0.05))];
    const [u, v] = [b.map((x, k) => x - a[k]), c.map((x, k) => x - a[k])];
    const normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]].map((x) => -x);
    const size = Math.hypot(...normal) || 1;
    return [a, normal.map((x) => x / size)];
  };
  solid.weave(columns, rows, at, PLANK);
  // The rim, and a strip below it in the colour of the family.
  for (const side of [0, columns])
    for (let j = 0; j < rows; j++) {
      const [a, b] = [place(side, j), place(side, j + 1)];
      solid.rod(a, b, [0.022, 0.022], DARK, { sides: 5, caps: false });
      const low = ([x, y, z]) => [x * 1.035, y - 0.055, z * 1.004];
      solid.rod(low(a), low(b), [0.02, 0.02], own("#ffffff", 0.95), { sides: 4, caps: false });
    }
  for (const end of [0, rows]) {
    const [, y, z] = place(0, end);
    solid.rod([0, -0.05, z * 0.985], [0, y + 0.05, z * 1.01], [0.026, 0.02], DARK, { sides: 6 });
  }
  // Boards to stand on, narrower towards the ends.
  for (let j = 1; j < rows - 1; j++) {
    const [s, e] = [j / rows, (j + 1) / rows];
    const [w, v] = [0.8 * wide * round(s), 0.8 * wide * round(e)];
    solid.face([[-w, FLOOR, long * (1 - 2 * s)], [w, FLOOR, long * (1 - 2 * s)], [v, FLOOR, long * (1 - 2 * e)], [-v, FLOOR, long * (1 - 2 * e)]], j % 2 ? "#a67a4d" : "#9c7146");
  }
  return solid;
}

/** All that a hull of this length can have. The shader leaves out what it has not. */
function boat(n) {
  const solid = hull(n);
  const wide = halfWide(n);
  const rim = 0.17 + 0.03 * n ** 0.5;
  for (let k = 0; k < n; k++) solid.part(BENCHES + k).box([-0.86 * wide, 0.12, along(n, k, n) - 0.05], [0.86 * wide, 0.15, along(n, k, n) + 0.05], PALE);
  const masts = Math.min(3, Math.ceil(n / 2));
  for (let k = 0; k < masts; k++) {
    const z = masts === 1 ? 0.14 * halfLong(n) : along(n, k, masts, 0.72);
    const high = mastHigh(n);
    solid.part(MASTS + k).rod([0, FLOOR, z], [0, high + 0.12, z], [0.035, 0.022], DARK, { sides: 7 });
    solid.rod([0, high * 0.97, z], [0, FLOOR + 0.12, -halfLong(n) * 0.85], [0.006, 0.006], "#d9cdb4", { sides: 3, caps: false });
    // A sail on its yard, square to the way ahead: the shader turns, fills and furls it.
    const [w, low] = [0.4 + 0.06 * n, 0.6];
    solid.part(SAILS + k).rod([-w, high, z], [w, high, z], [0.02, 0.02], DARK, { sides: 5 });
    const cloth = (i, j) => {
      const [u, v] = [i / 6 - 0.5, 1 - j / 5];
      const belly = 0.26 * (1 - (2 * u) ** 2) * Math.sin(Math.PI * Math.min(1, 1.15 - v));
      return [[2 * w * u * (0.86 + 0.14 * v), low + (high - low) * v, z + belly], [-u * 0.8, 0.1, 1].map((c) => c / 1.3)];
    };
    solid.weave(6, 5, cloth, own("#f4ead2", 0.16));
    solid.weave(6, 1, (i, j) => { const [p, m] = cloth(i, 2 + j * 0.8); return [[p[0], p[1], p[2] + 0.008], m]; }, own("#ffffff", 0.95));
  }
  for (let k = 0; k < n; k++) {
    // A hold: a deck over the middle of the hull with a hatch in it.
    const z = along(n, k, n, 0.55);
    solid.part(HOLDS + k).box([-0.9 * wide, rim - 0.045, z - 0.17], [0.9 * wide, rim - 0.015, z + 0.17], PALE);
    solid.box([-0.4 * wide, rim - 0.015, z - 0.08], [0.4 * wide, rim + 0.03, z + 0.08], DARK);
  }
  const lies = (k, of) => [0.4 * wide * (k % 2 ? 1 : -1), -halfLong(n) * 0.12 - (halfLong(n) * 0.5 * (k >> 1)) / Math.max(1, (of >> 1) - 1)];
  for (let k = 0; k < 6; k++) {
    const [x, z] = lies(k, 6);
    solid.part(CASKS + k).rod([x, FLOOR, z], [x, FLOOR + 0.11, z], [0.075, 0.09], "#96693f", { sides: 8, caps: false });
    solid.rod([x, FLOOR + 0.11, z], [x, FLOOR + 0.22, z], [0.09, 0.075], "#96693f", { sides: 8 });
    for (const y of [0.05, 0.17]) solid.rod([x, FLOOR + y, z], [x, FLOOR + y + 0.018, z], [0.09, 0.09], "#5b4a3d", { sides: 8, caps: false });
  }
  for (let k = 0; k < 9; k++) {
    const [x, y, z] = [((k % 3) - 1) * 0.1, FLOOR + 0.06 + 0.09 * ((k / 3) | 0), 0.1];
    solid.part(WOOD + k).rod([x, y, z - 0.32], [x, y, z + 0.3], [0.045, 0.04], k % 2 ? "#8f6a48" : "#80593a", { sides: 6 });
  }
  for (let k = 0; k < 8; k++) {
    const [x, y, z] = [(k & 1 ? 0.1 : -0.1) * (1 - 0.2 * (k >> 2)), FLOOR + 0.16 * (k >> 2), 0.18 - 0.2 * ((k >> 1) & 1)];
    solid.part(STONE + k).box([x - 0.08, y, z - 0.08], [x + 0.08, y + 0.14, z + 0.08], k % 3 ? "#b4b0a8" : "#a19d96");
  }
  for (let k = 0; k < 6; k++) {
    const [x, z] = lies(k, 6);
    solid.part(FOOD + k).ball([x, FLOOR + 0.09, z + 0.12], [0.1, 0.1, 0.09], "#c9a66a", { sides: 7, rows: 4 });
    solid.ball([x, FLOOR + 0.18, z + 0.12], [0.03, 0.03, 0.03], "#8f6f43", { sides: 5, rows: 2 });
  }
  const sides = Math.min(8, 2 * n);
  for (let k = 0; k < sides; k++) {
    const [x, z] = [(k % 2 ? 1 : -1) * (wide + 0.02), along(n, k >> 1, sides >> 1) + 0.1];
    solid.part(PADDLES + k).rod([x * 0.8, rim + 0.2, z], [x * 1.5, -0.12, z], [0.016, 0.016], PALE, { sides: 5 });
    solid.rod([x * 1.42, -0.05, z], [x * 1.62, -0.2, z], [0.05, 0.035], PALE, { sides: 4 });
  }
  // Cabins with a roof, from the stern forward.
  const roofs = Math.min(3, Math.ceil(n / 2));
  for (let k = 0; k < roofs; k++) {
    const z = -halfLong(n) * (0.42 - 0.42 * k) + (n === 1 ? 0.02 : 0);
    const [w, l, low, top] = [0.82 * wide, 0.22 + 0.02 * n, FLOOR + 0.02, 0.62];
    solid.part(ROOFS + k);
    for (const x of [-w, w]) for (const end of [-l, l]) solid.rod([x * 0.9, low, z + end * 0.86], [x * 0.9, top, z + end * 0.86], [0.02, 0.02], DARK, { sides: 5, caps: false });
    for (const side of [-1, 1]) {
      const [eave, ridge] = [[side * w * 1.2, top - 0.02], [0, top + 0.2]];
      const slope = [[...eave, z + side * l * 1.1], [...eave, z - side * l * 1.1], [...ridge, z - side * l * 1.1], [...ridge, z + side * l * 1.1]];
      solid.face(slope, own("#e6cf9a", 0.3));
      solid.face(slope.toReversed().map(([x, y, v]) => [x, y - 0.015, v]), "#9a7b4c");
      const gable = [[-w * 0.9, top, z + side * l * 0.86], [w * 0.9, top, z + side * l * 0.86], [0, top + 0.16, z + side * l * 0.86]];
      solid.face(side > 0 ? gable : gable.toReversed(), "#c9a66f");
    }
  }
  // Rods held out over both sides, each with its line down to the water.
  for (let k = 0; k < 8; k++) {
    const side = k % 2 ? 1 : -1;
    const z = along(n, k >> 1, Math.max(1, Math.min(4, n)), n === 1 ? 0.3 : 0.62) + (k >> 1 >= n ? 0.12 : 0);
    const tip = [side * (wide + 0.62), 0.72, z + 0.16];
    solid.part(LINES + k).rod([side * wide * 0.35, 0.4, z], tip, [0.014, 0.006], "#8a6a3f", { sides: 5 });
    solid.rod(tip, [tip[0] + side * 0.05, -0.05, tip[2] + 0.03], [0.004, 0.004], "#e8e4d8", { sides: 3, caps: false });
    solid.ball([tip[0] + side * 0.05, 0.012, tip[2] + 0.03], [0.022, 0.022, 0.022], "#c8553d", { sides: 6, rows: 4 });
  }
  // Large fish that nobody has cut up yet lie on the boards.
  for (let k = 0; k < 3; k++) {
    const [x, y, z] = [(k - 1) * 0.11, FLOOR + 0.055 + 0.03 * (k === 1), 0.16 * halfLong(n)];
    solid.part(WHOLE + k).ball([x, y, z], [0.055, 0.05, 0.27], "#4d6f8c", { sides: 8, rows: 6 });
    solid.ball([x, y - 0.012, z], [0.05, 0.045, 0.24], "#dfe6e8", { sides: 8, rows: 6 });
    solid.face([[x, y, z - 0.24], [x + 0.09, y + 0.01, z - 0.36], [x, y + 0.01, z - 0.3], [x - 0.09, y + 0.01, z - 0.36]], "#3f5b73");
  }
  // What the barrels are full of shows at the top: rods, white salt, or fish.
  for (let k = 0; k < 6; k++) {
    const [x, z] = lies(k, 6);
    const top = FLOOR + 0.215;
    if (k === 0) {
      solid.part(GEAR);
      for (const [u, v, h] of [[-0.03, 0.02, 0.62], [0.03, -0.02, 0.7], [0, 0.04, 0.54]]) solid.rod([x + u, top - 0.05, z + v], [x + u * 3.4, top + h, z + v * 4], [0.011, 0.006], "#8a6a3f", { sides: 4 });
    }
    if (k < 2) solid.part(SALTED + k).ball([x, top - 0.01, z], [0.072, 0.05, 0.072], "#f7f6f1", { sides: 8, rows: 4, to: 0.5 });
    solid.part(FILLED + k).ball([x - 0.02, top, z], [0.028, 0.026, 0.062], "#b9c6cc", { sides: 6, rows: 4 });
    solid.ball([x + 0.028, top - 0.004, z + 0.01], [0.026, 0.024, 0.058], "#8fa3ad", { sides: 6, rows: 4 });
  }
  // White water that it leaves on both sides. The shader says where.
  for (let k = 0; k < 14; k++) solid.part(WAKE + k).ball([0, 0, 0], [0.085, 0.006, 0.12], "#9cc9d2", { sides: 7, rows: 2, to: 0.5 });
  const [w, l] = [0.8 * wide, 0.5 * halfLong(n)];
  return solid.part(WATER).face([[-w, 0, l], [w, 0, l], [w, 0, -l], [-w, 0, -l]], "#4f9fbd");
}

const SHAPE = `
layout(location = 6) in vec4 made; // benches, masts, holds, and how far the hull is built
layout(location = 7) in vec4 goods; // barrels, loads of wood, of stone, and sacks of food
layout(location = 8) in vec4 goes; // where the sail is turned to, how full it is, how many row, and how far the stroke is
layout(location = 9) in vec4 state; // how much water is in it, how sound it is, roll and pitch
layout(location = 10) in vec4 spare; // barrels and food lie deeper under a hold
layout(location = 12) in vec4 kept; // cabins, rods out, whole fish, and what is in the barrels
layout(location = 11) in vec4 more; // how fast it goes, and how high the waves have it
bool among(float first, float n) { return part >= first && part < first + n - 0.01; }
void main() {
  vec3 p = point, n = facing;
  bool there = part < 0.5 || among(${BENCHES}.0, made.x) || among(${MASTS}.0, made.y) || among(${SAILS}.0, made.y) || among(${HOLDS}.0, made.z)
    || among(${CASKS}.0, goods.x) || among(${WOOD}.0, goods.y) || among(${STONE}.0, goods.z) || among(${FOOD}.0, goods.w) || among(${PADDLES}.0, goes.z)
    || among(${WATER}.0, state.x > 0.05 ? 1.0 : 0.0) || among(${WAKE}.0, more.x > 0.1 ? 14.0 : 0.0)
    || among(${ROOFS}.0, kept.x) || among(${LINES}.0, kept.y) || among(${WHOLE}.0, kept.z);
  // Barrels hold rods first, then salt, then food.
  float gear = mod(kept.w, 2.0), salt = mod(floor(kept.w / 2.0), 2.0), full = floor(kept.w / 4.0);
  there = there || among(${GEAR}.0, gear) || salt > 0.5 && part == ${SALTED}.0 + gear || among(${FILLED}.0 + gear + salt, full) && part < ${FILLED}.0 + 5.5;
  if (part == ${WATER}.0) p.y = ${FLOOR} + 0.02 + 0.14 * state.x;
  if (part >= ${SAILS}.0 && part < ${SAILS}.0 + 9.5) {
    // Around its mast. Without wind it hangs, and moored it is rolled up at the yard.
    float mast = p.z - point.z;
    vec3 m = vec3(0, 0, spare[int(part) - ${SAILS}]);
    p -= m;
    float high = spare.w, up = p.y / high;
    float full = abs(goes.y);
    p.z = p.z * (0.12 + 1.1 * full) * sign(goes.y + 0.001);
    if (goes.y == 0.0) { p.y = high - (high - p.y) * 0.13; p.z *= 0.4; }
    p.z += 0.02 * sin(time * 7.0 + p.y * 9.0 + p.x * 6.0) * (1.0 - up) * step(0.01, full);
    p.xz = spin(p.xz, goes.x);
    n.xz = spin(n.xz, goes.x);
    p += m;
  }
  if (part >= ${LINES}.0 && part < ${LINES}.0 + 9.5) p.y += 0.02 * sin(time * 2.1 + part * 1.7) * step(0.3, abs(p.x));
  if (part >= ${PADDLES}.0 && part < ${PADDLES}.0 + 9.5) {
    float side = p.x < 0.0 ? -1.0 : 1.0;
    float round = goes.w * 6.2832 + floor((part - ${PADDLES}.0) / 2.0) * 0.35;
    float reach = 0.28 * cos(round), lift = max(0.0, sin(round)) * 0.16;
    p.z += reach * (0.22 - p.y);
    p.y += lift * (1.0 - p.y * 0.6);
  }
  // On the stocks: the lowest boards first.
  if (made.w < 1.0) p.y = min(p.y, -0.1 + 0.42 * made.w) + 0.13;
  bool wake = part > ${WAKE}.0 - 0.5 && part < ${WAKE}.0 + 14.5;
  float s = wake ? 0.0 : sin(state.z), c = wake ? 1.0 : cos(state.z);
  p.xy = vec2(p.x * c - p.y * s, p.y * c + p.x * s);
  n.xy = vec2(n.x * c - n.y * s, n.y * c + n.x * s);
  s = wake ? 0.0 : sin(state.w); c = wake ? 1.0 : cos(state.w);
  p.yz = vec2(p.y * c - p.z * s, p.z * c + p.y * s);
  if (wake) {
    float k = part - ${WAKE}.0, side = mod(k, 2.0) * 2.0 - 1.0;
    float age = fract(floor(k / 2.0) / 7.0 + time * 0.35);
    p *= vec3(1.0 + age, 1, 1.0 + age) * (0.4 + 0.6 * more.x) * min(1.0, 6.0 * age) * (1.0 - age);
    p += vec3(side * (more.w * 0.9 + 0.35 * age), 0.012 - more.y, more.z * (0.75 - 2.2 * age * (0.6 + 0.4 * more.x)));
    n = vec3(0, 1, 0);
  }
  settle(there ? p : vec3(0), n, spot.w);
  tone *= mix(0.62, 1.0, state.y);
}`;

/** The boats of an island between two looks: where each is drawn, which way it heads, and who sits where. */
export class Fleet {
  constructor(land) {
    Object.assign(this, { land, all: new Map(), rows: [] });
    this.wind = [0, 0]; // as it is drawn, on its way to what the engine says
  }

  /** One frame on. */
  step({ now, before, blend }, time, dt) {
    const to = now.wind ?? [0, 0];
    const ease = 1 - Math.exp(-dt * 1.5);
    this.wind = this.wind.map((v, k) => v + ((to[k] ?? 0) - v) * ease);
    const { boats } = now;
    this.rows = [];
    if (!boats) return;
    const met = new Set();
    for (let b = 0; b < boats.number.length; b++) {
      const id = boats.number[b];
      if (id < 0) continue;
      met.add(id);
      const was = before.boats?.number[b] === id ? before.boats : boats;
      const at = (of) => was[of][b] + (boats[of][b] - was[of][b]) * blend;
      let boat = this.all.get(id);
      const heading = Math.atan2(boats.bow_x[b], boats.bow_y[b]);
      if (!boat) this.all.set(id, (boat = { id, heading, turn: 0, full: 0, stroke: 0, roll: 0 }));
      const [x, y] = [at("x"), at("y")];
      const long = Math.max(1, boats.parts[b * KINDS + HULL]);
      const built = boats.parts[b * KINDS + HULL] >= 1;
      const under = !boats.tied[b] && built;
      boat.heading += shortest(boat.heading, heading) * (1 - Math.exp(-dt * 4));
      const hard = Math.hypot(...this.wind);
      const swell = built ? 0.012 + 0.02 * hard + 0.03 * clamp(boats.speed[b] / 0.4) : 0;
      const rough = 1 + (now.weather[0] > 0 ? 1.6 : 0);
      const phase = chance(id, 3) * 6;
      const height = built ? this.land.surface(x, y) + swell * rough * 0.6 * Math.sin(time * 1.7 + phase) - 0.07 * boats.water[b] : this.land.at(x, y);
      // The sail stands halfway between the wind and the way ahead.
      const [wx, wy] = this.wind;
      const blows = Math.atan2(wx, wy) - boat.heading;
      const off = Math.atan2(Math.sin(blows), Math.cos(blows));
      const fishes = boats.lines_were[b] > 0; // with the sails down
      const drives = under && !fishes && boats.crew[b] > 0 && hard > 0.05 ? clamp((Math.cos(off) + 0.5) / 1.2) : 0;
      const k = 1 - Math.exp(-dt * DAMP);
      boat.turn += ((under ? clamp(off * 0.5, -1.1, 1.1) : 0) - boat.turn) * k;
      boat.full += (drives * clamp(hard) - boat.full) * k;
      const rows = boats.rowers[b] || (now.boat ? count(now, b) : 0);
      if (rows) boat.stroke = (boat.stroke + dt * 0.9) % 1;
      const roll = rough * swell * 1.6 * Math.sin(time * 1.3 + phase) - 0.12 * boat.full * Math.sin(boat.turn);
      const pitch = rough * swell * 0.9 * Math.sin(time * 1.9 + phase * 2);
      boat.fast = (boat.fast ?? 0) + ((under ? boats.speed[b] : 0) - (boat.fast ?? 0)) * k;
      boat.level = built ? this.land.surface(x, y) : this.land.at(x, y);
      Object.assign(boat, { b, x, y, height, long, built, rows, roll, pitch, hard: under });
      this.rows[b] = boat;
    }
    for (const id of this.all.keys()) if (!met.has(id)) this.all.delete(id);
  }

  /** Where the one with number `k` of `of` aboard sits: beside the middle of the boat, in tiles, and how high. */
  seat(boat, k, of) {
    const spots = Math.max(2, Math.ceil(of / (boat.long > 1 ? 2 : 1)));
    const pairs = boat.long > 1 && of > 2;
    const row = pairs ? k >> 1 : k;
    const z = along(boat.long, row, Math.max(1, pairs ? Math.ceil(of / 2) : of), of === 1 ? 1 : 0.62) - (of === 1 ? 0.12 : 0) * boat.long;
    const x = pairs ? (k % 2 ? 0.42 : -0.42) * halfWide(boat.long) : 0;
    const [s, c] = [Math.sin(boat.heading), Math.cos(boat.heading)];
    return { aside: [x * c + z * s, z * c - x * s], height: boat.height + FLOOR + SEAT + z * Math.sin(-boat.pitch) - x * boat.roll, spots };
  }

  /** The boat drawn closest to a point of the screen, or null. */
  at(camera, sx, sy, reach) {
    let [best, near] = [null, reach];
    for (const boat of this.rows) {
      if (!boat) continue;
      const [a, b] = camera.screen(boat.x, boat.height + 0.2, boat.y);
      const far = Math.hypot(a - sx, b - sy);
      if (far < near) [best, near] = [boat, far];
    }
    return best;
  }
}

/** How many aboard boat b are rowing. */
function count({ boat, last_action, energy }, b) {
  let n = 0;
  for (let i = 0; i < boat.length; i++) if (boat[i] === b && last_action[i] === ROW && energy[i] > 0) n++;
  return n;
}

const shortest = (from, to) => Math.atan2(Math.sin(to - from), Math.cos(to - from));

export class Boats {
  constructor(gl) {
    this.programs = programs(gl, SHAPE);
    this.models = Array.from({ length: MOST }, (_, k) => new Model(gl, boat(k + 1), WIDE));
    this.lists = this.models.map(() => new Rows(WIDE));
  }

  gather({ now, fleet, groups, camera }) {
    this.lists.forEach((rows) => rows.clear());
    const { boats } = now;
    for (const boat of fleet.rows) {
      if (!boat || !camera.sees(boat.x, boat.y)) continue;
      const { b } = boat;
      const n = Math.min(MOST, boat.long);
      const part = (k) => boats.parts[b * KINDS + k];
      const masts = Math.min(3, Math.ceil(n / 2));
      const z = (k) => (masts === 1 ? 0.14 * halfLong(n) : along(n, k, masts, 0.72));
      const casks = holds(boats, b);
      const loose = Math.max(0, boats.food[b] - CASK * casks.food);
      const cloth = rgb(this.colour(now, groups, boats.whose[b])).map((c) => c / 255);
      const under = boat.hard && !(boats.lines_were[b] > 0) && (boats.crew[b] > 0 || boat.full > 0.02);
      this.lists[n - 1].add(
        boat.x, boat.height, boat.y, 1, ...cloth, boat.heading,
        part(BENCH), part(MAST), part(HOLD), boat.built ? 1 : 0.15 + 0.8 * boats.begun[b],
        Math.min(6, Math.ceil(boats.barrels[b] - 0.01)), Math.min(9, Math.ceil(2 * boats.wood[b])), Math.min(8, Math.ceil(2 * (boats.stone[b] + boats.ore[b]))), Math.min(6, Math.ceil(loose / 1.5)),
        boat.turn, under ? Math.max(0.05, boat.full) : 0, boat.rows ? Math.min(8, 2 * n, boat.rows * (boat.rows === 1 ? 1 : 2)) : 0, boat.stroke,
        boats.water[b], clamp(boats.sound[b]), boat.roll, boat.pitch,
        z(0), z(1), z(2), mastHigh(n),
        boat.built ? clamp(boat.fast / 0.35) : 0, boat.height - boat.level, halfLong(n), halfWide(n),
        part(ROOF), Math.min(8, boats.lines_were[b]), Math.min(3, Math.ceil(boats.whole[b] / 3 - 0.01)),
        (casks.gear ? 1 : 0) + (casks.salt ? 2 : 0) + 4 * Math.min(6, casks.food, Math.ceil(boats.food[b] / CASK)),
      );
    }
    this.models.forEach((model, k) => model.load(this.lists[k], camera));
  }

  /** The colour of the group that the family of a boat belongs to. */
  colour(now, groups, whose) {
    if (this.seen !== now) Object.assign(this, { seen: now, colours: new Map() });
    if (!this.colours.has(whose)) {
      const house = houseOf(now, whose);
      const i = house < 0 ? -1 : now.kin.findIndex((kin, i) => kin === house && now.energy[i] > 0);
      this.colours.set(whose, i < 0 ? "#c9b48a" : groups.of(now, i, -1));
    }
    return this.colours.get(whose);
  }

  draw(scene) {
    if (!this.models.some((model) => model.copies)) return;
    (scene.shading ? this.programs.shade : this.programs.lit).use(scene);
    this.models.forEach((model) => model.draw(scene));
  }
}

const HOW = [[0.15, "No wind"], [0.6, "Light wind"], [1.2, "Fair wind"], [1.7, "Strong wind"], [99, "Storm"]];

/** The wind in words, and where an arrow for it points on a screen that is turned so far, in radians from up. */
export function windNow([x, y], turn) {
  const hard = Math.hypot(x, y);
  const [sin, cos] = [Math.sin(turn), Math.cos(turn)];
  return { text: HOW.find(([to]) => hard < to)[1], points: Math.atan2(x * cos - y * sin, -(x * sin + y * cos)), hard };
}

/** What the barrels of boat b hold, as in the engine: one for rods and bait, one for salt, and the rest for food. */
function holds({ barrels, lots }, b) {
  let left = Math.floor(barrels[b] + 1e-6);
  const has = (k) => lots[b * 3 + k] > 0;
  const one = (any) => any && left >= 1 && (left--, true);
  const gear = one(has(RODS) || has(BAIT));
  const salt = one(has(SALT));
  return { gear, salt, food: left };
}

/** What there is to say about boat b, as lines to read. */
export function aboutBoat(now, b) {
  const v = now.boats;
  const part = (k) => v.parts[b * KINDS + k];
  const some = (n, one, many = `${one}s`) => (n ? [`${n} ${n === 1 ? one : many}`] : []);
  if (part(HULL) < 1) return [`A boat being built, ${Math.round(100 * v.begun[b])}% done`, `Belongs to ${named(now, v.whose[b])}`];
  const made = [part(HULL) > 1 ? `${part(HULL)} hull lengths` : null, ...some(part(MAST), "sail"), ...some(part(BENCH), "rowing bench", "rowing benches"), ...some(part(HOLD), "hold"), ...some(part(ROOF), "cabin")].filter(Boolean);
  const goods = [];
  const lot = (k) => v.lots[b * 3 + k];
  const casks = holds(v, b);
  const filled = casks.food ? Math.min(casks.food, Math.ceil(v.food[b] / CASK)) : 0;
  const fish = v.look[b] === FISH ? "fish, " : "";
  if (v.food[b] > 0.2) goods.push(`${fish}${v.cured[b] > 0.5 * v.food[b] ? "salted, " : ""}${lasts(v.food[b])}${filled ? ` in ${filled === 1 ? "a barrel" : `${filled} barrels`}` : ""}`);
  const large = Math.ceil(v.whole[b] / 3 - 0.01);
  if (large > 0) goods.push(`${large} large fish to cut up`);
  if (lot(RODS) > 0) goods.push(`${some(Math.ceil(lot(RODS)), "fishing rod")[0]}${lot(BAIT) >= 1 ? " and bait" : ""}${casks.gear ? " in a barrel" : ""}`);
  if (lot(SALT) > 0.05) goods.push(`salt${casks.salt ? " in a barrel" : ""}`);
  goods.push(...some(casks.food - filled, "empty barrel"));
  for (const [of, name] of [["wood", "wood"], ["stone", "stone"], ["ore", "ore"]]) if (v[of][b] > 0.05) goods.push(`${v[of][b] < 1.5 ? "a load" : `${Math.round(v[of][b])} loads`} of ${name}`);
  const lines = [`${part(HULL) > 2 ? "Ship" : "Boat"}${made.length ? ` with ${made.join(", ")}` : ""}`, v.whose[b] ? `Belongs to ${named(now, v.whose[b])}` : "Belongs to nobody any more"];
  lines.push(goods.length ? `Carries ${goods.join(", ")}` : "Empty");
  if (v.crew[b] > 0) lines.push(`${v.crew[b]} aboard${v.lines_were[b] > 0 ? ", fishing" : ""}`);
  else if (!v.tied[b]) lines.push("Drifts: nobody tied it up");
  if (v.water[b] > 0.15) lines.push(`${Math.round(100 * v.water[b])}% full of water`);
  if (v.sound[b] < 0.5) lines.push("Its planks are worn");
  return lines;
}
