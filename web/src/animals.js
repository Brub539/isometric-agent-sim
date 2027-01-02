// The animals: wolves, cattle, boars and snakes, in the order of KIND_NAMES in the engine. Those that a family keeps
// wear a collar in the colour of its group, and one that is led has a rope around its neck.

import { Model, Rows } from "./gl.js";
import { LONG } from "./measures.js";
import { BOAR, CATTLE, SNAKE, WOLF } from "./names.js";
import { OF_FUR, Solid, made, own, programs } from "./solids.js";
import { chance, rgb } from "./theme.js";
import { tread } from "./tread.js";

const WIDE = 12; // numbers for each of them
const GROWN_AT = 400; // ticks, as in the engine
const [BODY, HEAD, LEG, SPINE, TAIL, EARS] = [0, 1, 2, 6, 7, 8]; // legs are parts 2 to 5
const GRAZES = [0, 0.95, 0.5, 0]; // how far each kind bends its head to the ground where it stands still
const LOWERS = [0, 1.2, 1, 0]; // and how far it lowers it to strike
const HIDES = ["#838a97", "#a3795a", "#5d4f47", "#7f8f3a"];
const [HAND, NECK] = [0.23, 0.5]; // tiles over the ground: where a rope is held, and of its size where it is tied
const ROPE = 2.2; // tiles that one is long
const SAG = 0.1; // tiles that a rope hangs through
const JUMP = 5; // tiles in a tick: farther than anything runs, so it is another animal
const SICKLY = [0.84, 0.9, 0.72]; // what is left of its colours
const LAGS = 1.5; // how fast the place where it has been of late follows it; more is faster
const [LEAVES, STOPS] = [0.5, 0.2]; // tiles from there from which on it is under way, and up to which it stands again
const SHRINKS = 0.2; // how much smaller they are drawn in a crowd
const HERD = 6; // tiles in which a herd looks the same way
const STRIDE = 1.6; // steps to a tile
const [LEAPS, LUNGE, CLOSE] = [0.45, 0.42, 0.55]; // seconds that a charge takes, tiles that it goes forward, and how near it gets
const ASIDE = 2; // tiles from where it is to where it is drawn, at most
// Where a body is wide, in parts of its size: discs along it, ahead of its middle, how wide they are, and how much wider
// the last one is, which has its snout or its horns in it.
const DISCS = [[[-0.22, 0.06, 0.34, 0.56], 0.15, 0.9], [[-0.26, 0, 0.27, 0.58], 0.19, 2.1], [[-0.2, 0.04, 0.28, 0.5], 0.19, 1], [[-0.34, -0.12, 0.12, 0.4], 0.08, 1.2]];
const COATS = 8; // kinds of coat among those of a kind
const SPECKS = 4; // pixels to a tile below which they are only specks, and left out
const [MANY, ROUGHER] = [60, 0.7]; // in sight, from which on each has as few corners as if it were that much smaller
const PLAIN = 48; // tiles of distance from which on the simple ones will do

const [AFAR, NEAR] = ["30.0", "11.0"]; // pixels to a tile between which their coat fades into the ground

