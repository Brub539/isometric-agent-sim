// Fires: charred wood on a bed of coals, tongues of flame that bend, break off and go out, sparks, and
// the light around it all. How much wood is left decides how a fire looks: the engine counts it in ticks.

import { Model, Program, Rows } from "./gl.js";
import { CENTER, PIT, core } from "./cores.js";
import { HUT } from "./house.js";
import { RIDGE } from "./plots.js";
import { COPY, Solid, programs } from "./solids.js";
import { chance, clamp } from "./theme.js";
import { spread } from "./wildfire.js";

const LOAD = 40; // ticks that a load of wood burns, as in the engine
const FULL = 200; // and as much as a fire holds
const DYING = 20; // ticks before the end from which flames sink into the coals
const SIZES = [0.42, 0.84]; // height of the flames in tiles, over next to no wood and over all it holds
const INDOORS = 0.42; // the most that fits under a roof
const LEAST = 5; // pixels
const GLOW = 3; // reach of the glow around a fire, in heights of its flames
const [TONGUES, SPARKS, COALS, SMOKE] = [9, 20, 40, 60]; // parts: tongues first, sparks from 20, coals 40, smoke from 60
const LOOSE = 6; // tongues from this one on break off and rise
const SIMPLER = 24; // tiles across the screen from which on flames are drawn with fewer corners

/** From 0 for the last embers to 1 for all the wood a fire holds; and how high its flames still stand. */
export const heat = (left) => Math.sqrt(clamp(left / FULL));
export const lives = (left) => clamp(left / DYING);

/** Two logs for each load on a bed of ash, the first ones flat, the others leaning together. Part: which. */
function logs() {
  const solid = new Solid().part(-1).ball([0, 0.004, 0], [0.4, 0.022, 0.36], "#6b625b", { sides: 11, rows: 1, to: 0.5 });
  for (let k = 0; k < 10; k++) {
    const turn = k * 2.4;
    const [s, c] = [Math.sin(turn), Math.cos(turn)];
    solid.part(k);
    if (k < 4) solid.rod([0.36 * s, 0.05, 0.36 * c], [-0.3 * s, 0.06, -0.3 * c], [0.06, 0.055], k % 2 ? "#4a372c" : "#5d4332", { sides: 6 });
    else solid.rod([0.36 * s, 0.03, 0.36 * c], [-0.04 * s, 0.44, -0.04 * c], [0.055, 0.04], k % 2 ? "#4a372c" : "#5d4332", { sides: 6 });
  }
  return solid;
}

/** Outdoors and in, a log that is burnt is gone. */
const BURNS = `
uniform vec4 clearing;
void main() {
  vec3 p = part < dress.g ? point : vec3(0);
  settle(p, facing, visible(spot.w, 6.0));
  tone = paint.rgb * mix(vec3(1), vec3(0.4, 0.34, 0.33), smoothstep(0.42, 0.0, length(p.xz)));
}`;

/** One tongue: a drop drawn out upwards, from 0 to 1. */
function tongue(solid, sides, rows) {
  const at = (i, j) => {
    const [round, up] = [(i / sides) * 2 * Math.PI, 1 - j / rows];
    const wide = 0.17 * Math.sin(Math.PI * Math.min(1, 0.16 + 0.84 * up) ** 0.72) * (1 - 0.35 * up) + (up < 1 ? 0.012 : 0);
    const n = [Math.sin(round), 0.35, Math.cos(round)];
    return [[wide * n[0], up, wide * n[2]], n.map((c) => c / Math.hypot(...n))];
  };
  return solid.weave(sides, rows, at, "#ffffff");
}

function flames({ tongues, sides, rows, sparks, coals = true, smoke = 0 }) {
  const solid = new Solid();
  if (coals) solid.part(COALS).ball([0, 0.02, 0], [0.27, 0.1, 0.27], "#ffffff", { sides: 9, rows: 2, to: 0.5 });
  for (let k = 0; k < tongues; k++) tongue(solid.part(k), sides, rows);
  for (let k = 0; k < sparks; k++) solid.part(SPARKS + k).ball([0, 0, 0], [0.014, 0.022, 0.014], "#ffffff", { sides: 3, rows: 2 });
  for (let k = 0; k < smoke; k++) solid.part(SMOKE + k).ball([0, 0, 0], [0.3, 0.26, 0.3], "#ffffff", { sides: 7, rows: 4 });
  return solid;
}

