// Pins over all that belongs to one family, while its home is open: the people, their homes, walls, weapons
// and food, and in red whoever carries off some of it. A store that is open shows who works for it, in blue. And over
// every store of a village a flag flies.

import { Model, Rows } from "./gl.js";
import { belongings } from "./owners.js";
import { atWork, storeAt, stores } from "./village.js";
import { stature } from "./moves.js";
import { Solid, own, programs } from "./solids.js";
import { SWITCHES } from "./switches.js";
import { rgb } from "./theme.js";

const WIDE = 8;
const THEIRS = "#ffd23f";
const STOLEN = "#ff4b3e";
const WORKS = "#3fc1ff"; // whoever is at a job of the village, and the places of its jobs
const ILL = "#a6e22e";
const TALL = { home: 1.45, wall: 1.25, small: 0.55 }; // tiles over the ground
const LEAST = 15; // pixels

const SHAPE = `
void main() {
  vec3 p = point;
  p.y += 0.25 * (1.0 + sin(time * 2.6 + spot.x + spot.z));
  settle(p, facing, visible(spot.w, ${LEAST}.0));
}`;

const FLAG = `
void main() {
  vec3 p = point;
  p.z += 0.12 * p.x * sin(time * 3.0 - 4.0 * p.x + spot.x);
  settle(p, facing, visible(spot.w, 26.0));
}`;
const CLOTH = "#ffb02e";
const FLIES = 1.1; // tiles over the ground, at which its cloth is above a roof

function flag() {
  const solid = new Solid();
  solid.rod([0, -FLIES / 0.62, 0], [0, 1.5, 0], [0.045, 0.035], own("#8a5a33", 0), { sides: 5 });
  for (let k = 0; k < 4; k++) solid.box([0.04 + 0.22 * k, 0.8, -0.02], [0.04 + 0.22 * (k + 1), 1.42, 0.02], own());
  return solid;
}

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
    this.waves = programs(gl, FLAG);
    this.flags = new Model(gl, flag(), WIDE);
    this.stores = new Rows(WIDE);
  }

  gather({ now, land, standing, moves, camera, groups, family, home, ailing }) {
    this.rows.clear();
    this.stores.clear();
    for (const t of stores(now)) {
      const [x, y] = standing.corner(t);
      const cloth = SWITCHES.signs ? groups.colourOfVillage(now, t) : CLOTH;
      if (camera.sees(x, y)) this.stores.add(x, land.at(x, y) + FLIES, y, 0.62, ...rgb(cloth).map((c) => c / 255), 0);
    }
    this.flags.load(this.stores, camera);
    const store = storeAt(now, home);
    if (ailing) {
      const mark = (x, y, high) => camera.sees(x, y) && this.rows.add(x, land.at(x, y) + high, y, 0.24, ...rgb(ILL).map((c) => c / 255), 0);
      now.sick?.forEach((left, i) => left > 0 && now.energy[i] > 0 && moves.bodies[i] && mark(...moves.place(i), stature(now.age[i], now.size[i]) + 0.25));
      now.asick?.forEach((left, a) => left > 0 && now.afood[a] > 0 && mark(now.ax[a], now.ay[a], 0.85));
    }
    if (family >= 0 || store >= 0) {
      const add = (x, y, high, colour) => camera.sees(x, y) && this.rows.add(x, land.at(x, y) + high, y, 0.24, ...rgb(colour).map((c) => c / 255), 0);
      const on = (t, high, colour = THEIRS) => add(...land.centre(t), high, colour);
      const over = (i, colour) => add(...moves.place(i), stature(now.age[i], now.size[i]) + 0.25, colour);
      if (store >= 0) {
        const { people, tiles } = atWork(now, store);
        people.forEach((i) => over(i, WORKS));
        tiles.filter((t) => t !== home).forEach((t) => on(t, now.home[t] >= 0 ? TALL.home : TALL.small, WORKS));
      }
      const all = store >= 0 ? { homes: [], walls: [], heaps: [], arms: [], people: [], thieves: [] } : belongings(now, family);
      all.homes.forEach((h) => on(now.house[h], TALL.home));
      all.walls.forEach((k) => on(now.works.tile[k], TALL.wall));
      all.heaps.filter((t) => now.home[t] < 0).forEach((t) => on(t, TALL.small));
      all.arms.filter((k) => now.home[now.arms.tile[k]] < 0).forEach((k) => on(now.arms.tile[k], TALL.small));
      all.people.forEach((i) => over(i, THEIRS));
      all.thieves.forEach((i) => over(i, STOLEN));
    }
    this.model.load(this.rows, camera);
  }

  draw(scene) {
    if (scene.shading) return;
    if (this.flags.copies) {
      this.waves.lit.use({ ...scene, snowy: 0 });
      this.flags.draw(scene);
    }
    if (!this.model.copies) return;
    this.programs.lit.use({ ...scene, snowy: 0 });
    this.model.draw(scene);
  }
}