const SHAPE = `
uniform sampler2D ground;
uniform vec2 size; // of the land, in tiles
layout(location = 6) in vec4 gait; // steps, and the number of its coat before the point; how fast; head down; lying, and 2 more for a sick one
vec2 turned(vec2 p, float a) { float s = sin(a), c = cos(a); return vec2(p.x * c - p.y * s, p.y * c + p.x * s); }
void main() {
  float ill = step(1.5, gait.w), lies = gait.w - 2.0 * ill;
  float coat = floor(gait.x), steps = gait.x * 6.2832, who = coat * 1.7 + spot.w * 50.0;
  float calm = 1.0 - clamp(gait.y * 2.0, 0.0, 1.0);
  vec3 p = point, n = facing;
  if (part == ${SPINE}.0) p.x += (0.07 + 0.03 * gait.y) * sin(p.z * 10.0 - steps);
  else if (part >= ${LEG}.0 && part < ${SPINE}.0) {
    // Each leg swings from the hip, and its foot is lifted on the way forward.
    float turn = steps + (part == 2.0 ? 0.0 : part == 5.0 ? 0.6 : part == 3.0 ? 3.1416 : 3.7416);
    float swing = sin(turn) * 0.55 * gait.y, hip = 0.36;
    p.y += max(0.0, cos(turn)) * 0.07 * gait.y * smoothstep(0.3, 0.0, p.y);
    vec2 q = turned(vec2(p.y - hip, p.z), -swing);
    p.yz = vec2(hip + q.x, q.y);
    p.y = mix(p.y, max(p.y, 0.27), lies);
  } else if (part == ${TAIL}.0) {
    vec2 root = vec2(0.5, -0.38);
    float k = clamp((root.x - p.y) * 2.2 + (root.y - p.z) * 1.2, 0.0, 1.0);
    p.x += k * (0.1 * sin(time * 2.3 + who) + 0.08 * sin(steps) * gait.y);
  }
  if (part == ${HEAD}.0 || part == ${EARS}.0) {
    // It chews with its head down, nods as it goes, and looks around now and then.
    vec2 neck = vec2(0.45, 0.28);
    if (part == ${EARS}.0) p.y += 0.025 * step(0.93, sin(time * 1.3 + who * 2.0)) * sin(time * 40.0);
    float down = gait.z * (1.0 + 0.06 * sin(time * 5.0 + who)) + 0.1 * gait.y * sin(steps * 2.0) + 0.04 * calm * sin(time * 1.1 + who);
    vec2 q = turned(vec2(p.y, p.z) - neck, down);
    p.yz = neck + q;
    n.yz = turned(n.yz, down);
    float looks = calm * (1.0 - smoothstep(0.0, 0.3, gait.z)) * 0.5 * sin(time * 0.43 + who * 2.3);
    p.xz = spin(p.xz - vec2(0, 0.2), looks) + vec2(0, 0.2);
  }
  if (part == ${BODY}.0) p.x *= 1.0 + 0.025 * sin(time * 1.8 + who);
  p.y += 0.03 * abs(sin(steps)) * gait.y - 0.25 * lies;
  settle(p, n, visible(spot.w, 2.5));
  // No two coats are quite alike, and some are spotted.
  if (stuff > 4.5) {
    float shade = fract(coat * 0.618);
    vec3 coated = tone * mix(vec3(0.68, 0.62, 0.6), vec3(1.3, 1.24, 1.16), shade);
    if (coat > 5.5 && part != ${HEAD}.0) coated = mix(coated, vec3(0.93, 0.88, 0.8), smoothstep(0.1, 0.25, sin(point.z * 9.0 + coat) * cos(point.y * 11.0 + point.x * 9.0)));
    tone = coated;
  }
  // From afar their coat takes on the ground they stand on: it is the people who should stand out.
  vec4 below = texture(ground, spot.xz / size);
  float far = smoothstep(${NEAR}, ${AFAR}, 1.0 / (pixel * distance(eye, spot.xyz)));
  tone = mix(mix(below.rgb, vec3(0.95, 0.965, 0.98), below.a) * 0.8, tone, 0.45 + 0.55 * far) * mix(vec3(1), vec3(${SICKLY}), ill);
}`;

const LINE = `
layout(location = 6) in vec4 end; // from its one end to the other, and how far it hangs through
void main() {
  float k = point.z;
  vec3 p = end.xyz * k + vec3(point.xy * visible(1.0, 40.0), 0.0);
  p.y -= end.w * 4.0 * k * (1.0 - k);
  settle(p, vec3(0, 1, 0), 1.0);
}`;

const round = { sides: 8, rows: 5 };
const slim = { sides: 5, caps: false };
const fur = (tone) => made(tone, OF_FUR);

/** Four legs that stand on hooves or paws. `at`: how far apart they are, across and along. */
function legs(solid, hide, hoof, [across, along], [thigh, shank]) {
  [[-1, 1], [1, 1], [-1, -1], [1, -1]].forEach(([x, z], k) => {
    const [u, v] = [x * across, z * along];
    solid.part(LEG + k).turned([[shank * 0.95, 0], [shank * 1.1, 0.07, hide], [shank, 0.14], [thigh, 0.34], [thigh * 0.7, 0.45]], hoof, { sides: 6, off: [u, v] });
  });
  return solid;
}

function eyes(solid, x, y, z, size = 0.024) {
  for (const side of [-1, 1]) solid.ball([side * x, y, z], [size * 0.7, size, size * 0.8], "#1d1a22", { sides: 6, rows: 4 }).ball([side * (x + 0.006), y + size * 0.35, z + size * 0.5], [size * 0.3, size * 0.3, size * 0.3], "#ffffff", { sides: 4, rows: 2 });
  return solid;
}

