// The pieces of the development map: one small model for each building and each specialist, put together from the
// models of the island itself. Each stands around its middle on the ground, no wider than a tile.

import { cow, hunter } from "./animals.js";
import { room } from "./center.js";
import { cart, lumps, props, rails as track } from "./below.js";
import { boat } from "./boats.js";
import { mound } from "./bodies.js";
import { pail, pailWater } from "./buckets.js";
import { BUILT, gabled, rails, sack, walls } from "./buildings.js";
import { hut, logs as beams, masonry, roof } from "./homes.js";
import { TALL } from "./house.js";
import { barrel, rocks } from "./mines.js";
import { HALL, LOFT, OFFICE, STOREROOM, WATCH, WORKSHOP } from "./parts.js";
import { ears } from "./plants.js";
import { CORNER } from "./lighter.js";
import { Solid, around, own } from "./solids.js";
import { plow } from "./teams.js";
import { bow, shield, spear } from "./weapons.js";
import { LIFT, gate, logs as stakes, post, stones } from "./works.js";

const [WOOD, PALE, DARK, BLACK, IRON, STRAW, EARTH, PAPER] = ["#a97c4f", "#c49a68", "#6f5038", "#3a302a", "#8d9197", "#e6d3a3", "#8a6a48", "#efe6d2"];
const ROCKS = ["#b9b5ad", "#a9a59e", "#c4c0b7", "#9f9b95"];
const GROUP = own("#ffffff");

/** Puts a model into another: where, how large, turned by how much, and only those parts that `keep` wants. */
function put(solid, other, [x, y, z] = [0, 0, 0], size = 1, turn = 0, keep = null) {
  const [s, c] = [Math.sin(turn), Math.cos(turn)];
  const sizes = Array.isArray(size) ? size : [size, size, size];
  const { points: from } = other;
  const to = solid.points;
  for (let at = 0; at < from.length; at += CORNER) {
    if (keep && !keep(from[at + CORNER - 1])) continue;
    const [a, d] = [from[at] * sizes[0], from[at + 2] * sizes[2]];
    const [u, w] = [from[at + 3], from[at + 5]];
    to.push(x + a * c + d * s, y + from[at + 1] * sizes[1], z + d * c - a * s, u * c + w * s, from[at + 4], w * c - u * s, from[at + 6], from[at + 7], from[at + 8], from[at + 9], 0);
  }
  return solid;
}

/** One of the buildings of buildings.js, on a square with this half width. */
const built = (what, w = 0.9, d = w) => {
  const solid = new Solid();
  BUILT[what](solid, w, d, 0);
  return solid;
};

/** A house with its roof, of logs or of stones. */
const house = (stone) => put(put(new Solid(), stone ? masonry() : beams()), roof(), [0, TALL, 0]);

/** A hall of stone with a porch and four towers. */
function castle() {
  const solid = new Solid();
  const box = [-0.72, 0.72, -0.62, 0.36];
  walls(solid, box, 0.98, { stone: true, door: 0.2 });
  gabled(solid, box, 0.98, 0.5, { colours: [GROUP, own("#e6dccb")] });
  for (const x of [-0.28, 0.28]) solid.rod([x, 0, 0.7], [x, 0.5, 0.7], [0.04, 0.035], DARK, { sides: 6 });
  gabled(solid, [-0.3, 0.3, 0.36, 0.72], 0.5, 0.24, { colours: [STRAW, "#d3bd87"] });
  for (const [x, z, high] of [[-0.78, 0.42, 1.25], [0.78, 0.42, 1.25], [-0.78, -0.66, 1.6], [0.78, -0.66, 1.45]]) {
    for (let k = 0; k < Math.round(high / 0.16); k++) solid.rod([x, k * 0.16, z], [x, k * 0.16 + 0.15, z], [0.21, 0.21], ROCKS[k % 4], { sides: 9 });
    solid.rod([x, high, z], [x, high + 0.4, z], [0.27, 0], GROUP, { sides: 9 });
  }
  return solid;
}

