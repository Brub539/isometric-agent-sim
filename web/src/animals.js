// The animals: wolves, cattle, boars and snakes, in the order of KIND_NAMES in the engine. Those that a family keeps
// wear a collar in the colour of its group, and one that is led has a rope around its neck.

import { makeRoom } from "./apart.js";
import { Model, Rows } from "./gl.js";
import { BOAR, CATTLE, FRESH, SNAKE, WOLF } from "./names.js";
import { Solid, own, programs } from "./solids.js";
import { rgb } from "./theme.js";
import { tread } from "./tread.js";

const WIDE = 12; // numbers for each of them
const SIZE = [0.62, 0.86, 0.6, 0.72]; // of each kind: from nose to tail, in tiles
const GROWN_AT = 400; // ticks, as in the engine
const [BODY, HEAD, LEG, SPINE] = [0, 1, 2, 6]; // legs are parts 2 to 5
const GRAZES = [0, 1.5, 0.55, 0]; // how far each kind bends its head to the ground where it stands still
const LOWERS = [0, 1.5, 1, 0]; // and how far it lowers it to strike
const HIDES = ["#777d88", "#9a6238", "#4d453f", "#6f7d2e"];
const [HAND, NECK] = [0.3, 0.52]; // tiles over the ground: where a rope is held, and of its size where it is tied
const SAG = 0.1; // tiles that a rope hangs through
const JUMP = 5; // tiles in a tick: farther than anything runs, so it is another animal
const SICKLY = [0.72, 0.86, 0.46]; // what is left of its colours
const STRIDE = 1.6; // steps to a tile
const ROOM = 0.64; // tiles that each of a herd takes up
const [LEAPS, LUNGE, CLOSE] = [0.45, 0.42, 0.55]; // seconds that a charge takes, tiles that it goes forward, and how near it gets
const ASIDE = 1.2; // tiles from where it is to where it is drawn, at most

const [AFAR, NEAR] = ["30.0", "11.0"]; // pixels to a tile between which their coat fades into the ground