/** Two ears that stand up or out: from the head to their tips. */
function ears(solid, [x, y, z], [u, v, w], wide, colour, inner) {
  solid.part(EARS);
  for (const s of [-1, 1]) {
    solid.rod([s * x, y, z], [s * u, v, w], [wide, 0], colour, { sides: 5, caps: false });
    if (inner) solid.rod([s * x, y, z + 0.012], [s * (x + (u - x) * 0.8), y + (v - y) * 0.8, z + (w - z) * 0.8 + 0.012], [wide * 0.6, 0], inner, { sides: 4, caps: false });
  }
  return solid.part(HEAD);
}

export function hunter() {
  const [hide, pale, dark] = [fur(HIDES[WOLF]), fur("#c9ced6"), fur("#5f6672")];
  const solid = legs(new Solid(), hide, "#4d525c", [0.085, 0.25], [0.062, 0.036]);
  // Deep in the chest and slim behind, with a ruff around the neck.
  solid.part(BODY).ball([0, 0.45, 0.15], [0.145, 0.17, 0.25], hide, round).ball([0, 0.47, -0.17], [0.115, 0.125, 0.25], hide, round);
  solid.ball([0, 0.39, 0.17], [0.11, 0.13, 0.2], pale, round).ball([0, 0.55, 0.28], [0.14, 0.14, 0.13], dark, round);
  solid.part(TAIL).rod([0, 0.5, -0.36], [0, 0.4, -0.56], [0.04, 0.075], hide, slim).rod([0, 0.4, -0.56], [0, 0.34, -0.74], [0.075, 0.0], pale, slim);
  solid.part(HEAD).ball([0, 0.63, 0.43], [0.12, 0.11, 0.125], hide, round).ball([0, 0.585, 0.47], [0.09, 0.07, 0.1], pale, round);
  solid.rod([0, 0.6, 0.5], [0, 0.575, 0.66], [0.062, 0.036], pale, { sides: 7 }).ball([0, 0.6, 0.665], [0.026, 0.022, 0.022], "#25222a", { sides: 6, rows: 4 });
  return eyes(ears(solid, [0.065, 0.69, 0.4], [0.085, 0.84, 0.39], 0.045, dark, "#d6b3a6"), 0.06, 0.655, 0.53, 0.022);
}

/** A collar, in the colour of whose it is. On a wild one it is as dark as what is around it. */
const collar = (solid, a, b, r) => solid.rod(a, b, [r, r], own(), { sides: 9, caps: false });

export function cow() {
  const [hide, dark, pale] = [fur(HIDES[CATTLE]), fur("#7d5a42"), fur("#e0cfb2")];
  const solid = legs(new Solid(), hide, "#3b2d25", [0.11, 0.26], [0.078, 0.046]);
  // A heavy body with a hump over the shoulders, a pale belly and shaggy hair on the brow.
  solid.part(BODY).ball([0, 0.46, -0.1], [0.19, 0.185, 0.33], hide, round).ball([0, 0.5, 0.17], [0.19, 0.2, 0.22], hide, round);
  solid.ball([0, 0.38, -0.02], [0.155, 0.14, 0.33], pale, round).ball([0, 0.6, 0.16], [0.12, 0.11, 0.17], dark, round);
  solid.part(TAIL).rod([0, 0.56, -0.41], [0, 0.24, -0.48], [0.022, 0.014], hide, slim).ball([0, 0.2, -0.48], [0.032, 0.06, 0.032], "#3b2a20", { sides: 6, rows: 4 });
  solid.part(HEAD).rod([0, 0.5, 0.28], [0, 0.575, 0.46], [0.145, 0.105], dark, { sides: 8, caps: false });
  collar(solid, [0, 0.535, 0.36], [0, 0.56, 0.42], 0.137);
  solid.ball([0, 0.59, 0.52], [0.112, 0.115, 0.135], dark, round).ball([0, 0.53, 0.635], [0.085, 0.07, 0.07], pale, round);
  for (const s of [-1, 1]) {
    solid.ball([s * 0.035, 0.535, 0.7], [0.014, 0.014, 0.01], "#5a3a2c", { sides: 5, rows: 3 });
    solid.rod([s * 0.06, 0.675, 0.49], [s * 0.2, 0.71, 0.5], [0.034, 0.028], "#f1e8d3", slim).rod([s * 0.2, 0.71, 0.5], [s * 0.255, 0.84, 0.53], [0.028, 0.004], "#f1e8d3", slim);
  }
  for (const [x, z] of [[-0.04, 0.56], [0.045, 0.565], [0, 0.545]]) solid.ball([x, 0.69, z], [0.05, 0.045, 0.05], dark, { sides: 6, rows: 4 });
  return eyes(ears(solid, [0.1, 0.62, 0.47], [0.215, 0.585, 0.455], 0.038, hide), 0.088, 0.61, 0.6, 0.026);
}

