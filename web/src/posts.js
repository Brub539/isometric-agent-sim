// Posts that say whose land it is: a tall stake with notches and a strip of cloth in the colour of the group.
// Weather bleaches the cloth until somebody renews it.

import { Model, Rows } from "./gl.js";
import { COPY, STANDING, Solid, own, programs } from "./solids.js";
import { chance, rgb } from "./theme.js";

const NEARBY = 90; // tiles from the eye within which they are drawn
const HIGH = 1.15;
const SMALLEST = 0.55; // of its height, for one that is about to fall or was only begun

function stake() {
  const solid = new Solid().rod([0, -0.15, 0], [0, HIGH, 0], [0.055, 0.042], "#8a6544", { sides: 7 });
  solid.rod([0, HIGH, 0], [0, HIGH + 0.09, 0], [0.042, 0], "#e2c493", { sides: 7, caps: false });
  for (const y of [0.42, 0.52, 0.62]) solid.rod([0, y, 0], [0, y + 0.035, 0], [0.06, 0.06], "#e2c493", { sides: 7, caps: false });
  solid.rod([-0.22, HIGH - 0.13, 0], [0.22, HIGH - 0.13, 0], [0.022, 0.022], "#6f5038", { sides: 5 });
  return solid.box([-0.19, HIGH - 0.5, -0.012], [0.19, HIGH - 0.13, 0.012], own("#ffffff", 0.95));
}

export class Posts {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    this.model = new Model(gl, stake(), COPY);
    this.rows = new Rows(COPY);
  }

  gather({ groups, land, room, camera }, dt, still) {
    if (still && this.seen === groups.seen) return;
    this.seen = groups.seen;
    this.rows.clear();
    const { postat = [], posted, post } = groups.land ?? {};
    for (let b = 0; b < postat.length; b++) {
      if (postat[b] < 0) continue;
      const [x, y] = room.clear(...land.centre(postat[b]), 0.08);
      if (!camera.sees(x, y)) continue;
      const cloth = rgb(groups.colour(posted[b])).map((c) => (c / 255) * post[b] + 0.9 * (1 - post[b]));
      this.rows.add(x, land.at(x, y), y, SMALLEST + (1 - SMALLEST) * post[b], ...cloth, chance(postat[b], 77) * 3);
    }
    this.model.load(this.rows, camera);
  }

  draw(scene) {
    if (!this.model.copies) return;
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, snowy: 1, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    this.model.draw(scene);
  }
}
