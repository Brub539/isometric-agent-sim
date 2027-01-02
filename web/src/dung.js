// Dung where a herd has stood for long or somebody heaped it up: the soil lives on it. Single pats don't show.

import { Model, Rows } from "./gl.js";
import { COPY, STANDING, Solid, programs } from "./solids.js";
import { chance } from "./theme.js";

const HEAP = 0.12; // from which on it shows
const FULL = 0.6;
const LIES = 0.5; // seconds between two looks at where it lies
const NEARBY = 30; // tiles from the eye within which it is drawn

const heap = () =>
  new Solid()
    .ball([0, 0.02, 0], [0.34, 0.16, 0.3], "#6d5535", { sides: 8, rows: 2, to: 0.5 })
    .ball([0.06, 0.1, 0.02], [0.2, 0.14, 0.18], "#7d6440", { sides: 7, rows: 2, to: 0.5 })
    .rod([-0.12, 0.08, 0.1], [0.2, 0.2, -0.05], [0.012, 0.008], "#c9ad6a", { sides: 3, caps: false });

export class Dung {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    this.model = new Model(gl, heap(), COPY);
    this.rows = new Rows(COPY);
  }

  gather({ now, land, room, camera, chores }, dt, still) {
    if (still) return;
    this.rows.clear();
    if (now.dung !== this.dung && (!this.dung || chores.turn("dung", LIES))) {
      this.dung = now.dung;
      this.heaps = [];
      for (let t = 0; t < now.dung.length; t++) if (now.dung[t] >= HEAP) this.heaps.push(t);
      this.spots = this.heaps.map((t) => room.clear(...land.centre(t).map((c, k) => c + 0.6 * (chance(t, 90 + k) - 0.5)), 0.2));
    }
    if (!camera.distant)
      this.heaps?.forEach((t, n) => {
        const [x, y] = this.spots[n];
        if (camera.sees(x, y)) this.rows.add(x, land.at(x, y), y, 0.5 + 0.5 * Math.min(1, now.dung[t] / FULL), 1, 1, 1, chance(t, 92) * 6);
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
