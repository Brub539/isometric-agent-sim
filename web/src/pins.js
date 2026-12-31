// Pins over all that belongs to one family, while its home is open: the people, their homes, walls, weapons
// and food, and in red whoever carries off some of it.

import { Model, Rows } from "./gl.js";
import { belongings } from "./owners.js";
import { stature } from "./moves.js";
import { Solid, own, programs } from "./solids.js";
import { rgb } from "./theme.js";

const WIDE = 8;
const THEIRS = "#ffd23f";
const STOLEN = "#ff4b3e";
const TALL = { home: 1.45, wall: 1.25, small: 0.55 }; // tiles over the ground
const LEAST = 15; // pixels

const SHAPE = `
void main() {
  vec3 p = point;
  p.y += 0.25 * (1.0 + sin(time * 2.6 + spot.x + spot.z));
  settle(p, facing, visible(spot.w, ${LEAST}.0));
}`;

function pin() {
  const solid = new Solid();
  solid.rod([0, 0, 0], [0, 0.75, 0], [0, 0.5], own(), { sides: 4, caps: false });
  solid.rod([0, 0.75, 0], [0, 1.15, 0], [0.5, 0], own(), { sides: 4, caps: false });
  return solid;
}

export class Pins {
  constructor(gl) {
    this.programs = programs(gl, SHAPE);
    this.model = new Model(gl, pin(), WIDE);
    this.rows = new Rows(WIDE);
  }

  gather({ now, land, moves, camera, family }) {
    this.rows.clear();
    if (family >= 0) {
      const add = (x, y, high, colour) => camera.sees(x, y) && this.rows.add(x, land.at(x, y) + high, y, 0.24, ...rgb(colour).map((c) => c / 255), 0);
      const all = belongings(now, family);
      const on = (t, high) => add(...land.centre(t), high, THEIRS);
      all.homes.forEach((h) => on(now.house[h], TALL.home));
      all.walls.forEach((k) => on(now.works.tile[k], TALL.wall));
      all.heaps.filter((t) => now.home[t] < 0).forEach((t) => on(t, TALL.small));
      all.arms.filter((k) => now.home[now.arms.tile[k]] < 0).forEach((k) => on(now.arms.tile[k], TALL.small));
      const over = (i, colour) => add(...moves.place(i), stature(now.age[i], now.size[i]) + 0.25, colour);
      all.people.forEach((i) => over(i, THEIRS));
      all.thieves.forEach((i) => over(i, STOLEN));
    }
    this.model.load(this.rows, camera);
  }

  draw(scene) {
    if (scene.shading || !this.model.copies) return;
    this.programs.lit.use({ ...scene, snowy: 0 });
    this.model.draw(scene);
  }
}