export function boar() {
  const [hide, pale, bristle] = [fur(HIDES[BOAR]), fur("#7d6d62"), "#39302b"];
  const solid = legs(new Solid(), hide, "#2b2421", [0.1, 0.22], [0.066, 0.038]);
  solid.part(BODY).ball([0, 0.43, 0.1], [0.185, 0.21, 0.27], hide, round).ball([0, 0.41, -0.15], [0.155, 0.165, 0.24], hide, round).ball([0, 0.34, 0], [0.14, 0.12, 0.28], pale, round);
  for (let k = 0; k < 7; k++) solid.rod([0, 0.62 - 0.013 * k, 0.27 - 0.085 * k], [0, 0.74 - 0.02 * k, 0.2 - 0.09 * k], [0.04, 0], bristle, { sides: 4, caps: false });
  solid.part(TAIL).rod([0, 0.46, -0.37], [0.03, 0.4, -0.45], [0.014, 0.01], hide, slim);
  solid.part(HEAD).rod([0, 0.44, 0.24], [0, 0.4, 0.56], [0.17, 0.085], hide, { sides: 9 });
  collar(solid, [0, 0.44, 0.3], [0, 0.435, 0.35], 0.165);
  solid.rod([0, 0.4, 0.54], [0, 0.385, 0.66], [0.082, 0.06], pale, { sides: 8 }).ball([0, 0.385, 0.665], [0.058, 0.052, 0.018], "#c99a8a", { sides: 8, rows: 4 });
  for (const s of [-1, 1]) solid.rod([s * 0.06, 0.37, 0.58], [s * 0.1, 0.48, 0.62], [0.018, 0.002], "#f6efdd", slim);
  return eyes(ears(solid, [0.09, 0.55, 0.32], [0.13, 0.68, 0.33], 0.05, hide, "#b58a7c"), 0.1, 0.475, 0.49, 0.021);
}

function snake() {
  const solid = new Solid().part(SPINE);
  const n = 11;
  const at = (k) => [0, 0.045, 0.46 - (0.95 * k) / n];
  const thick = (k) => 0.05 * Math.min(1, 0.55 + 0.25 * k) * (1 - 0.8 * Math.max(0, (k - 6) / (n - 6)));
  for (let k = 0; k < n; k++) solid.rod(at(k + 1), at(k), [thick(k + 1), thick(k)], k % 2 ? "#3f4a1c" : HIDES[SNAKE], { sides: 5, caps: false });
  solid.ball([0, 0.055, 0.5], [0.05, 0.035, 0.065], HIDES[SNAKE], { sides: 6, rows: 4 });
  return eyes(solid, 0.035, 0.08, 0.52, 0.016);
}

/** What is left of a beast from farther off, and in its shadow: a body, a neck with a head, and legs. */
function speck(tone, neck, horns = false) {
  const hide = fur(tone);
  const solid = new Solid().part(BODY).ball([0, 0.46, 0], [0.18, 0.18, 0.42], hide, { sides: 6, rows: 4 });
  [[-1, 1], [1, 1], [-1, -1], [1, -1]].forEach(([x, z], k) => solid.part(LEG + k).rod([x * 0.1, 0.42, z * 0.26], [x * 0.1, 0, z * 0.26], [0.07, 0.045], hide, { sides: 3, caps: false }));
  solid.part(HEAD).rod([0, 0.48, 0.28], [0, neck, 0.62], [0.13, 0.08], hide, { sides: 5 });
  if (horns) for (const s of [-1, 1]) solid.rod([s * 0.06, neck + 0.08, 0.5], [s * 0.25, neck + 0.24, 0.53], [0.04, 0], "#f1e8d3", { sides: 3, caps: false });
  return solid;
}