/** Three beds in rows, with grain on them. */
function field() {
  const solid = new Solid().box([-0.85, 0, -0.85], [0.85, 0.05, 0.85], "#6e5236");
  const grain = painted(ears(), "#8aa04a");
  for (const x of [-0.56, 0, 0.56]) {
    solid.ball([x, 0.02, 0], [0.22, 0.12, 0.84], EARTH, { sides: 10, rows: 4, to: 0.5 });
    for (const z of [-0.62, -0.2, 0.22, 0.62]) put(solid, grain, [x, 0.08, z], 0.62, x + z);
  }
  return solid;
}

const pen = () => {
  const solid = new Solid();
  const at = [-0.8, -0.4, 0, 0.4, 0.8];
  rails(solid, at.map((x) => [x, -0.8]));
  rails(solid, at.map((x) => [x, 0.8]));
  for (const x of [-0.8, 0.8]) rails(solid, at.map((z) => [x, z]));
  put(solid, cow(), [-0.2, 0, -0.2], 0.85, 0.7);
  return put(solid, cow(), [0.35, 0, 0.3], 0.6, -0.9);
};

const oxen = () => put(put(new Solid().box([-0.85, 0, -0.5], [0.85, 0.05, 0.5], "#6e5236"), cow(), [0.34, 0.04, 0], 0.95, Math.PI / 2), plow(), [-0.64, 0.04, 0], 0.95, Math.PI / 2);

/** A little water for a boat to lie in. */
const afloat = () => put(new Solid().box([-0.95, 0, -0.95], [0.95, 0.07, 0.95], "#4f9db5"), boat(2), [0, 0.18, 0], 0.72, 0.9, (k) => k === 0 || (k >= 10 && k < 50));

function mine() {
  const solid = new Solid();
  const greys = ["#8f8a82", "#a29d94", "#7f7a73", "#b0aba1"];
  [[-0.5, -0.45, 0.5, 0.9], [0.45, -0.5, 0.52, 1.1], [0, -0.68, 0.5, 1.3], [-0.72, 0, 0.3, 0.55], [0.74, 0, 0.3, 0.5]].forEach(([x, z, r, high], k) => solid.ball([x, 0, z], [r, high, r], greys[k % 4], { sides: 7, rows: 5, to: 0.5 }));
  solid.box([-0.36, 0, -0.3], [0.36, 0.62, 0.02], "#17140f");
  put(solid, props(), [0, 0, 0.06], 0.95);
  for (const turn of [0, Math.PI]) put(solid, track(), [0, 0, 0.5], 0.95, turn);
  put(solid, cart(), [0, 0.02, 0.5], 0.85);
  for (const [x, z, colour] of [[0, 0.5, "#b0603a"]]) put(solid, painted(lumps(), colour), [x, 0.32, z], 0.62);
  return solid;
}

/** A model whose free colour is this one. */
function painted(other, colour) {
  const wanted = own(colour, 0);
  for (let at = 0; at < other.points.length; at += CORNER) if (other.points[at + 9] > 0) wanted.forEach((c, n) => (other.points[at + 6 + n] = c));
  return other;
}

const palisade = () => {
  const solid = new Solid();
  const size = [0.9, 0.95, 1];
  for (const [x, turn] of [[-0.9, 0], [-0.45, 0], [0, 0], [0.45, 0]]) put(solid, stakes(), [x, 0, -0.2], size, turn);
  for (const z of [-0.2, 0.25]) put(solid, stakes(), [0.9, 0, z], size, -Math.PI / 2);
  for (const [x, z] of [[-0.9, -0.2], [0.9, -0.2], [0.9, 0.7]]) put(solid, post(), [x, 0, z], [1, 1.02, 1]);
  return solid;
};

const gateway = () => {
  const solid = put(new Solid(), gate(), [0, 0, 0], [1, 1, 1], 0, (k) => k !== 20);
  const below = (k) => k < 18;
  put(solid, stones(), [0.45, 0, 0], 1, 0, below);
  return put(solid, stones(), [-0.45, 0, 0], 1, Math.PI, below).box([-0.52, 1, -0.07], [0.52, 1.1, 0.07], DARK).box([0.5, 6 * LIFT / 2, -0.12], [0.95, 6 * LIFT / 2 + 0.06, 0.12], ROCKS[2]).box([-0.95, 6 * LIFT / 2, -0.12], [-0.5, 6 * LIFT / 2 + 0.06, 0.12], ROCKS[2]);
};

