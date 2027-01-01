// The animals: hunters and grazers.

import { makeRoom } from "./apart.js";
import { Model, Rows } from "./gl.js";
import { FRESH } from "./names.js";
import { Solid, programs } from "./solids.js";
import { tread } from "./tread.js";

const WIDE = 12; // numbers for each of them
const SIZE = [0.62, 0.7]; // of each kind: from nose to tail, in tiles
const GROWN_AT = 400; // ticks, as in the engine
const GRAZER = 1;
const [BODY, HEAD, LEG] = [0, 1, 2]; // legs are parts 2 to 5
const JUMP = 5; // tiles in a tick: farther than anything runs, so it is another animal
const STRIDE = 1.6; // steps to a tile
const ROOM = 0.64; // tiles that each of a herd takes up
const ASIDE = 1.2; // tiles from where it is to where it is drawn, at most

const [AFAR, NEAR] = ["30.0", "11.0"]; // pixels to a tile between which their coat fades into the ground

const SHAPE = `
uniform sampler2D ground;
uniform vec2 size; // of the land, in tiles
layout(location = 6) in vec4 gait; // steps, how fast, head down, lying
void main() {
  vec3 p = point, n = facing;
  if (part >= ${LEG}.0) {
    float swing = sin((gait.x + (part == 2.0 || part == 5.0 ? 0.0 : 0.5)) * 6.2832) * 0.5 * gait.y;
    float hip = 0.36, s = sin(swing), c = cos(swing);
    p.yz = vec2(hip + (p.y - hip) * c, p.z + (hip - p.y) * s);
    p.y = mix(p.y, max(p.y, 0.27), gait.w);
  }
  if (part == ${HEAD}.0) {
    float s = sin(gait.z), c = cos(gait.z);
    vec2 neck = vec2(0.45, 0.3), q = p.yz - neck;
    p.yz = neck + vec2(q.x * c - q.y * s, q.y * c + q.x * s);
    n.yz = vec2(n.y * c - n.z * s, n.z * c + n.y * s);
  }
  p.y += 0.03 * abs(sin(gait.x * 6.2832)) * gait.y - 0.26 * gait.w;
  settle(p, n, visible(spot.w, 3.5));
  // From afar their coat takes on the ground they stand on: it is the people who should stand out.
  vec4 below = texture(ground, spot.xz / size);
  float far = smoothstep(${NEAR}, ${AFAR}, 1.0 / (pixel * distance(eye, spot.xyz)));
  tone = mix(mix(below.rgb, vec3(0.95, 0.965, 0.98), below.a) * 0.8, tone, 0.45 + 0.55 * far);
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

function hunter() {
  const solid = beast("#777d88", "#b9bec7", { thick: 0.15, deep: 0.17, legs: 0.04 });
  solid.rod([0, 0.5, -0.36], [0, 0.32, -0.68], [0.07, 0.02], "#6b717c", slim);
  solid.part(HEAD).ball([0, 0.6, 0.42], [0.115, 0.11, 0.13], "#777d88", round);
  solid.rod([0, 0.57, 0.5], [0, 0.54, 0.68], [0.06, 0.035], "#b9bec7", { sides: 6 });
  return eyes(ears(solid, 0.68, 0.4, 0.12, "#5a606b"), 0.055, 0.63, 0.52, "#22201a");
}

function grazer() {
  const solid = beast("#b98a58", "#ead6b4", { thick: 0.15, deep: 0.16, legs: 0.03 });
  solid.ball([0, 0.54, -0.41], [0.04, 0.06, 0.04], "#f4ead6", { sides: 5, rows: 3 });
  solid.part(HEAD).rod([0, 0.48, 0.3], [0, 0.8, 0.44], [0.085, 0.06], "#b98a58", slim);
  solid.ball([0, 0.84, 0.48], [0.075, 0.075, 0.12], "#b98a58", round);
  for (const side of [-1, 1]) {
    solid.rod([side * 0.04, 0.9, 0.44], [side * 0.13, 1.08, 0.38], [0.016, 0.012], "#74553a", slim);
    solid.rod([side * 0.09, 0.99, 0.41], [side * 0.08, 1.12, 0.48], [0.012, 0.004], "#74553a", slim);
  }
  return eyes(solid, 0.06, 0.865, 0.53, "#22201a");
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
    const specks = [speck("#777d88", 0.62), speck("#b98a58", 0.95)];
    this.kinds = [hunter(), grazer()].map((solid, k) => ({
      near: new Model(gl, solid, WIDE),
      far: new Model(gl, specks[k], WIDE),
      rows: new Rows(WIDE),
    }));
    this.bodies = [];
  }

  gather(view, dt) {
    const { land, now } = view;
    this.kinds.forEach(({ rows }) => rows.clear());
    const seen = [];
    for (let a = 0; a < now.ax.length; a++) {
      if (now.afood[a] <= 0) this.bodies[a] = null;
      else if (view.camera.sees(now.ax[a], now.ay[a])) seen.push(this.move(view, a, dt));
    }
    // None is drawn in the water, in a home or on another terrace that does not stand there.
    const ground = (t) => (view.shelter(t) ? -1 : land.kind[t] > FRESH ? land.level[t] : -2);
    const bars = (body, x, y) => ground(land.tile(x, y)) !== ground(land.tile(body.x, body.y));
    makeRoom(seen, dt, { room: ROOM, most: ASIDE, bars });
    for (const body of seen) this.kinds[now.akind[body.a]].rows.add(...this.pose(now, land, body, dt));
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

  /** What is drawn of it: its place, and what its legs and head do there. */
  pose(now, land, body, dt) {
    const kind = now.akind[body.a];
    const [x, y] = [body.x + body.apart[0], body.y + body.apart[1]];
    const grazes = kind === GRAZER ? 1.5 * body.down : 0;
    const lies = kind === GRAZER ? 0 : body.down;
    const grown = Math.min(1, now.aage[body.a] / GROWN_AT);
    const spot = [x, tread(body, land, x, y, land.at(x, y), body.speed, dt), y, SIZE[kind] * (0.5 + 0.5 * grown)];
    return [...spot, 1, 1, 1, body.heading, body.steps, body.speed, grazes, lies];
  }

  draw(scene) {
    (scene.shading ? this.programs.shade : this.programs.lit).use(scene);
    this.kinds.forEach(({ model }) => model.draw(scene));
  }
}
