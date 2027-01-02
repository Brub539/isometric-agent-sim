// Homes, each to be told at a glance: a windbreak, a leaning screen of brushwood; a hut, round under a cone
// of thatch; and a house, set around the hut load by load, of logs or stones, with a gabled roof and a
// chimney. What is worn is seen to be missing. The roof lifts off for whoever looks closely, and the
// walls in front come down.

import { core } from "./cores.js";
import { Doors } from "./doors.js";
import { DOOR, HALF, LAYER, LOADS, STATE, TALL, WALLED, WATTLE, built, kind } from "./house.js";
import { widened } from "./insides.js";
import { OF_STRAW, Solid, around, own } from "./solids.js";
import { SWITCHES } from "./switches.js";
import { rgb } from "./theme.js";

const PALE = "#d9d2c3"; // a roof that a view has nothing to say about
const RIDGE = 0.5; // height of the roof above the walls
const BARS = 5; // strips on each side of it
const LOG = "#9a7350";
const ROCKS = ["#b9b5ad", "#a9a59e", "#c4c0b7", "#9f9b95"];
const ROOFS = 0.55; // how much of the snow stays on them: one should see whose they are
const THATCH = [own("#f2e9d8", 0.72, OF_STRAW), own("#e6dbc6", 0.72, OF_STRAW)]; // with the colour of the group
const HIDE = [own("#d9c4a4", 0.72), own("#c8b190", 0.72)]; // and on a windbreak: darker than any ground
const STRAW = [own("#f6e8c6", 0.7, OF_STRAW), own("#e8d6aa", 0.7, OF_STRAW)]; // and on a hut
const BRUSH = ["#8d7a4a", "#77703f", "#9c8653"];
const SCREEN_HIGH = 0.72;
const SECTORS = 10; // of a hut
const EAVES = [0.62, 0.35]; // of a hut: how far out, and how high
const TOP = 0.98; // of its roof
const HALF_ROOFED = (WALLED + LOADS) / 2; // loads
const WITHIN = 0.86; // size of a hut around which a house goes up
const CONE = 20; // part: the top of its roof, which comes before the rest of it
const ORDER = [2, 3, 1, 0]; // in which the sides of a house are set: the front last

/** Turns a point of the front wall to side k of the home: front, right, back, left. */
const toSide = (k, [x, y, z]) => [[x, y, z], [z, y, -x], [-x, y, -z], [-z, y, x]][k];

/** Every layer of the walls: its load, its place in that load, its side, height and where it runs. */
function layers(draw) {
  for (let load = 0; load < WALLED; load++)
    for (let k = 0; k < 3; k++) {
      const [side, layer] = [ORDER[load % 4], 3 * (load >> 2) + k];
      const gap = side === 0 && layer < 5; // for the door
      for (const [from, to] of gap ? [[-HALF, -DOOR], [DOOR, HALF]] : [[-HALF, HALF]]) draw(load * 10 + k, side, layer, from, to);
    }
}

/** Part: which of the three logs of a load it is, plus 10 for each load. */
export function logs() {
  const solid = new Solid();
  layers((part, side, layer, from, to) => {
    const ends = [from, to].map((x) => toSide(side, [x + (Math.abs(x) === HALF ? Math.sign(x) * 0.07 : 0), (layer + 0.5) * LAYER, HALF]));
    solid.part(part).rod(...ends, [0.072, 0.072], LOG, { sides: 6 });
  });
  return solid;
}

/** The same walls of stones. */
export function masonry() {
  const solid = new Solid();
  layers((part, side, layer, from, to) => {
    const n = Math.max(1, Math.round((to - from) / 0.32));
    const cut = (k) => (k <= 0 ? from - (from === -HALF ? 0.07 : 0) : k >= n ? to + (to === HALF ? 0.07 : 0) : from + ((to - from) * (k + (layer % 2 ? 0.25 : -0.15))) / n);
    for (let k = 0; k < n; k++) {
      const [a, b] = [[cut(k) + 0.006, layer * LAYER, HALF - 0.08], [cut(k + 1) - 0.006, (layer + 1) * LAYER - 0.008, HALF + 0.06 + 0.02 * ((k + layer) % 2)]].map((p) => toSide(side, p));
      solid.part(part).box(a.map((v, i) => Math.min(v, b[i])), a.map((v, i) => Math.max(v, b[i])), ROCKS[(layer * 2 + k * 3 + side) % 4]);
    }
  });
  return solid;
}