const barrels = () => {
  const solid = new Solid();
  for (const [x, y, z, size] of [[-0.3, 0, -0.1, 2.1], [0.34, 0, -0.2, 2.1], [0.05, 0, 0.42, 1.8], [0.02, 0.7, -0.15, 1.6]]) put(solid, barrel(), [x, y, z], size);
  return solid;
};

const graves = () => {
  const solid = new Solid();
  for (const [x, z] of [[-0.5, -0.25], [0.45, -0.25]]) put(solid, mound(false), [x, 0, z], [1, 1.1, 0.9]);
  return put(solid, mound(true), [0, 0, 0.45], 0.8);
};

const drum = () => {
  const solid = new Solid();
  for (const x of [-0.5, 0.5]) solid.rod([x, 0, -0.1], [x, 1.1, -0.1], [0.06, 0.05], DARK, { sides: 6 });
  solid.rod([-0.62, 1.08, -0.1], [0.62, 1.08, -0.1], [0.05, 0.05], WOOD, { sides: 6 });
  solid.rod([-0.42, 0.58, -0.1], [0.42, 0.58, -0.1], [0.24, 0.24], WOOD, { sides: 12 }).box([-0.3, 0.72, 0.08], [0.3, 0.77, 0.14], BLACK);
  for (const x of [-0.42, 0.42]) solid.rod([x - 0.03, 0.58, -0.1], [x + 0.03, 0.58, -0.1], [0.26, 0.26], GROUP, { sides: 12 });
  for (const x of [-0.3, 0.3]) solid.rod([x, 0.8, -0.1], [x, 1.08, -0.1], [0.02, 0.02], STRAW, { sides: 4 });
  return solid;
};

/** A way down under a lid, with what is kept there. */
const cellar = () => {
  const solid = new Solid();
  for (const s of [-1, 1]) for (let k = 0; k < 5; k++) {
    solid.box([-0.75 + 0.3 * k, 0, s * 0.62 - 0.08], [-0.47 + 0.3 * k, 0.22, s * 0.62 + 0.08], ROCKS[(k + s + 1) % 4]);
    solid.box([s * 0.75 - 0.08, 0, -0.6 + 0.24 * k], [s * 0.75 + 0.08, 0.22, -0.38 + 0.24 * k], ROCKS[(k + 2) % 4]);
  }
  solid.box([-0.67, 0, -0.54], [0.67, 0.02, 0.54], "#1d1814");
  for (const z of [-0.5, -0.2]) solid.rod([-0.1, 0.02, z], [-0.1, 0.5, z - 0.3], [0.03, 0.03], WOOD, { sides: 5 });
  solid.face([[-0.72, 0.24, -0.6], [0.72, 0.24, -0.6], [0.72, 1.05, -0.84], [-0.72, 1.05, -0.84]], WOOD).face([[0.72, 0.24, -0.6], [-0.72, 0.24, -0.6], [-0.72, 1.05, -0.84], [0.72, 1.05, -0.84]], DARK);
  put(solid, barrel(), [0.42, 0.02, 0.15], 1.1);
  put(solid, barrel(), [0.08, 0.02, 0.3], 1.1);
  sack(solid, -0.42, 0.02, 0.3);
  return solid;
};

const kennel = () => {
  const solid = new Solid();
  const box = [-0.62, 0.3, -0.6, 0.1];
  walls(solid, box, 0.5, { door: 0.18 });
  gabled(solid, box, 0.5, 0.34, { colours: [GROUP, own("#e6dccb")] });
  return put(solid, hunter(), [0.45, 0, 0.45], 0.85, 0.5);
};

const signal = () => {
  const solid = new Solid();
  for (const [x, z] of around(3, 0.5)) solid.rod([x, 0, z], [x * 0.35, 1.25, z * 0.35], [0.06, 0.045], DARK, { sides: 6 });
  solid.rod([0, 1.1, 0], [0, 1.28, 0], [0.16, 0.4], BLACK, { sides: 10 });
  for (const [x, z, r, high] of [[0, 0, 0.26, 0.8], [0.14, 0.1, 0.16, 0.5], [-0.16, 0.04, 0.17, 0.55]]) solid.rod([x, 1.25, z], [x * 0.4, 1.25 + high, z * 0.4], [r, 0], "#ff8a2a", { sides: 7 });
  return solid.rod([0, 1.28, 0.06], [0, 1.72, 0.03], [0.14, 0], "#ffd27a", { sides: 7 });
};

