// The picture of the development map: small islands in the sea, with the pieces of pieces.js on them. It is drawn with the
// light and the shadows of the island itself, into the same canvas, and looked at from above without perspective, so that
// every piece is as large as the next.

import { BRANCHES } from "./branches.js";
import { Model, Picture, Program, Rows } from "./gl.js";
import { LIT, light, sunView } from "./light.js";
import { look, multiply, project } from "./matrix.js";
import { isPerson, piece } from "./pieces.js";
import { Solid, VERTEX, own } from "./solids.js";
import { clamp } from "./theme.js";

const WIDE = 12; // numbers for each copy
const HOUR = 190; // the tick whose light it is seen in: a morning
const DOWN = 0.66; // the angle at which one looks down on it
const [SIN, COS, HALF] = [Math.sin(DOWN), Math.cos(DOWN), Math.SQRT1_2];
const SEA = "#24697a";
const SEA_AT = -0.62; // height of the water
const WHOLE = 99; // fill of what is all in colour
const SUNK = 3.4; // tiles that an island lies below the water before it comes up
const SHADES = 2048;
const FLAT = new Set(["sea", "foam", "ring", "mist", "arrow", "star"]); // what throws no shadow

const SHAPE = `
layout(location = 6) in vec4 state; // up to which height it is in colour, how much it shines, how far its edge glows, what it is
out float fill, high, shines, kind;
void main() {
  settle(point, facing, spot.w);
  fill = state.x;
  high = point.y;
  shines = state.y;
  kind = state.w;
}`;
const FRAGMENT = `
in vec3 at, normal, tone;
in float open, fade, fill, high, shines, kind;
out vec4 colour;
${LIT}
void main() {
  vec3 up = normalize(normal), seen = tone;
  if (!gl_FrontFacing) { up = -up; seen *= 0.6; }
  // What is still to come is a dark shape.
  float grey = dot(seen, vec3(0.3, 0.5, 0.2)), there = high < fill ? 1.0 : 0.0;
  vec3 still = mix(vec3(0.13, 0.24, 0.3), vec3(0.3, 0.46, 0.53), grey);
  seen = mix(still, seen, there);
  if (kind > 0.5) {
    float wave = noise(at.xz * 0.9 + time * 0.12) + 0.6 * noise(at.zx * 2.3 - time * 0.16);
    seen *= 0.93 + 0.09 * wave + 0.06 * smoothstep(1.1, 1.35, wave);
  }
  vec3 lit = shine(seen, at, up, open);
  lit = mix(lit, lit * 1.25 + vec3(0.25, 0.18, 0.06), shines);
  float edge = fill < ${WHOLE}.0 && fill > 0.0 ? 1.0 - smoothstep(0.0, 0.035, abs(high - fill)) : 0.0;
  colour = vec4(mix(lit, vec3(1.0, 0.82, 0.45), edge * 0.9), 1);
}`;

