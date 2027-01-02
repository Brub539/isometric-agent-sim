// Fields that are protected against the winter: a low wall of stones around them, and straw mats on poles over the beds. In the warm half of
// the year the mats lie rolled up on the wall. See src/world/covers.rs.

import { Model, Rows } from "./gl.js";
import { COPY, STANDING, Solid, programs } from "./solids.js";
import { YEAR } from "./names.js";
import { chance } from "./theme.js";

const NEARBY = 60; // tiles from the eye within which it is drawn
const CLOSED = 0.58; // the part of the year from which the mats lie over the beds: once the grain is in
const WALL = 0.34; // tiles high
const [STRAW, DARKER, PALER, POLE] = ["#c58f35", "#a5732a", "#d3a548", "#7a5636"];
const STONES = ["#a7a49c", "#8f8c86", "#b6b2a8", "#9a948a"];
const QUARTER = Math.PI / 2;

/** One side of a tile: three rows of stones, not one like the other. */
function wall() {
  const solid = new Solid();
  for (let row = 0; row < 3; row++)
    for (let k = 0; k < 4; k++) {
      const shift = row % 2 ? 0.125 : 0;
      const [from, to] = [Math.max(-0.54, -0.5 + k * 0.25 - shift), Math.min(0.54, -0.25 + k * 0.25 - shift + (k === 3 ? shift : 0))];
      const out = 0.075 - 0.012 * row + 0.02 * chance(k, row + 3);
      solid.box([0.44 - out, (row * WALL) / 3, from + 0.008], [0.44 + out, ((row + 1) * WALL) / 3 - 0.008, to - 0.008], STONES[(k + 2 * row) % STONES.length]);
    }
  return solid;
}

/** A mat over one bed, high at the back and low in front, so that light falls in from below. */
function mat() {
  const solid = new Solid();
  const [back, front, deep] = [0.84, 0.46, 0.56]; // it leaves the front of the bed open, so one sees what grows

  for (const x of [-0.42, 0.42]) {
    solid.rod([x, 0, -0.44], [x, back, -0.44], [0.022, 0.018], POLE, { sides: 5 });
    solid.rod([x, 0, 0.02], [x, front + 0.02, 0.02], [0.022, 0.018], POLE, { sides: 5 });
  }
  const [wide, strips] = [1.0, 9];
  for (let k = 0; k < strips; k++) {
    const [a, b] = [k / strips, (k + 1) / strips - 0.015];
    const at = (s) => [-0.5 + deep * s, back + 0.03 - (back - front) * s];
    const [[z0, y0], [z1, y1]] = [at(a), at(b)];
    const [l, r] = [-wide / 2, wide / 2];
    const tone = [STRAW, DARKER, PALER][k % 3];
    solid.face([[l, y1, z1], [r, y1, z1], [r, y0, z0], [l, y0, z0]], tone);
    solid.face([[l, y0 - 0.035, z0], [r, y0 - 0.035, z0], [r, y1 - 0.035, z1], [l, y1 - 0.035, z1]], POLE);
    solid.face([[l, y1 - 0.035, z1], [r, y1 - 0.035, z1], [r, y1, z1], [l, y1, z1]], tone);
  }
  return solid;
}

/** The same, rolled up between its poles. */
function rolled() {
  const solid = new Solid();
  for (const x of [-0.42, 0.42]) {
    solid.rod([x, 0, -0.44], [x, 0.86, -0.44], [0.022, 0.018], POLE, { sides: 5 });
    solid.rod([x, 0, 0.02], [x, 0.48, 0.02], [0.022, 0.018], POLE, { sides: 5 });
  }
  return solid.rod([-0.48, 0.82, -0.44], [0.48, 0.82, -0.44], [0.07, 0.07], STRAW, { sides: 7 });
}

export class Covers {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    [this.walls, this.mats, this.rolls] = [wall(), mat(), rolled()].map((solid) => ({ model: new Model(gl, solid, COPY), rows: new Rows(COPY) }));
    this.kinds = [this.walls, this.mats, this.rolls];
  }

  gather({ now, land, camera }, dt, still) {
    if (still) return;
    this.kinds.forEach(({ rows }) => rows.clear());
    if (now.shelter && now.shelter !== this.shelter) {
      this.shelter = now.shelter;
      this.beds = [];
      for (let t = 0; t < now.shelter.length; t++) if (now.shelter[t] > 0) this.beds.push(t);
    }
    if (this.beds?.length && camera.now.far < NEARBY) {
      const closed = (now.tick % YEAR) / YEAR >= CLOSED;
      const w = land.width;
      for (const t of this.beds) {
        const [x, y] = land.centre(t);
        if (!camera.sees(x, y)) continue;
        const [up, high] = [now.shelter[t], land.at(x, y)];
        // While it is being built the wall grows out of the ground, and the mats come last.
        [t + 1, t - w, t - 1, t + w].forEach((n, k) => now.shelter[n] > 0 || this.walls.rows.add(x, high - (1 - Math.min(1, up * 1.5)) * WALL, y, 1, 1, 1, 1, k * QUARTER));
        if (up >= 1) (closed ? this.mats : this.rolls).rows.add(x, high, y, 1, 1, 1, 1, 0);
      }
    }
    this.kinds.forEach(({ model, rows }) => model.load(rows, camera));
  }

  draw(scene) {
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    if (!this.kinds.some(({ model }) => model.copies)) return;
    program.use({ ...scene, snowy: 1, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    for (const { model } of this.kinds) if (model.copies) model.draw(scene);
  }
}