const SHAPE = `
uniform sampler2D ground;
uniform vec2 size; // of the land, in tiles
layout(location = 6) in vec4 gait; // steps, how fast, head down, lying, and 2 more for a sick one
void main() {
  float ill = step(1.5, gait.w), lies = gait.w - 2.0 * ill;
  vec3 p = point, n = facing;
  if (part == ${SPINE}.0) p.x += (0.07 + 0.03 * gait.y) * sin(p.z * 10.0 - gait.x * 6.2832);
  else if (part >= ${LEG}.0) {
    float swing = sin((gait.x + (part == 2.0 || part == 5.0 ? 0.0 : 0.5)) * 6.2832) * 0.5 * gait.y;
    float hip = 0.36, s = sin(swing), c = cos(swing);
    p.yz = vec2(hip + (p.y - hip) * c, p.z + (hip - p.y) * s);
    p.y = mix(p.y, max(p.y, 0.27), lies);
  }
  if (part == ${HEAD}.0) {
    float s = sin(gait.z), c = cos(gait.z);
    vec2 neck = vec2(0.45, 0.3), q = p.yz - neck;
    p.yz = neck + vec2(q.x * c - q.y * s, q.y * c + q.x * s);
    n.yz = vec2(n.y * c - n.z * s, n.z * c + n.y * s);
  }
  p.y += 0.03 * abs(sin(gait.x * 6.2832)) * gait.y - 0.26 * lies;
  settle(p, n, visible(spot.w, 3.5));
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

const round = { sides: 7, rows: 5 };
const slim = { sides: 5, caps: false };

/** Legs, then the body; each kind adds what sets it apart. */
function beast(hide, pale, { thick, deep, legs }) {
  const solid = new Solid();
  [[-1, 1], [1, 1], [-1, -1], [1, -1]].forEach(([x, z], k) => {
    const at = [x * thick * 0.6, 0, z * 0.27];
    solid.part(LEG + k).rod([at[0], 0.4, at[2]], at, [legs * 1.4, legs], hide, slim);
  });
  solid.part(BODY).ball([0, 0.46, 0], [thick, deep, 0.42], hide, { sides: 8, rows: 6 });
  return solid.ball([0, 0.4, 0], [thick * 0.8, deep * 0.85, 0.36], pale, { sides: 7, rows: 5 });
}

function eyes(solid, x, y, z, colour) {
  for (const side of [-1, 1]) solid.ball([side * x, y, z], [0.022, 0.026, 0.022], colour, { sides: 4, rows: 2 });
  return solid;
}

function ears(solid, y, z, high, colour) {
  for (const x of [-0.07, 0.07])
    solid.rod([x, y, z], [x * 1.3, y + high, z - 0.02], [0.045, 0], colour, { sides: 4, caps: false });
  return solid;
}

export function hunter() {
  const solid = beast(HIDES[WOLF], "#b9bec7", { thick: 0.15, deep: 0.17, legs: 0.04 });
  solid.rod([0, 0.5, -0.36], [0, 0.32, -0.68], [0.07, 0.02], "#6b717c", slim);
  solid.part(HEAD).ball([0, 0.6, 0.42], [0.115, 0.11, 0.13], "#777d88", round);
  solid.rod([0, 0.57, 0.5], [0, 0.54, 0.68], [0.06, 0.035], "#b9bec7", { sides: 6 });
  return eyes(ears(solid, 0.68, 0.4, 0.12, "#5a606b"), 0.055, 0.63, 0.52, "#22201a");
}

/** A collar, in the colour of whose it is. On a wild one it is as dark as what is around it. */
const collar = (solid, a, b, r) => solid.rod(a, b, [r, r], own(), { sides: 7, caps: false });

export function cow() {
  const hide = HIDES[CATTLE];
  const solid = beast(hide, "#d9c3a2", { thick: 0.17, deep: 0.17, legs: 0.045 });
  solid.ball([0, 0.55, 0.2], [0.13, 0.13, 0.18], "#7c4a2b", { sides: 7, rows: 5 });
  solid.rod([0, 0.56, -0.41], [0, 0.2, -0.47], [0.02, 0.014], "#7c4a2b", slim);
  solid.ball([0, 0.18, -0.47], [0.03, 0.05, 0.03], "#35241a", { sides: 5, rows: 3 });
  solid.part(HEAD).rod([0, 0.5, 0.34], [0, 0.6, 0.5], [0.12, 0.09], "#7c4a2b", slim);
  collar(solid, [0, 0.54, 0.4], [0, 0.57, 0.45], 0.125);
  solid.ball([0, 0.6, 0.56], [0.085, 0.09, 0.13], "#7c4a2b", round);
  solid.ball([0, 0.55, 0.67], [0.06, 0.05, 0.05], "#d9c3a2", { sides: 6, rows: 4 });
  for (const side of [-1, 1]) {
    solid.rod([side * 0.05, 0.67, 0.52], [side * 0.2, 0.72, 0.55], [0.026, 0.02], "#efe6d2", slim);
    solid.rod([side * 0.2, 0.72, 0.55], [side * 0.22, 0.84, 0.6], [0.02, 0.003], "#efe6d2", slim);
    solid.rod([side * 0.08, 0.63, 0.5], [side * 0.17, 0.6, 0.48], [0.03, 0], hide, slim);
  }
  return eyes(solid, 0.075, 0.63, 0.61, "#22201a");
}

export function boar() {
  const hide = HIDES[BOAR];
  const solid = beast(hide, "#6c6057", { thick: 0.18, deep: 0.2, legs: 0.04 });
  for (let k = 0; k < 6; k++) solid.rod([0, 0.62 - 0.012 * k, 0.3 - 0.11 * k], [0, 0.72 - 0.016 * k, 0.24 - 0.11 * k], [0.035, 0], "#2f2620", { sides: 4, caps: false });
  solid.rod([0, 0.5, -0.4], [0, 0.36, -0.46], [0.014, 0.01], hide, slim);
  solid.part(HEAD).rod([0, 0.46, 0.3], [0, 0.42, 0.66], [0.16, 0.055], hide, { sides: 7 });
  collar(solid, [0, 0.455, 0.36], [0, 0.45, 0.41], 0.158);
  solid.ball([0, 0.42, 0.67], [0.055, 0.05, 0.02], "#b98d7d", { sides: 6, rows: 3 });
  for (const side of [-1, 1]) solid.rod([side * 0.055, 0.4, 0.58], [side * 0.085, 0.5, 0.61], [0.016, 0.002], "#f3ecdb", slim);
  return eyes(ears(solid, 0.55, 0.38, 0.12, "#2f2620"), 0.085, 0.5, 0.5, "#f0c56a");
}

function snake() {
  const solid = new Solid().part(SPINE);
  const n = 11;
  const at = (k) => [0, 0.045, 0.46 - (0.95 * k) / n];
  const thick = (k) => 0.05 * Math.min(1, 0.55 + 0.25 * k) * (1 - 0.8 * Math.max(0, (k - 6) / (n - 6)));
  for (let k = 0; k < n; k++) solid.rod(at(k + 1), at(k), [thick(k + 1), thick(k)], k % 2 ? "#3f4a1c" : HIDES[SNAKE], { sides: 5, caps: false });
  solid.ball([0, 0.055, 0.5], [0.05, 0.035, 0.065], HIDES[SNAKE], { sides: 6, rows: 4 });
  return eyes(solid, 0.035, 0.08, 0.52, "#f2d24a");
}

/** What is left of a beast from afar: a body, a neck or a tail, and legs in pairs. */
function speck(hide, neck) {
  const solid = new Solid().part(BODY).ball([0, 0.46, 0], [0.16, 0.17, 0.43], hide, { sides: 6, rows: 3 });
  for (const z of [0.27, -0.27]) solid.rod([0, 0.4, z], [0, 0, z], [0.09, 0.05], hide, { sides: 3, caps: false });
  return solid.part(HEAD).rod([0, 0.48, 0.3], [0, neck, 0.46], [0.09, 0.07], hide, { sides: 4 });
}

export class Animals {
  constructor(gl) {
    this.programs = programs(gl, SHAPE);
    const specks = [speck(HIDES[WOLF], 0.62), speck(HIDES[CATTLE], 0.62), speck(HIDES[BOAR], 0.46), snake()];
    this.kinds = [hunter(), cow(), boar(), snake()].map((solid, k) => ({
      near: new Model(gl, solid, WIDE),
      far: new Model(gl, specks[k], WIDE),
      rows: new Rows(WIDE),
    }));
    const line = new Solid();
    for (let k = 0; k < 6; k++) line.rod([0, 0, k / 6], [0, 0, (k + 1) / 6], [0.018, 0.018], "#d9c08f", { sides: 4, caps: false });
    this.ropes = { programs: programs(gl, LINE), model: new Model(gl, line, WIDE), rows: new Rows(WIDE) };
    this.bodies = [];
  }

  gather(view, dt) {
    const { land, now } = view;
    this.kinds.forEach(({ rows }) => rows.clear());
    const seen = [];
    view.beasts = this.bodies;
    for (let a = 0; a < now.ax.length; a++) {
      if (now.afood[a] <= 0) this.bodies[a] = null;
      else if (!now.ahid?.[a] && view.camera.sees(now.ax[a], now.ay[a])) seen.push(this.move(view, a, dt));
    }
    // None is drawn in the water, in a home or on another terrace that does not stand there.
    const ground = (t) => (view.shelter(t) ? -1 : land.kind[t] > FRESH ? land.level[t] : -2);
    const bars = (body, x, y) => ground(land.tile(x, y)) !== ground(land.tile(body.x, body.y));
    makeRoom(seen, dt, { room: ROOM, most: ASIDE, bars });
    this.ropes.rows.clear();
    const rows = now.aled && new Map(Array.from(now.uid, (uid, i) => [uid, i]));
    for (const body of seen) {
      const pose = this.pose(view, body, dt);
      this.kinds[now.akind[body.a]].rows.add(...pose);
      const i = now.aled?.[body.a] >= 0 ? rows.get(now.aled[body.a]) : undefined;
      if (i !== undefined) this.tie(view, pose, i);
    }
    this.ropes.model.load(this.ropes.rows, view.camera);
    for (const kind of this.kinds) {
      kind.model = view.camera.distant ? kind.far : kind.near;
      kind.model.load(kind.rows, view.camera);
    }
  }

  /** Where animal a is at this moment, which way it looks and how fast it goes. */
  move({ now, before, blend, gap }, a, dt) {
    const known = before.afood[a] > 0;
    const step = [now.ax[a] - before.ax[a], now.ay[a] - before.ay[a]];
    const far = Math.hypot(...step);
    const same = known && far < JUMP * gap;
    const k = same ? blend - 1 : 0;
    const [x, y] = [now.ax[a] + step[0] * k, now.ay[a] + step[1] * k];
    const moves = same && far > 0.01;
    const way = moves ? Math.atan2(step[0], step[1]) : null;
    const body = (this.bodies[a] ||= { a, heading: way ?? a, steps: a * 0.37, speed: 0, down: 0 });
    [body.x, body.y] = [x, y];
    const ease = 1 - Math.exp(-6 * dt);
    if (way !== null) {
      const off = way - body.heading;
      body.heading += Math.atan2(Math.sin(off), Math.cos(off)) * ease;
      body.steps = (body.steps + Math.min(0.12, far * STRIDE * dt * 20)) % 1;
    }
    body.speed += ((moves ? 1 : 0) - body.speed) * ease;
    body.down += ((moves ? 0 : 1) - body.down) * ease * 0.3;
    return body;
  }

  /** What is drawn of it: its place, its collar, and what its legs and head do there. */
  pose({ now, land, groups, moves, charged }, body, dt) {
    const { a } = body;
    const kind = now.akind[a];
    let [x, y] = [body.x + body.apart[0], body.y + body.apart[1]];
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
    const grown = Math.min(1, now.aage[a] / GROWN_AT);
    const spot = [x, tread(body, land, x, y, land.at(x, y), body.speed, dt), y, SIZE[kind] * (0.5 + 0.5 * grown)];
    const sick = now.asick?.[body.a] > 0;
    const wears = now.aowner?.[a] >= 0 ? groups.colourOfFamily(now, now.aowner[a]) : "#3b2c22";
    return [...spot, ...rgb(wears).map((c) => c / 255), body.heading, body.steps, body.speed, grazes, lies + (sick ? 2 : 0)];
  }

  /** A rope from its neck to the hand of whoever leads it. */
  tie({ moves, land }, [x, high, y, size, , , , heading], i) {
    const [u, v] = moves.place(i);
    const neck = [x + 0.4 * size * Math.sin(heading), high + NECK * size, y + 0.4 * size * Math.cos(heading)];
    const hand = [u, land.at(u, v) + HAND, v];
    this.ropes.rows.add(...neck, 1, 1, 1, 1, 0, ...hand.map((c, k) => c - neck[k]), SAG);
  }

  draw(scene) {
    const use = (pair) => (scene.shading ? pair.shade : pair.lit).use(scene);
    use(this.programs);
    this.kinds.forEach(({ model }) => model.draw(scene));
    if (!this.ropes.model.copies) return;
    use(this.ropes.programs);
    this.ropes.model.draw(scene);
  }
}