/** A piece of land, two tiles across: grass on earth on rock. */
function islet(top = "#86ab58", rim = "#789c4e", grows = true) {
  const solid = new Solid();
  solid.box([-1, -0.1, -1], [1, 0, 1], top).box([-0.97, -0.34, -0.97], [0.97, -0.1, 0.97], "#8f6d49").box([-0.9, -0.9, -0.9], [0.9, -0.34, 0.9], "#8d877e");
  // Uneven edges, so that it looks broken off.
  for (const s of [-1, 1])
    for (let k = 0; k < 6; k++) {
      const [a, b, low] = [-0.97 + 0.325 * k, -0.68 + 0.325 * k, -0.16 - 0.06 * ((k * 5 + s + 1) % 3)];
      solid.box([a, low, s > 0 ? 0.97 : -1], [b, -0.1, s > 0 ? 1 : -0.97], rim).box([s > 0 ? 0.97 : -1, low, a], [s > 0 ? 1 : -0.97, -0.1, b], rim);
    }
  if (!grows) return solid;
  // Grass, flowers and a stone or two along them.
  for (const [x, z, k] of [[-0.86, 0.52, 0], [-0.8, -0.84, 1], [0.86, -0.7, 0], [0.3, -0.9, 0], [-0.9, -0.2, 2], [0.9, 0.08, 1], [-0.4, 0.88, 2]])
    if (k === 2) solid.ball([x, 0, z], [0.07, 0.06, 0.06], "#a9a59e", { sides: 6, rows: 3 });
    else {
      for (const [a, b, high] of [[0, 0, 0.16], [0.05, 0.02, 0.11], [-0.04, 0.03, 0.12]]) solid.rod([x + a, 0, z + b], [x + a * 2, high, z + b * 1.5], [0.018, 0], "#6f9a48", { sides: 4, caps: false });
      if (k) solid.ball([x, 0.17, z], [0.03, 0.03, 0.03], "#f2d76b", { sides: 5, rows: 3 });
    }
  return solid;
}
/** Bare ground, where something is begun. */
const earth = () => {
  const solid = islet("#c9a877", "#b3925f", false);
  for (const [x, z, turn] of [[0.72, -0.5, 0], [0.72, -0.32, 0.1], [-0.55, 0.78, 1.5]]) solid.rod([x - 0.2 * Math.cos(turn), 0.05, z - 0.2 * Math.sin(turn)], [x + 0.2 * Math.cos(turn), 0.05, z + 0.2 * Math.sin(turn)], [0.05, 0.05], "#8f6a48", { sides: 6 });
  return solid;
};
/** Round ground for somebody. */
const spot = () => new Solid().rod([0, 0, 0], [0, 0.06 / 0.36, 0], [1, 0.94], "#e8d3a0", { sides: 20 });
/** What one builds with: poles and ledges around a piece. */
const poles = () => {
  const solid = new Solid();
  const corners = [[-1, -1], [1, -1], [1, 1], [-1, 1]];
  corners.forEach(([x, z], k) => {
    const [u, v] = corners[(k + 1) % 4];
    solid.rod([x, 0, z], [x, 1.2, z], [0.04, 0.035], "#d9b27c", { sides: 5 });
    for (const y of [0.5, 1.05]) solid.rod([x * 1.08, y, z * 1.08], [u * 1.08, y, v * 1.08], [0.03, 0.03], "#c49a68", { sides: 5 });
  });
  return solid;
};
const flag = () => new Solid().rod([0, 0, 0], [0, 1.5, 0], [0.045, 0.035], "#6f5038", { sides: 6 }).box([0.03, 0.95, -0.02], [0.72, 1.42, 0.02], own("#ffffff")).ball([0, 1.53, 0], [0.06, 0.06, 0.06], "#ffc94d", { sides: 7, rows: 4 });
const foam = () => new Solid().box([-1.12, SEA_AT, -1.12], [1.12, SEA_AT + 0.015, 1.12], "#67b2bf");
const plank = () => new Solid().box([-0.26, -0.05, -0.085], [0.26, 0.03, 0.085], "#c49a68");
/** A star that somebody has earned, or not yet. */
const star = () => {
  const solid = new Solid().ball([0, 0, 0], [0.065, 0.065, 0.035], "#ffc94d", { sides: 10, rows: 6 });
  for (let k = 0; k < 5; k++) {
    const turn = (k * 2 * Math.PI) / 5;
    solid.rod([0, 0, 0], [0.15 * Math.sin(turn), 0.15 * Math.cos(turn), 0], [0.055, 0], "#ffc94d", { sides: 5, caps: false });
  }
  return solid;
};
/** What is left of something that was lost. */
const ruin = () => {
  const solid = new Solid().box([-0.62, 0, -0.5], [0.6, 0.02, 0.56], "#5b5048");
  for (const [x, z, high, lean] of [[-0.55, -0.42, 0.62, 0.1], [0.5, -0.42, 0.34, -0.06], [0.52, 0.48, 0.5, 0.16], [-0.56, 0.5, 0.2, 0]]) solid.rod([x, 0, z], [x + lean, high, z + lean / 2], [0.055, 0.04], "#4a3a30", { sides: 6 });
  for (const [a, b] of [[[-0.5, 0.06, 0.1], [0.3, 0.3, -0.25]], [[-0.1, 0.05, 0.42], [0.55, 0.05, 0.05]], [[-0.45, 0.05, -0.1], [-0.1, 0.05, 0.5]]]) solid.rod(a, b, [0.05, 0.045], "#6b4f3c", { sides: 6 });
  for (const [x, z, r] of [[0.1, 0.25, 0.1], [-0.25, -0.3, 0.12], [0.3, -0.1, 0.08]]) solid.ball([x, 0.02, z], [r, r * 0.8, r], "#8f8a82", { sides: 6, rows: 4 });
  return solid;
};
/** Ground marked out for what can be begun. */
const stakes = () => {
  const solid = new Solid();
  const corners = [[-1, -1], [1, -1], [1, 1], [-1, 1]];
  corners.forEach(([x, z], k) => {
    const [u, v] = corners[(k + 1) % 4];
    solid.rod([x, 0, z], [x, 0.3, z], [0.05, 0.04], "#d9b27c", { sides: 5 }).rod([x, 0.24, z], [u, 0.24, v], [0.014, 0.014], "#f6e7c4", { sides: 4 });
  });
  return solid;
};
/** Points down at what comes next, and lies around it. */
const arrow = () => {
  const solid = new Solid().box([-0.1, 0.34, -0.05], [0.1, 0.72, 0.05], "#ffc94d");
  for (const z of [0.05, -0.05]) solid.face(z > 0 ? [[-0.3, 0.36, z], [0, 0, z], [0.3, 0.36, z], [0, 0.36, z]] : [[0.3, 0.36, z], [0, 0, z], [-0.3, 0.36, z], [0, 0.36, z]], "#ffc94d");
  return solid.face([[-0.3, 0.36, -0.05], [0, 0, -0.05], [0, 0, 0.05], [-0.3, 0.36, 0.05]], "#e0a52e").face([[0, 0, -0.05], [0.3, 0.36, -0.05], [0.3, 0.36, 0.05], [0, 0, 0.05]], "#e0a52e");
};
const ring = () => {
  const solid = new Solid();
  for (const s of [-1, 1]) solid.box([-1.24, SEA_AT + 0.01, s * 1.19 - 0.05], [1.24, SEA_AT + 0.05, s * 1.19 + 0.05], "#ffc94d").box([s * 1.19 - 0.05, SEA_AT + 0.01, -1.24], [s * 1.19 + 0.05, SEA_AT + 0.05, 1.24], "#ffc94d");
  return solid;
};
/** Mist around what is not in the world yet. */
const mist = () => {
  const solid = new Solid();
  for (const [x, y, z, r] of [[-1, -0.25, 0.9, 0.42], [-0.35, -0.3, 1.15, 0.5], [0.45, -0.3, 1.1, 0.42], [1.1, -0.28, 0.5, 0.46], [1.05, -0.25, -0.35, 0.4], [0.95, -0.3, 1, 0.46]]) solid.ball([x, y, z], [r * 1.1, r * 0.34, r * 1.1], "#8fbcc6", { sides: 10, rows: 6 });
  return solid;
};
const sea = () => new Solid().box([-60, SEA_AT - 1, -60], [60, SEA_AT, 60], SEA);