/** A round hut. Part: 0 to 9 for the bundles of thatch in the order in which they go, CONE for its top, 30 and more for the walls. */
export function hut() {
  const solid = new Solid();
  const foot = around(SECTORS, WATTLE.reach, -Math.PI / SECTORS);
  const at = ([x, z], y) => [x, y, z];
  // The thatch falls in a curve, like a bell. Its hem is cut by hand, and a second layer lies over the first.
  const hem = (i) => 1 + 0.035 * Math.sin(i * 2.4) + (i % 2 ? 0.02 : -0.03);
  const bell = (i, [r, y], ragged = 0) => {
    const angle = -Math.PI / SECTORS + (i * Math.PI) / SECTORS;
    const out = r * (ragged ? hem(i) : 1);
    return [out * Math.sin(angle), y - (ragged ? 0.045 * (i % 2) + 0.02 * Math.sin(i * 1.7) : 0), out * Math.cos(angle)];
  };
  const layer = (from, to, rings, colour) => {
    for (let i = from; i < to; i++)
      for (let j = 0; j < rings.length - 1; j++) {
        const [low, high] = [rings[j], rings[j + 1]];
        const slope = [high[1] - low[1], low[0] - high[0]];
        const corner = (k, ring, ragged) => {
          const angle = -Math.PI / SECTORS + (k * Math.PI) / SECTORS;
          const long = Math.hypot(...slope);
          solid.corner(bell(k, ring, ragged), [(Math.sin(angle) * slope[0]) / long, slope[1] / long, (Math.cos(angle) * slope[0]) / long], colour);
        };
        const ragged = j === 0 ? 1 : 0;
        for (const [k, ring, r] of [[i, low, ragged], [i + 1, low, ragged], [i + 1, high, 0]]) corner(k, ring, r);
        if (high[0] > 0.02) for (const [k, ring, r] of [[i, low, ragged], [i + 1, high, 0], [i, high, 0]]) corner(k, ring, r);
      }
  };
  for (let k = 0; k < SECTORS; k++) {
    const [a, b] = [foot[k], foot[(k + 1) % SECTORS]];
    if (k) {
      solid.part(30 + k).face([at(a, 0), at(b, 0), at(b, WATTLE.tall), at(a, WATTLE.tall)], k % 2 ? "#b08a5c" : "#a67f53");
      for (const y of [0.1, 0.24]) solid.rod(at(a, y), at(b, y), [0.026, 0.026], "#8a6742", { sides: 5, caps: false });
    }
    solid.part(k ? 30 + k : 31).rod(at(a, 0), at(a, WATTLE.tall), [0.035, 0.035], LOG, { sides: 6, caps: false });
    layer(2 * k, 2 * k + 2, [[EAVES[0], EAVES[1] - 0.005], [0.5, 0.465], [0.36, 0.64]], (solid.part((k * 7) % 10), STRAW[k % 2]));
    layer(2 * k, 2 * k + 2, [[0.425, 0.6], [0.27, 0.77], [0.13, 0.9], [0, TOP]], (solid.part(CONE), STRAW[(k + 1) % 2]));
  }
  solid.part(CONE).turned([[0.09, TOP - 0.1], [0.1, TOP - 0.05], [0.055, TOP], [0.075, TOP + 0.05], [0, TOP + 0.13]], "#d9ba78", { sides: 7 });
  return solid;
}

/** Part: which of the strips of thatch it is, in the order in which they go; 20 for what stays. */
export function roof() {
  const solid = new Solid();
  const [eave, long] = [HALF + 0.17, HALF + 0.12];
  const drop = (RIDGE * (eave - HALF)) / HALF;
  for (const side of [-1, 1])
    for (let k = 0; k < BARS; k++) {
      const [z0, z1] = [k, k + 1].map((n) => -long + (2 * long * n) / BARS);
      solid.part(((k * 2 + (side > 0 ? 1 : 0)) * 7) % 10);
      const low = (y, z) => [side * eave, -drop + y, z];
      const top = (y, z) => [0, RIDGE + y, z];
      const thick = 0.1;
      const faces = [
        [low(thick, z0), low(thick, z1), top(thick, z1), top(thick, z0)],
        [low(0, z1), low(0, z0), top(0, z0), top(0, z1)],
        [low(0, z0), low(0, z1), low(thick, z1), low(thick, z0)],
        [low(0, z1), top(0, z1), top(thick, z1), low(thick, z1)],
        [top(0, z0), low(0, z0), low(thick, z0), top(thick, z0)],
      ];
      for (const face of faces) solid.face(side > 0 ? face.toReversed() : face, THATCH[k % 2]);
    }
  solid.part(20).rod([0, RIDGE + 0.05, -long - 0.03], [0, RIDGE + 0.05, long + 0.03], [0.05, 0.05], LOG);
  for (const z of [-HALF, HALF]) {
    const gable = [[-HALF, 0, z], [HALF, 0, z], [0, RIDGE, z]];
    solid.face(z > 0 ? gable : gable.toReversed(), "#8a6748");
  }
  // A chimney at the back, once half of the roof is on.
  for (let k = 0; k < 9; k++) {
    const [y, half] = [k * 0.16 - TALL, 0.12 - 0.004 * k];
    solid.part(21).box([-half + 0.24, y, -HALF - 0.29], [half + 0.24, y + 0.152, -HALF - 0.09], ROCKS[(k * 3) % 4]);
  }
  return solid;
}

