// Hay: stacks where a family's animals stand, straw on a field that was cut, and bundles in people's arms.

import { Model, Rows } from "./gl.js";
import { COPY, STANDING, Solid, programs } from "./solids.js";
import { chance } from "./theme.js";

const SHOWS = 12; // energy in it from which on it shows, as the engine counts it
const STACK = 500; // what a tall stack holds
const ARMFUL = 90; // as in the engine: what a grown one carries
const LIES = 0.5; // seconds between two looks at where it lies
const NEARBY = 40; // tiles from the eye within which it is drawn
const [PALE, GOLD, GREEN, POLE] = ["#e3d08c", "#cdb467", "#a9a65c", "#6b4a2f"];

const stack = () =>
  new Solid()
    .ball([0, 0.1, 0], [0.42, 0.24, 0.42], GREEN, { sides: 10, rows: 3, to: 0.6 })
    .ball([0, 0.16, 0], [0.36, 0.46, 0.36], GOLD, { sides: 10, rows: 4, to: 0.5 })
    .ball([0, 0.36, 0], [0.24, 0.3, 0.24], PALE, { sides: 8, rows: 3, to: 0.5 })
    .rod([0, 0.5, 0], [0.01, 0.8, 0], [0.02, 0.015], POLE, { sides: 4 })
    .rod([0.2, 0.05, 0.28], [0.5, 0.03, 0.44], [0.018, 0.008], PALE, { sides: 3, caps: false })
    .rod([-0.3, 0.04, 0.2], [-0.52, 0.02, 0.4], [0.018, 0.008], PALE, { sides: 3, caps: false })
    .rod([0.1, 0.3, 0.3], [0.16, 0.1, 0.44], [0.014, 0.008], PALE, { sides: 3, caps: false });

export class Hay {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    this.model = new Model(gl, stack(), COPY);
    this.rows = new Rows(COPY);
  }

  gather({ now, land, camera, chores }, dt) {
    this.rows.clear();
    if (!now.hay || camera.distant) return this.model.load(this.rows, camera);
    if (now.hay !== this.hay && (!this.hay || chores.turn("hay", LIES))) {
      this.hay = now.hay;
      this.stacks = [];
      for (let t = 0; t < now.hay.length; t++) if (now.hay[t] >= SHOWS) this.stacks.push(t);
    }
    this.stacks?.forEach((t) => {
      const [x, y] = land.centre(t);
      if (camera.sees(x, y)) this.rows.add(x, land.at(x, y), y, 0.35 + 0.75 * Math.sqrt(Math.min(1, now.hay[t] / STACK)), 1, 1, 1, chance(t, 95) * 6);
    });
    now.bundle?.forEach((hay, i) => {
      const [x, y] = [now.px[i], now.py[i]];
      if (hay >= SHOWS && now.energy[i] > 0 && camera.sees(x, y)) this.rows.add(x, land.at(x, y) + 0.5, y, 0.2 + 0.2 * Math.min(1, hay / ARMFUL), 1, 1, 1, i);
    });
    this.model.load(this.rows, camera);
  }

  draw(scene) {
    if (!this.model.copies) return;
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, snowy: 1, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    this.model.draw(scene);
  }
}