/** The place on the ground that is `u` to the right and `v` up in the picture. */
export const ground = (u, v) => [(u - v / SIN) * HALF, (-u - v / SIN) * HALF];

const TEAL = [0.1, 0.3, 0.36];

export class Islets {
  constructor(gl) {
    Object.assign(this, { gl, models: new Map(), time: 0 });
    this.lit = new Program(gl, VERTEX + SHAPE, FRAGMENT);
    this.shading = new Program(gl, VERTEX + SHAPE, "void main() {}");
    for (const [name, make] of Object.entries({ islet, earth, foam, plank, sea, star, ruin, stakes, arrow, ring, mist, spot, poles, flag })) this.add(name, make());
    // The light of the island asks for the ground around: here there is no fire.
    this.dark = new Picture(gl, 9, 1, 1);
    this.dark.load(new Uint8Array(4));
  }

  add(name, solid) {
    const kind = { model: new Model(this.gl, solid, WIDE), rows: new Rows(WIDE) };
    this.models.set(name, kind);
    return kind;
  }

  /** Model k of the table, made when it is first seen. */
  piece(k) {
    if (this.models.has(k)) return this.models.get(k);
    const { solid, tall, wide } = piece(k);
    return Object.assign(this.add(k, solid), { tall, wide });
  }