// The specialists. A person looks towards +z, with hands in front; each is known by what they hold and wear.

const HAND = [0.33, 0.33, 0.14];
/** While this is set, the same words draw only what somebody wears, and `taken` gets what the hands hold: see `outfit`. */
let taken = null;
/** Somebody with what is in the right hand (drawn around that hand), and the rest. */
function person(held, more = () => {}) {
  if (taken) {
    held?.(taken.right);
    const worn = new Solid();
    more(worn);
    return worn;
  }
  const solid = new Solid().capsule(0.35, 0.71, [0.29, 0.29, 0.27], GROUP, { sides: 12, rows: 4 });
  for (const s of [-1, 1]) {
    solid.ball([s * 0.13, 0.05, 0.04], [0.09, 0.06, 0.13], own("#c9c4cf"), { sides: 6, rows: 3 });
    solid.ball([s * 0.11, 0.7, 0.225], [0.075, 0.09, 0.06], "#ffffff", { sides: 7, rows: 4 }).ball([s * 0.11, 0.7, 0.268], [0.042, 0.055, 0.03], "#14162c", { sides: 6, rows: 3 });
    solid.ball([s * HAND[0], HAND[1], HAND[2]], [0.08, 0.08, 0.08], own("#c9c4cf"), { sides: 7, rows: 4 });
  }
  const tool = new Solid();
  held?.(tool);
  put(solid, tool, HAND);
  more(solid);
  return solid;
}
const shaft = (solid, low, high, r = 0.028) => solid.rod([0, low, 0], [0, high, 0.06], [r, r], "#8a6440", { sides: 6 });
const hammer = (colour, size = 1) => (s) => shaft(s, -0.16, 0.36).box([-0.07 * size, 0.34, -0.1 * size], [0.07 * size, 0.34 + 0.15 * size, 0.24 * size], colour);
const axe = (s) => shaft(s, -0.2, 0.46).box([-0.025, 0.28, 0.06], [0.025, 0.5, 0.26], IRON);
const hoe = (s) => shaft(s, -0.32, 0.72).box([-0.09, 0.64, 0.06], [0.09, 0.69, 0.28], IRON);
const pick = (s) => shaft(s, -0.24, 0.5).rod([0, 0.46, 0.05], [0, 0.36, 0.36], [0.05, 0.01], IRON, { sides: 5 }).rod([0, 0.46, 0.05], [0, 0.38, -0.24], [0.05, 0.01], IRON, { sides: 5 });
const scroll = (s) => s.rod([-0.14, 0.06, 0.06], [0.14, 0.06, 0.06], [0.05, 0.05], PAPER, { sides: 8 }).box([-0.12, -0.16, 0.05], [0.12, 0.06, 0.065], PAPER);
/** A hat with a brim. */
const hat = (colour, wide = 0.4, high = 0.26) => (s) => s.rod([0, 0.88, 0], [0, 0.9, 0], [wide, wide * 0.96], colour, { sides: 12 }).ball([0, 0.89, 0], [0.24, high, 0.23], colour, { sides: 10, rows: 5, to: 0.5 });
const cap = (colour) => (s) => s.ball([0, 0.76, 0], [0.305, 0.27, 0.285], colour, { sides: 12, rows: 5, to: 0.45 });
const all = (...of) => (s) => of.forEach((one) => one(s));
const beside = (other, [x, y, z], size = 1, turn = 0) => (s) => taken || put(s, other(), [x, y, z], size, turn);
const pack = (colour) => (s) => s.ball([0, 0.5, -0.32], [0.24, 0.27, 0.19], colour, { sides: 8, rows: 6 });
const leftHand = (draw) => (s) => { if (taken) return void draw(taken.left); const one = new Solid(); draw(one); put(s, one, [-HAND[0], HAND[1], HAND[2]]); };
const cloak = (colour) => (s) => s.rod([0, 0.1, -0.05], [0, 0.72, -0.03], [0.36, 0.26], colour, { sides: 12, caps: false });
const apron = (colour) => (s) => s.box([-0.17, 0.14, 0.2], [0.17, 0.5, 0.292], colour);
const block = () => new Solid().box([-0.17, 0, -0.14], [0.17, 0.24, 0.14], ROCKS[2]);
const anvil = () => new Solid().rod([0, 0, 0], [0, 0.18, 0], [0.13, 0.12], DARK, { sides: 8 }).box([-0.2, 0.18, -0.07], [0.16, 0.28, 0.07], "#5d6168").rod([0.16, 0.24, 0], [0.3, 0.26, 0], [0.05, 0.005], "#5d6168", { sides: 5 });
const fish = (s, x, y, z) => s.ball([x, y, z], [0.05, 0.12, 0.03], "#9fc0cc", { sides: 7, rows: 5 }).rod([x, y - 0.1, z], [x, y - 0.18, z], [0.01, 0.06], "#9fc0cc", { sides: 4 });
const sapling = () => {
  const s = new Solid().rod([0, 0, 0], [0, 0.34, 0], [0.03, 0.02], DARK, { sides: 5 });
  return s.rod([0, 0.18, 0], [0, 0.62, 0], [0.22, 0], "#5d8f4a", { sides: 7 });
};