export class Animals {
  constructor(gl) {
    this.programs = programs(gl, SHAPE);
    const specks = [speck(HIDES[WOLF], 0.62), speck(HIDES[CATTLE], 0.58, true), speck(HIDES[BOAR], 0.4), snake()];
    this.kinds = [hunter(), cow(), boar(), snake()].map((solid, k) => {
      const near = new Model(gl, solid, WIDE);
      return { near, far: new Model(gl, specks[k], WIDE, near), rows: new Rows(WIDE) };
    });
    const line = new Solid();
    for (let k = 0; k < 6; k++) line.rod([0, 0, k / 6], [0, 0, (k + 1) / 6], [0.018, 0.018], "#d9c08f", { sides: 4, caps: false });
    this.ropes = { programs: programs(gl, LINE), model: new Model(gl, line, WIDE), rows: new Rows(WIDE) };
    this.bodies = [];
  }

  /** One frame on for those that can be seen. Returns them: who makes room for whom is worked out in moves.js. */
  step(view, dt) {
    const { now } = view;
    view.beasts = this.bodies;
    this.seen = [];
    for (let a = 0; a < now.ax.length; a++) {
      if (now.afood[a] <= 0) this.bodies[a] = null;
      else if (now.ahid?.[a] || !view.camera.sees(now.ax[a], now.ay[a])) this.bodies[a] && (this.bodies[a].drawn = null);
      else this.seen.push(this.move(view, a, dt));
    }
    return this.seen;
  }

  gather(view, dt) {
    const { now } = view;
    this.kinds.forEach(({ rows }) => rows.clear());
    this.ropes.rows.clear();
    const rows = now.aled && new Map(Array.from(now.uid, (uid, i) => [uid, i]));
    for (const body of this.seen ?? []) {
      if (now.afood[body.a] <= 0) continue;
      const pose = this.pose(view, body, dt);
      const [s, c] = [Math.sin(pose[7]), Math.cos(pose[7])];
      body.drawn = body.long.map((ahead) => [pose[0] + ahead * s, pose[2] + ahead * c]);
      body.wide = body.r;
      this.kinds[now.akind[body.a]].rows.add(...pose);
      const i = now.aled?.[body.a] >= 0 ? rows.get(now.aled[body.a]) : undefined;
      if (i !== undefined) this.tie(view, pose, i);
    }
    this.ropes.model.load(this.ropes.rows, view.camera);
    for (const kind of this.kinds) {
      kind.model = view.camera.now.far > PLAIN ? kind.far : kind.near;
      kind.near.load(kind.rows, view.camera);
    }
  }

  /** Where animal a is at this moment, which way it looks and how fast it goes. */
  move({ now, before, blend, gap, land, press }, a, dt) {
    const known = before.afood[a] > 0;
    const step = known ? [now.ax[a] - before.ax[a], now.ay[a] - before.ay[a]] : [0, 0];
    const far = Math.hypot(...step);
    const same = known && far < JUMP * gap;
    const k = same ? blend - 1 : 0;
    const [x, y] = [now.ax[a] + step[0] * k, now.ay[a] + step[1] * k];
    const moves = same && far > 0.01;
    const body = (this.bodies[a] ||= { a, heading: moves ? Math.atan2(step[0], step[1]) : a, steps: (a * 0.37) % 1, speed: 0, down: 0, goes: false, roams: 0, lately: [x, y] });
    // Whoever only treads about on one spot is not under way. It is drawn standing there, looking much the same way as the
    // others around it, so that one can tell a herd's animals from each other.
    const [slow, ease] = [1 - Math.exp(-LAGS * dt), 1 - Math.exp(-6 * dt)];
    body.lately = same || !known ? body.lately.map((v, k) => v + ([x, y][k] - v) * slow) : [x, y];
    const off = Math.hypot(x - body.lately[0], y - body.lately[1]);
    body.goes = off > JUMP ? false : off > (body.goes ? STOPS : LEAVES);
    body.roams += ((body.goes ? 1 : 0) - body.roams) * ease;
    [body.x, body.y] = [x, y].map((v, k) => body.lately[k] + (v - body.lately[k]) * body.roams);
    const works = now.aled?.[a] >= 0 || now.toils?.[a] > 0; // on a rope or before a plow it looks where it was led
    const way = works && !body.goes ? body.heading : body.goes && moves ? Math.atan2(step[0], step[1]) : 6.28 * chance(Math.floor(y / HERD) * 512 + Math.floor(x / HERD), 31) + 1.5 * (chance(a, 32) - 0.5);
    const turn = way - body.heading;
    body.heading += Math.atan2(Math.sin(turn), Math.cos(turn)) * (body.goes ? ease : slow);
    if (body.goes) body.steps = (body.steps + Math.min(0.12, far * STRIDE * dt * 20)) % 1;
    const size = this.size(now, a) * (1 - SHRINKS * press.at(body.x, body.y));
    const [long, wide, last] = DISCS[now.akind[a]];
    if (Math.abs((body.measure ?? 0) - size) > 0.004) Object.assign(body, { measure: size, r: wide * size, long: long.map((ahead) => ahead * size), girths: [1, 1, 1, last], discs: undefined, most: ASIDE });
    Object.assign(body, { high: land.at(body.x, body.y) });
    body.speed += ((body.goes ? 1 : 0) - body.speed) * ease;
    body.down += ((body.goes ? 0 : 1) - body.down) * ease * 0.3;
    return body;
  }