  /** Whether piece k can be drawn now: one model is made for each picture, so that none of them comes late. */
  ready(k) {
    return this.models.has(k) || this.makes-- > 0;
  }

  /** How large piece k is drawn to fit on an island of this width. */
  size(k, width) {
    const { tall, wide } = this.piece(k);
    return !isPerson(k) ? Math.min((width * 0.36) / wide, (width * 0.72) / tall) : width * 0.4;
  }

  /** `bare`: without the sea, on a colour of its own. */
  begin(bare) {
    this.makes = 1;
    this.behind = bare || TEAL;
    for (const { rows } of this.models.values()) rows.clear();
    if (!bare) this.put("sea", [0, 0, 0], 1, [1, 1, 1], 0, WHOLE, 0, 1);
  }

  put(name, [x, height, y], size, colour, turn, fill, shines = 0, what = 0) {
    const kind = typeof name === "number" ? this.piece(name) : this.models.get(name);
    kind.rows.add(x, height, y, size, ...colour, turn, fill, shines, 0, what);
  }

  /** `eye`: the middle of the picture across and up, and pixels to a tile. `pixels`: how many of the canvas it takes, from below. */
  draw({ u, v, scale }, wide, high, dt, shade, pixels = [this.gl.canvas.width, this.gl.canvas.height]) {
    const { gl } = this;
    this.time += dt;
    const [x, y] = ground(u, v);
    const from = [x + 60 * COS * HALF, 60 * SIN, y + 60 * COS * HALF];
    const flat = new Float32Array(16);
    [flat[0], flat[5], flat[10], flat[15]] = [(2 * scale) / wide, (2 * scale) / high, -1 / 120, 1];
    this.view = multiply(flat, look(from, [-COS * HALF, -SIN, -COS * HALF]));
    Object.assign(this, { wide, high, scale });
    const sky = light(HOUR, 0.4, 0);
    const scene = {
      ...sky, eye: from, far: 1e6, pixel: 1 / scale, time: this.time % 1000, haze: [0, 0, 0], quiet: 0, size: [1, 1], ring: [0, 0, 0, 0],
      ground: this.dark, state: this.dark, shade, ...sunView(sky.sunWay, [x, 0, y], Math.max(wide, high / SIN) / scale / 2 + 2, SHADES),
    };
    for (const { model, rows } of this.models.values()) model.load(rows);
    shade.within(() => {
      this.shading.use({ ...scene, view: scene.sunView });
      for (const [name, { model }] of this.models) if (!FLAT.has(name)) model.draw();
    });
    gl.viewport(0, 0, ...pixels);
    gl.clearColor(...this.behind, 1);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    this.lit.use({ ...scene, view: this.view });
    for (const { model } of this.models.values()) model.draw();
  }

  /** Where a place is in the picture, in pixels. */
  on([x, height, y]) {
    const [a, b] = project(this.view, x, height, y);
    return [((a + 1) / 2) * this.wide, ((1 - b) / 2) * this.high];
  }
}