/**
 * spot.w is how high the flames stand. dress: heat, loads of wood, how much they still live, a turn. A fire
 * that got away has less than no wood: -1, or -2 where smoke rises from it.
 */
const LICKING = `
layout(location = 0) in vec3 point;
layout(location = 1) in vec3 facing;
layout(location = 3) in float part;
layout(location = 4) in vec4 spot;
layout(location = 5) in vec4 dress;
uniform mat4 view;
uniform vec3 eye;
uniform float time, pixel;
uniform vec2 wind;
out vec3 n, at;
out float up, kind, heat, life;
void main() {
  float size = max(spot.w, ${LEAST}.0 * pixel * distance(eye, spot.xyz));
  float seed = dress.w * 7.0, k = part;
  vec3 p = point;
  up = p.y;
  kind = 0.0;
  life = dress.b;
  heat = dress.r;
  float angle = k * 2.4 + seed;
  vec2 way = vec2(sin(angle), cos(angle));
  if (part >= ${SMOKE}.0) {
    // Smoke rises from what burns in the open, spreads and thins out.
    kind = 3.0;
    float age = fract(time * 0.2 + k * 0.25 + seed);
    up = age;
    float puff = (0.75 + 0.35 * size) / size; // as large over a small flame
    p *= (0.5 + 3.4 * age) * life * puff * (dress.g < -1.5 ? 1.0 : 0.0);
    p.y += 0.6 + 2.4 * age * puff;
    p.xz += (way * 0.25 * age + 1.1 * wind * age * age) * puff;
  } else if (part >= ${COALS}.0) {
    kind = 2.0;
    p.xz *= 0.8 + 0.35 * heat;
  } else if (part >= ${SPARKS}.0) {
    // Sparks rise, drift apart and go out. A small fire has few.
    kind = 1.0;
    float age = fract(time * (0.35 + 0.05 * mod(k, 5.0)) + k * 0.37 + seed);
    up = age;
    p *= (k - ${SPARKS}.0 < 2.0 + 10.0 * heat ? 1.0 : 0.0) * life * (1.0 - age) * 1.5;
    p.y += 0.3 + 1.55 * age;
    p.xz += way * (0.08 + 0.35 * age) + 0.09 * vec2(sin(time * 3.0 + k), cos(time * 2.6 + k * 2.0));
  } else {
    float first = k < 0.5 ? 1.0 : 0.0;
    float beat = time * (4.6 + 0.7 * mod(k, 4.0)) + k * 1.9 + seed;
    float high = mix(0.5 + 0.16 * sin(k * 3.1 + seed), 0.86, first) * (0.84 + 0.16 * sin(beat) + 0.07 * sin(beat * 2.7));
    float wide = mix(0.8, 1.25, first), foot = dress.g < 0.0 ? -0.1 : 0.05, out_ = mix(0.17, 0.0, first);
    // Some break off, rise and vanish.
    if (k >= ${LOOSE}.0) {
      float age = fract(time * 0.85 + k * 0.37 + seed);
      high = 0.42 * sin(3.1416 * sqrt(age));
      wide = 0.75 * sin(3.1416 * sqrt(age));
      foot = 0.2 + 0.7 * age;
      out_ = 0.08;
    }
    high *= life;
    // The surface ripples upwards, the tip lags behind, and all lean together.
    float ripple = 1.0 + 0.16 * sin(p.y * 9.0 - beat * 2.0 + atan(point.x, point.z) * 2.0);
    float bend = p.y * p.y;
    p.xz = p.xz * wide * ripple * (0.45 + 0.55 * life);
    p.xz += way * out_ * (1.0 - 0.75 * p.y);
    p.xz += bend * vec2(sin(beat * 1.3 - p.y * 3.0), cos(beat * 1.1 - p.y * 3.4)) * 0.1;
    p.xz += bend * 0.06 * vec2(sin(time * 1.7 + spot.x), cos(time * 1.3 + spot.z));
    p.y = foot + p.y * high;
    up = p.y;
  }
  n = facing;
  at = spot.xyz + p * size;
  gl_Position = view * vec4(at, 1);
}`;