  size(now, a) {
    return LONG[now.akind[a]] * (0.5 + 0.5 * Math.min(1, now.aage[a] / GROWN_AT)) * (0.94 + 0.12 * chance(a, 12));
  }

  /** What is drawn of it: its place, its collar, and what its legs and head do there. */
  pose({ now, land, groups, moves, charged }, body, dt) {
    const { a } = body;
    const kind = now.akind[a];
    const [asideX, asideY] = body.apart ?? [0, 0];
    let [x, y] = [body.x + asideX, body.y + asideY];
    const leap = charged?.get(a);
    const part = leap ? (moves.time - leap.since) / LEAPS : 1;
    const lunge = part < 1 ? Math.sin(Math.PI * part) : 0;
    if (lunge) {
      const way = Math.atan2(leap.at[0] - x, leap.at[1] - y);
      body.heading += Math.atan2(Math.sin(way - body.heading), Math.cos(way - body.heading)) * 0.5;
      const far = lunge * Math.min(LUNGE, Math.max(0, Math.hypot(leap.at[0] - x, leap.at[1] - y) - CLOSE));
      [x, y] = [x + far * Math.sin(way), y + far * Math.cos(way)];
    }
    // Horns and tusks go in with the head down.
    const grazes = lunge ? 0.5 * LOWERS[kind] * lunge : GRAZES[kind] * body.down;
    const lies = kind === WOLF ? body.down : 0;
    const spot = [x, tread(body, land, x, y, land.at(x, y), body.speed, dt), y, body.measure];
    const sick = now.asick?.[body.a] > 0;
    const wears = now.aowner?.[a] >= 0 ? groups.colourOfFamily(now, now.aowner[a]) : "#3b2c22";
    return [...spot, ...rgb(wears).map((c) => c / 255), body.heading + (body.twist ?? 0), body.steps + Math.floor(COATS * chance(a, 11)), body.speed, grazes, lies + (sick ? 2 : 0)];
  }

  /** A rope from its neck to the hand of whoever leads it. */
  tie({ moves, land }, [x, high, y, size, , , , heading], i) {
    if (!moves.bodies[i]) return; // nobody sees them, so nobody sees the rope
    const [u, v] = moves.place(i);
    if (Math.hypot(u - x, v - y) > ROPE) return; // it was let go long ago, or got away over a river
    const neck = [x + 0.4 * size * Math.sin(heading), high + NECK * size, y + 0.4 * size * Math.cos(heading)];
    const hand = [u, land.at(u, v) + HAND, v];
    this.ropes.rows.add(...neck, 1, 1, 1, 1, 0, ...hand.map((c, k) => c - neck[k]), SAG);
  }

  draw(scene) {
    if (scene.near < SPECKS) return;
    const use = (pair) => (scene.shading ? pair.shade : pair.lit).use(scene);
    use(this.programs);
    this.kinds.forEach(({ model, far, rows }) => (scene.shading ? far : model).draw(rows.length > MANY ? { ...scene, near: ROUGHER * scene.near } : scene));
    if (!this.ropes.model.copies) return;
    use(this.ropes.programs);
    this.ropes.model.draw(scene);
  }
}