/** In the order of the engine's table, each with how large it is drawn: first the buildings, then the trades. */
const PIECES = [
  () => put(new Solid(), hut(), [0, 0, 0], 1.35),
  () => house(false),
  field,
  barrels,
  pen,
  oxen,
  afloat,
  mine,
  palisade,
  gateway,
  graves,
  () => put(new Solid(), put(put(new Solid(), barrel(), [0.66, 0, 0.72], 1.1), hut(), [0, 0, 0], 1.25)),
  () => built(7),
  () => built(9),
  () => built(10),
  () => put(new Solid(), built(11, 0.72), [0, 0, 0], [0.9, 0.8, 0.9]),
  drum,
  () => room(HALL),
  () => room(STOREROOM),
  () => room(WORKSHOP),
  cellar,
  () => room(WATCH),
  castle,
  () => built(14, 0.7),
  () => built(12),
  () => built(15, 0.95),
  kennel,
  () => built(16, 0.85),
  signal,
  () => built(17, 0.95),
  () => person(axe, (s) => s.rod([-0.3, 0.86, -0.5], [-0.3, 0.86, 0.5], [0.06, 0.06], WOOD, { sides: 6 })),
  () => person(hammer("#6e7177"), beside(block, [-0.42, 0, 0.3])),
  () => person(hammer("#5d6168", 1.25), all(apron("#5b4433"), beside(anvil, [-0.38, 0, 0.36], 1.1))),
  () => person(hoe, hat("#e2c46e")),
  () => person(null, all(leftHand((s) => put(s, bowed(), [0, 0.1, 0.1], 1.1)), cap("#7a5a3c"), (s) => s.rod([0.16, 0.3, -0.3], [-0.12, 0.86, -0.3], [0.07, 0.08], DARK, { sides: 7 }))),
  () => person(null, all(pack("#d9c4a4"), (s) => s.ball([0, 0.93, -0.28], [0.17, 0.17, 0.15], "#c8b190", { sides: 8, rows: 5 }))),
  () => person(scroll, cap("#8c4a3f")),
  () => person(hammer(WOOD), leftHand((s) => pailWater(pail(s)))),
  () => person(pick, all(cap("#8d7340"), (s) => s.ball([0, 0.93, 0.25], [0.06, 0.06, 0.04], "#ffd27a", { sides: 7, rows: 4 }))),
  () => person((s) => shaft(s, -0.32, 0.66).rod([0, 0.66, 0.06], [0, 0.78, 0.2], [0.028, 0.028], "#8a6440", { sides: 6 }).rod([0, 0.78, 0.2], [0, 0.62, 0.28], [0.028, 0.02], "#8a6440", { sides: 6 }), hat("#b58a5a", 0.36, 0.2)),
  () => person((s) => s.rod([0, -0.1, -0.1], [0, 0.72, 0.5], [0.025, 0.012], "#8a6440", { sides: 5 }).rod([0, 0.72, 0.5], [0, 0.3, 0.5], [0.006, 0.006], PAPER, { sides: 3 }), (s) => fish(s, -0.36, 0.2, 0.2)),
  () => person((s) => spear(s), leftHand((s) => put(s, shield(new Solid()), [0, 0.05, 0.08], 0.95))),
  () => person((s) => s.box([-0.12, -0.04, 0.02], [0.12, 0.2, 0.08], "#8c4a3f").box([-0.1, -0.02, 0.08], [0.1, 0.18, 0.09], PAPER), all(cloak("#4f6f8c"), (s) => s.ball([0, 0.56, 0.22], [0.16, 0.17, 0.1], "#f1ece4", { sides: 8, rows: 5 }))),
  () => put(new Solid(), person(hammer(WOOD, 0.9), apron("#d9c4a4")), [0, 0, 0], 0.8),
  () => person(null, all(cap("#c99f63"), leftHand((s) => s.box([-0.05, -0.05, 0.02], [0.72, 0.4, 0.05], PAPER).box([0.06, 0.1, 0.05], [0.28, 0.28, 0.056], "#7d9d4e").box([0.36, 0.04, 0.05], [0.58, 0.22, 0.056], "#c8553d")))),
  () => person((s) => s.rod([0, 0.04, 0.06], [0, 0.34, 0.06], [0.03, 0.03], "#e0b050", { sides: 6 }).rod([0, 0.42, 0.04], [0, 0.42, 0.08], [0.1, 0.1], "#e0b050", { sides: 9 }).box([0, 0.06, 0.04], [0.12, 0.1, 0.08], "#e0b050"), cap("#7d6a4d")),
  () => person(null, all(cloak("#a8453c"), (s) => { s.rod([0, 0.88, 0], [0, 1.02, 0], [0.22, 0.25], "#e0b050", { sides: 10 }); for (const [x, z] of around(5, 0.22)) s.rod([x, 1, z], [x, 1.14, z], [0.05, 0], "#e0b050", { sides: 4 }); })),
  () => person(axe, all(cap("#5d7a45"), beside(sapling, [-0.42, 0, 0.25]))),
  () => person((s) => s.rod([0, -0.1, 0.1], [0, 0.06, 0.1], [0.12, 0.18], "#b98a58", { sides: 9 }).ball([0, 0.08, 0.1], [0.16, 0.1, 0.16], "#7fae5a", { sides: 8, rows: 4 }), hat("#e2c46e", 0.42)),
  () => person((s) => s.box([-0.015, -0.02, 0.02], [0.015, 0.14, 0.62], IRON).box([-0.04, -0.06, -0.08], [0.04, 0.16, 0.08], WOOD), apron("#d9c4a4")),
  () => person(hammer("#6e7177"), all(cap("#8d9197"), (s) => put(s, stones(), [-0.5, 0, 0.35], 0.8, 0, (k) => k < 9))),
  () => person((s) => s.rod([0, 0.02, 0.06], [0, 0.18, 0.26], [0.03, 0.05], PAPER, { sides: 7 }).rod([0, 0.18, 0.26], [0, 0.4, 0.34], [0.05, 0.11], "#d9c7a0", { sides: 8 }), all(cap("#8d9197"), cloak("#4f6f8c"))),
  () => person((s) => s.rod([0, 0.06, 0.03], [0, 0.72, 0.16], [0.04, 0.012], "#c9ced4", { sides: 4 }).box([-0.1, 0.03, 0], [0.1, 0.07, 0.06], DARK), all(cap("#8d9197"), leftHand((s) => put(s, shield(new Solid()), [0, 0.05, 0.08], 0.95)))),
  () => person((s) => shaft(s, -0.32, 0.8), all(pack("#7d6a4d"), hat("#6f7d4e", 0.34, 0.2))),
  () => person((s) => s.ball([0, 0.06, 0.08], [0.15, 0.13, 0.15], "#b5794c", { sides: 9, rows: 5, from: 0.45 }).ball([0, 0.06, 0.08], [0.13, 0.07, 0.13], "#7fae5a", { sides: 8, rows: 4, to: 0.5 }), all(cloak("#f1ece4"), (s) => s.box([-0.04, 0.34, 0.26], [0.04, 0.56, 0.3], "#c8553d").box([-0.11, 0.41, 0.26], [0.11, 0.49, 0.3], "#c8553d"))),
  () => person((s) => s.rod([0, -0.06, 0.1], [0, 0.14, 0.1], [0.15, 0.18], "#4a4b51", { sides: 10 }).rod([0, 0.14, 0.1], [0, 0.15, 0.1], [0.16, 0.16], "#c07a3c", { sides: 10 }), all(apron(PAPER), (s) => s.rod([0, 0.9, 0], [0, 1.02, 0], [0.19, 0.19], PAPER, { sides: 10 }).ball([0, 1.07, 0], [0.25, 0.13, 0.25], PAPER, { sides: 10, rows: 5 }))),
  () => person(null, all(pack("#efe6d2"), apron(PAPER), (s) => sack(s, -0.42, 0, 0.3, "#efe6d2"))),
  () => person(null, beside(hunter, [-0.48, 0, 0.25], 0.72, 0.3)),
  () => person((s) => s.rod([0, -0.1, 0.06], [0, 0.5, 0.06], [0.022, 0.022], "#e0b050", { sides: 6 }).rod([-0.26, 0.48, 0.06], [0.26, 0.48, 0.06], [0.018, 0.018], "#e0b050", { sides: 5 }).rod([-0.25, 0.26, 0.06], [-0.25, 0.3, 0.06], [0.03, 0.1], "#e0b050", { sides: 8 }).rod([0.25, 0.26, 0.06], [0.25, 0.3, 0.06], [0.03, 0.1], "#e0b050", { sides: 8 }), all(hat("#4f6f8c", 0.34), pack("#a8648c"))),
  () => person(null, (s) => { s.rod([-0.6, 0.8, -0.06], [0.6, 0.8, -0.06], [0.035, 0.035], "#8a6440", { sides: 6 }); for (const x of [-0.58, 0.58]) { s.rod([x, 0.8, -0.06], [x, 0.4, -0.06], [0.012, 0.012], PAPER, { sides: 4 }); put(s, pailWater(pail(new Solid())), [x, 0.36, -0.06], 1.05); } }),
  () => person((s) => shaft(s, -0.3, 0.5).box([-0.1, 0.48, 0.05], [0.1, 0.76, 0.1], IRON), all(cap("#5d5348"), cloak("#6b6f7d"))),
];
const bowed = () => bow(new Solid());