/** Hot and pale where one looks through much of it, red and thin at the rim and the tip. */
const FLAME = `
in vec3 n, at;
in float up, kind, heat, life;
uniform vec3 eye;
uniform float time, dark;
out vec4 colour;
void main() {
  float through = abs(dot(normalize(n), normalize(eye - at)));
  if (kind > 2.5) {
    float there = 0.4 * through * through * through * smoothstep(0.0, 0.15, up) * (1.0 - up);
    colour = vec4(mix(vec3(0.36, 0.33, 0.31), vec3(0.1, 0.09, 0.1), dark) * there, there);
    return;
  }
  if (kind > 1.5) {
    float beat = 0.5 + 0.5 * sin(at.x * 31.0 + time * 1.3) * sin(at.z * 27.0 - time * 1.7);
    colour = vec4(mix(vec3(0.3, 0.07, 0.03), vec3(1.0, 0.45, 0.1), beat * (0.45 + 0.55 * life)), 1);
    return;
  }
  if (kind > 0.5) {
    colour = vec4(mix(vec3(1.0, 0.85, 0.45), vec3(1.0, 0.35, 0.08), up), 1);
    return;
  }
  float hot = through * through * (1.25 - 0.95 * up) + 0.12;
  vec3 seen = mix(vec3(0.93, 0.24, 0.05), vec3(1.0, 0.56, 0.12), smoothstep(0.12, 0.45, hot));
  seen = mix(seen, vec3(1.0, 0.9, 0.52), smoothstep(0.45, 0.95, hot));
  float there = smoothstep(-0.03, 0.1, up) * smoothstep(0.02, 0.5, through) * (1.0 - 0.45 * smoothstep(0.5, 1.1, up)) * 0.88;
  colour = vec4(seen * there, there * 0.8);
}`;

const HALO = `
layout(location = 0) in vec3 point;
layout(location = 4) in vec4 spot;
layout(location = 5) in vec4 dress;
uniform mat4 view;
uniform vec3 eye;
out vec2 off;
out float strong;
void main() {
  vec3 way = normalize(eye - spot.xyz);
  vec3 right = normalize(vec3(way.z, 0, -way.x)), up = cross(way, right);
  off = point.xy;
  strong = (0.4 + 0.6 * dress.b) * (dress.g < 0.0 ? 0.5 : 1.0); // many small ones burn side by side
  vec3 at = spot.xyz + way * spot.w * ${GLOW}.0; // before the ground, not cut by it
  gl_Position = view * vec4(at + (right * point.x + up * point.y) * spot.w * ${GLOW}.0, 1);
}`;
const SOFT = `
in vec2 off;
in float strong;
uniform float dark, time;
out vec4 colour;
void main() {
  float near = max(0.0, 1.0 - length(off));
  colour = vec4(vec3(1.0, 0.55, 0.2) * near * near * dark * strong * (0.12 + 0.01 * sin(time * 8.0)), 0);
}`;

const LIVED = { size: 0.36, strong: 3.4 }; // the light of a hut that somebody is in