/** A screen of branches around the back, leaning over whoever sits before it, with a hide thrown over. Part: which piece, in the order in which they go; 20 for the ribs. */
function windbreak() {
  const solid = new Solid();
  const pieces = 6;
  const rib = (k) => {
    const angle = Math.PI + ((k / pieces) * 2 - 1) * 1.3;
    return (up) => {
      const out = 0.66 - 0.4 * up ** 1.5;
      return [out * Math.sin(angle), SCREEN_HIGH * up, out * Math.cos(angle)];
    };
  };
  for (let k = 0; k <= pieces; k++) {
    const at = rib(k);
    solid.part(20).rod(at(0), at(0.55), [0.034, 0.03], LOG, { sides: 5, caps: false });
    solid.rod(at(0.55), at(1.08 + 0.1 * (k % 2)), [0.03, 0.016], LOG, { sides: 5, caps: false });
  }
  for (let k = 0; k < pieces; k++) {
    const [a, b] = [rib(k), rib(k + 1)];
    solid.part((k * 5 + 2) % pieces);
    /** Pale outside, dark within, `off` tiles above the ribs. */
    const cover = (low, up, off, colour) => {
      const corners = [a(low), b(low), b(up), a(up)];
      solid.face(corners.map(([x, y, z]) => [x * (1 + off), y + off, z * (1 + off)]), colour);
      if (off < 0.05) solid.face(corners.toReversed(), "#5f5434");
    };
    [[0, 0.3], [0.3, 0.6], [0.6, 0.9]].forEach(([low, up], n) => cover(low, up, 0.03, BRUSH[(k + n) % 3]));
    if (k > 0 && k < pieces - 1) {
      [[0.4, 0.7], [0.7, 1]].forEach(([low, up]) => cover(low, up, 0.06, HIDE[k % 2]));
      // It hangs over the edge, so that its colour shows from the front as well.
      const inside = ([x, y, z]) => [x * 0.9, y, z * 0.9];
      solid.face([b(0.72), a(0.72), a(1), b(1)].map(inside), HIDE[k % 2]);
    }
  }
  return solid;
}

/** `made` picks what stands in timber or in stone: stones are set first. */
const walls = (made) => `${STATE}
void main() {
  float load = floor(part / 10.0), k = mod(part, 10.0);
  float side = float[4](${ORDER.map((n) => `${n}.0`)})[int(mod(load, 4.0))], angle = side * 1.5708;
  float layer = 3.0 * floor(load / 4.0) + k;
  vec2 out_ = spin(vec2(sin(angle), cos(angle)), dress.w);
  float before = smoothstep(0.0, 0.35, dot(out_, normalize(eye.xz - spot.xz)));
  float there = min(grown(k, 3.0 * (state.x - load)), grown(layer, 1.0 + 8.0 * (1.0 - smoothstep(0.0, 0.95, state.z * before))));
  if (${made}) there = 0.0;
  vec3 p = point;
  p.y = layer * ${LAYER} + (p.y - layer * ${LAYER}) * there;
  if (there == 0.0) p = vec3(0);
  stand(p, facing);
}`;

/** A roof that changes hands takes on the colour of the new group strip by strip. */
const ROOF = `${STATE}
layout(location = 7) in vec4 was; // the colour it had, and how many strips have the new one
void main() {
  vec3 p = point;
  float left = part == 21.0 ? step(state.x, 5.0) : part >= 20.0 ? 1.0 : grown(part, 10.0 - state.x);
  p = mix(vec3(0, ${RIDGE}, p.z), p, left);
  p.y += ${TALL} + (part == 21.0 ? 0.0 : 1.5 * state.z * state.z);
  stand(p, facing);
  if (part < 20.0 && part >= was.w) tone = paint.rgb * mix(vec3(1), was.rgb, share());
  open += was.w > 15.0 ? 0.0 : 10.0; // a view may colour roofs, or leave this one as pale as the ground
  fade = part == 21.0 ? 0.0 : smoothstep(0.35, 0.95, state.z);
}`;