export const BUILDINGS = 30; // the first so many of the table
const UPGRADES = 61; // and from here on what is no row of it
/** Is row k about somebody and not about something that is built? */
export const isPerson = (k) => k >= BUILDINGS && k < UPGRADES;

/** What a village can choose and what is no row of the engine's table, in the order of MORE in advances.js. */
const MORE = [
  () => {
    const solid = new Solid();
    for (const [x, z, size] of [[-0.38, 0.1, 1], [0.34, 0.26, 0.8], [0.12, -0.36, 0.66]]) {
      solid.ball([x, 0.3 * size, z], [0.34 * size, 0.3 * size, 0.34 * size], "#b0643f", { sides: 12, rows: 7 });
      solid.rod([x, 0.52 * size, z], [x, 0.66 * size, z], [0.2 * size, 0.25 * size], "#9a5334", { sides: 12 });
    }
    return solid;
  },
  () => {
    const solid = new Solid().rod([-0.7, 0, 0], [-0.7, 0.9, 0], [0.04, 0.04], DARK, { sides: 6 }).rod([0.7, 0, 0], [0.7, 0.9, 0], [0.04, 0.04], DARK, { sides: 6 }).rod([-0.74, 0.88, 0], [0.74, 0.88, 0], [0.03, 0.03], WOOD, { sides: 6 });
    for (const x of [-0.45, -0.15, 0.15, 0.45]) solid.rod([x, 0.86, 0], [x, 0.4, 0], [0.04, 0.17], "#6f9a52", { sides: 8 });
    return solid;
  },
  () => {
    const solid = put(new Solid(), field(), [0, 0, 0], 0.9);
    solid.ball([0.55, 0.02, 0.6], [0.34, 0.34, 0.3], "#4d3826", { sides: 9, rows: 5, to: 0.5 });
    return solid.ball([0.28, 0.02, 0.78], [0.2, 0.2, 0.18], "#5a4430", { sides: 8, rows: 4, to: 0.5 });
  },
  () => put(put(new Solid(), field(), [0, 0, 0], 0.9), pailWater(pail(new Solid())), [0.5, 0.56, 0.66], 2.1),
  () => {
    const solid = put(new Solid(), field(), [-0.2, 0, 0], [0.7, 0.9, 0.9]);
    solid.box([0.44, 0, -0.85], [0.86, 0.05, 0.85], "#8a6a48").box([0.52, 0.05, -0.85], [0.78, 0.065, 0.85], "#5b93ad");
    for (const z of [-0.6, -0.1, 0.4]) solid.ball([0.9, 0.02, z], [0.1, 0.12, 0.2], "#7a5c3e", { sides: 7, rows: 4, to: 0.5 });
    return solid;
  },
  () => {
    const solid = new Solid().box([-0.9, 0, -0.5], [0.9, 0.04, 0.5], EARTH);
    for (const x of [-0.45, 0.45]) put(solid, track(), [x, 0.04, 0], 0.95, Math.PI / 2);
    return put(put(solid, cart(), [0.3, 0.06, 0], 0.85, Math.PI / 2), painted(lumps(), "#b0603a"), [0.3, 0.36, 0], 0.62);
  },
  () => {
    const guard = person((s) => spear(s), leftHand((s) => put(s, shield(new Solid()), [0, 0.05, 0.08], 0.95)));
    const solid = new Solid();
    for (const [x, z] of [[-0.5, 0.3], [0.5, 0.3], [0, -0.35]]) put(solid, guard, [x, 0, z], 0.8);
    return solid;
  },
  () => room(HALL, true),
  () => room(OFFICE),
  vault,
  () => room(LOFT),
  () => {
    const solid = put(new Solid(), field(), [0, 0, 0], 0.9);
    solid.box([-0.9, 0, -0.9], [0.9, 0.3, -0.78], ROCKS[1]).box([-0.9, 0, -0.78], [-0.78, 0.22, 0.8], ROCKS[1]).box([0.78, 0, -0.78], [0.9, 0.22, 0.8], ROCKS[1]);
    for (const x of [-0.82, 0.82]) solid.rod([x, 0, -0.8], [x, 1.3, -0.8], [0.04, 0.04], WOOD, { sides: 6 }).rod([x, 0, 0.1], [x, 0.8, 0.1], [0.04, 0.04], WOOD, { sides: 6 });
    // Mats of straw, one over the other, that leave the front of the beds open.
    for (const k of [0, 1, 2, 3, 4]) solid.box([-0.88, 1.24 - 0.11 * k, -0.9 + 0.22 * k], [0.88, 1.3 - 0.11 * k, -0.64 + 0.22 * k], STRAW);
    return solid;
  },
];
/** A chest with bands of iron, half in the ground. */
function vault() {
  const solid = new Solid().box([-0.72, 0, -0.5], [0.72, 0.1, 0.5], ROCKS[1]);
  solid.box([-0.55, 0.1, -0.34], [0.55, 0.52, 0.34], DARK).box([-0.59, 0.52, -0.38], [0.59, 0.72, 0.38], WOOD);
  for (const x of [-0.36, 0.36]) solid.box([x - 0.05, 0.1, -0.4], [x + 0.05, 0.75, 0.4], IRON);
  return solid.box([-0.09, 0.4, 0.34], [0.09, 0.6, 0.42], "#e0b050");
}

/** Piece k of the table, with how tall it is. */
export function piece(k) {
  const solid = (k < UPGRADES ? PIECES[k] : MORE[k - UPGRADES])();
  let [tall, wide] = [0, 0];
  for (let at = 0; at < solid.points.length; at += CORNER) {
    tall = Math.max(tall, solid.points[at + 1]);
    wide = Math.max(wide, Math.abs(solid.points[at]), Math.abs(solid.points[at + 2]));
  }
  return { solid, tall, wide };
}

/**
 * What row k of the table, a trade, wears and holds on the island: as on the map, so that one knows them by it in both.
 * Nothing of it has the colour of a village, and nothing of it tells a clan.
 */
export function outfit(k) {
  taken = { left: new Solid(), right: new Solid() };
  const worn = PIECES[k]();
  const { left, right } = taken;
  taken = null;
  return { worn, left, right };
}