export class Fires {
  constructor(gl) {
    this.gl = gl;
    this.programs = programs(gl, BURNS);
    this.flame = new Program(gl, LICKING, FLAME);
    this.halo = new Program(gl, HALO, SOFT);
    const square = [[-1, -1, 0], [1, -1, 0], [1, 1, 0], [-1, 1, 0]];
    this.logs = new Model(gl, logs(), COPY);
    this.near = new Model(gl, flames({ tongues: TONGUES, sides: 8, rows: 7, sparks: 12 }), COPY);
    this.far = new Model(gl, flames({ tongues: 4, sides: 5, rows: 4, sparks: 0 }), COPY);
    [this.glow, this.gleam] = [0, 1].map(() => new Model(gl, new Solid().face(square, "#ffffff"), COPY));
    this.wild = new Model(gl, flames({ tongues: 5, sides: 6, rows: 4, sparks: 2, coals: false, smoke: 4 }), COPY);
    this.inside = new Model(gl, new Solid().face(square, "#ffffff"), COPY);
    [this.rows, this.ablaze, this.lived] = [0, 1, 2].map(() => new Rows(COPY));
  }

  gather(view) {
    const { now, land, camera, past } = view;
    this.rows.clear();
    now.places.fire.forEach((t) => {
      const left = now.fire[t];
      if (left <= 0) return;
      let [x, y] = land.centre(t);
      if (!camera.sees(x, y)) return;
      const roof = now.home[t] >= 0 && now.strength[now.home[t]] >= HUT;
      const high = SIZES[0] + (SIZES[1] - SIZES[0]) * heat(left);
      const hearth = roof ? view.insides.hearth(t) : null;
      const size = roof ? Math.min(hearth?.size ?? INDOORS, high) : high;
      if (hearth) [x, y] = hearth.at;
      const on = hearth?.high ?? (now.beds.has(t) ? RIDGE : 0);
      this.rows.add(x, land.at(x, y) + on, y, size, heat(left), 2 * Math.ceil(left / LOAD), lives(left), chance(t, 8));
    });
    this.burning = this.rows.length;
    if (camera.spans < SIMPLER)
      for (const { t, since, lasts } of past.ashes) {
        const [x, y] = land.centre(t);
        const left = clamp(3 * (1 - (now.tick - since) / lasts));
        if (camera.sees(x, y)) this.rows.add(x, land.at(x, y), y, 0.42 * left, 0, 1, 0, chance(t, 8));
      }
    this.flames = camera.spans > SIMPLER ? this.far : this.near;
    this.logs.load(this.rows);
    this.rows.length = this.burning;
    [this.flames, this.glow].forEach((model) => model.load(this.rows));
    this.ablaze.clear();
    spread(view, this.ablaze, camera.spans > SIMPLER);
    [this.wild, this.gleam].forEach((model) => model.load(this.ablaze));
    // After dark a hut with somebody in it shines, so that one sees who has come home.
    this.lived.clear();
    if (view.dark)
      for (const [t] of view.guests()) {
        const [x, y] = land.centre(t);
        if (now.strength[now.home[t]] >= HUT && [0, CENTER].includes(core(now, now.home[t])) && camera.sees(x, y)) this.lived.add(x, land.at(x, y) + 0.4, y, LIVED.size, 0, 1, LIVED.strong, 0);
      }
    // And the glow of charcoal pits and forges.
    for (const { corner, wide, deep, lit, what } of view.cores ?? []) {
      const [x, y] = [(corner % land.width) + wide / 2, ((corner / land.width) | 0) + deep / 2];
      if (lit && view.dark && camera.sees(x, y)) this.lived.add(x, land.at(x, y) + 0.45, y, what === PIT ? 0.3 : 0.42, 0, 1, LIVED.strong, 0);
    }
    this.inside.load(this.lived);
  }

  draw(scene) {
    if (scene.shading || !this.logs.copies) return;
    this.programs.lit.use(scene);
    this.logs.draw();
  }

  /** Call after everything that is solid and the water: one sees through flames. */
  shine(scene) {
    if (!this.burning && !this.ablaze.length && !this.lived.length) return;
    const { gl } = this;
    gl.enable(gl.BLEND);
    gl.depthMask(false);
    this.flame.use(scene);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    if (this.burning) this.flames.draw();
    if (this.ablaze.length) this.wild.draw();
    if (scene.dark > 0.05) {
      this.halo.use(scene);
      gl.blendFunc(gl.ONE, gl.ONE);
      for (const glow of [this.glow, this.gleam, this.inside]) if (glow.copies) glow.draw();
    }
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }
}