const ROUND = `${STATE}
layout(location = 7) in vec4 was;
void main() {
  vec3 p = point;
  float left = part >= 30.0 ? 1.0 : part == ${CONE}.0 ? step(state.x, 8.0) : grown(part, 10.0 - state.x);
  p = mix(vec3(0.0, ${TOP}, 0.0), p, left);
  if (part >= 30.0) {
    float angle = (part - 30.0) * ${((2 * Math.PI) / SECTORS).toFixed(4)};
    vec2 out_ = spin(vec2(sin(angle), cos(angle)), dress.w);
    p.y *= 1.0 - 0.75 * state.z * smoothstep(0.0, 0.35, dot(out_, normalize(eye.xz - spot.xz)));
  } else p.y += 1.5 * state.z * state.z;
  stand(p, facing);
  if (part < 20.0 && part >= was.w) tone = paint.rgb * mix(vec3(1), was.rgb, share());
  open += was.w > 15.0 ? 0.0 : 10.0; // a view may colour roofs, or leave this one as pale as the ground
  fade = part >= 30.0 ? 0.0 : smoothstep(0.35, 0.95, state.z);
}`;

const SCREEN = `${STATE}
void main() {
  vec3 p = point;
  float left = part >= 20.0 ? 1.0 : grown(part, 6.0 * state.x);
  p = mix(vec3(0.0, 0.0, -0.5), p, left);
  p.y *= (0.75 + 0.25 * state.x) * (1.0 - 0.55 * state.z);
  stand(p, facing);
}`;

const FRONT = { eaves: TALL, door: 1, inward: 0 }; // of a house
const ENTRY = { eaves: EAVES[1] + 0.03, door: 0.68, inward: HALF - WATTLE.reach }; // and of a hut

export class Homes {
  constructor(gl) {
    this.logs = kind(gl, logs(), walls("load < state.y - 0.5"));
    this.stones = kind(gl, masonry(), walls("load >= state.y - 0.5"));
    this.roofs = kind(gl, roof(), ROOF, true);
    this.huts = kind(gl, hut(), ROUND, true);
    this.screens = kind(gl, windbreak(), SCREEN);
    this.doors = new Doors(gl);
    this.kinds = [this.logs, this.stones, this.roofs, this.huts, this.screens, ...this.doors.kinds];
  }

  gather(view, dt) {
    const { now, land, past } = view;
    const { time } = view.moves;
    this.kinds.forEach(({ rows }) => rows.clear());
    now.house.forEach((t, h) => {
      const strength = now.strength[h];
      if (strength <= 0 || core(now, h)) return; // those are drawn as what they are, in buildings.js
      const stands = view.standing.of(t);
      const { x, y } = stands;
      if (!view.camera.sees(x, y)) return;
      const shown = view.lens?.home?.(now, h);
      const [is, was, strips] = shown !== undefined ? [shown ?? PALE, shown ?? PALE, shown ? 10 : 20] : past.colours(t, now, time);
      const [colour, old] = [is, was].map((name) => rgb(name).map((c) => c / 255));
      const at = (x, y) => [x, land.at(x, y), y, 1, ...colour, land.outlook(t)];
      const [house, hut] = [at(x, y), at(stands.hx, stands.hy)];
      const [large, small] = [[...stands.house, 0], [...stands.hut, 0]];
      const [open, tilt] = [view.openness(t), past.tremor(t, time)];
      const { screen, whole, loads, rocks } = built(now, h);
      if (screen) return this.screens.rows.add(...hut, whole, 0, open, tilt, 0, 0, 0, 0, ...small);
      const alone = stands.wide * stands.deep === 1;
      // While one looks into a hut it is as wide as its square.
      const wider = loads < 0.5 || !alone ? widened(open) : WITHIN + (SWITCHES.insides ? (1 - WITHIN) * open : 0);
      const inner = small.map((v, k) => (k === 1 || k === 3 ? v : v * wider));
      if (loads > 0) {
        if (loads > rocks) this.logs.rows.add(...house, loads, rocks, open, tilt, 0, 0, 0, 0, ...large);
        if (rocks > 0) this.stones.rows.add(...house, loads, rocks, open, tilt, 0, 0, 0, 0, ...large);
      }
      const front = past.front(h, now, time, dt);
      const walled = loads > 3.5;
      this.doors.add(front, walled ? house : hut, walled ? large : inner, walled ? FRONT : ENTRY, open, tilt, view.camera.distant);
      // One lives in the hut until half of the roof is on. So there is always a roof in the colour of the group.
      if (loads < HALF_ROOFED) this.huts.rows.add(...hut, 10 * (1 - whole), 0, open, tilt, ...old, strips, ...inner);
      if (loads <= WALLED || open > 0.97) return;
      this.roofs.rows.add(...house, (10 * (LOADS - loads)) / (LOADS - WALLED), 0, open, tilt, ...old, strips, ...large);
    });
    this.kinds.forEach(({ model, rows }) => model.load(rows, view.camera));
  }

  draw(scene) {
    for (const { programs: pair, model } of this.kinds) {
      if (!model.copies) continue;
      (scene.shading ? pair.shade : pair.lit).use({ ...scene, snowy: ROOFS });
      model.draw(scene);
    }
  }
}
