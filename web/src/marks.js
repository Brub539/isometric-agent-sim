// The marks that people put up on land: a notched post in the colour of their group, as tall as it is plain.

import { Model, Rows } from "./gl.js";
import { COPY, STANDING, Solid, own, programs } from "./solids.js";
import { chance, rgb } from "./theme.js";

const WOOD = "#7a5a3e";
const TALL = 0.95; // tiles, when it is finished
const YARD = 0.95; // tiles from the middle of a home to its yard
const NEARBY = 45; // tiles from the eye within which they are drawn

function post() {
  const solid = new Solid().rod([0, -0.1, 0], [0, 0.8, 0], [0.085, 0.07], WOOD, { sides: 6, caps: false });
  for (const y of [0.34, 0.56]) solid.rod([0, y, 0], [0, y + 0.1, 0], [0.1, 0.095], own(), { sides: 6 });
  solid.rod([0, 0.8, 0], [0, 1, 0], [0.105, 0], WOOD, { sides: 6 });
  for (const [x, z, r] of [[0.13, 0.06, 0.08], [-0.1, 0.1, 0.07], [0.02, -0.13, 0.075]]) solid.ball([x, 0.02, z], [r, r * 0.8, r], "#a7a49c", { sides: 5, rows: 3 });
  return solid;
}

export class Marks {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    this.model = new Model(gl, post(), COPY);
    this.rows = new Rows(COPY);
  }

  gather({ groups, land, camera, now }) {
    this.rows.clear();
    if (!camera.distant)
      for (const { t, much, group } of groups.marks) {
        const off = now.home[t] >= 0 ? YARD : 0.3; // beside a home, not in it
        const [x, y] = land.centre(t).map((c, k) => c + (k ? off : -off));
        if (!camera.sees(x, y)) continue;
        const colour = rgb(groups.colour(group)).map((c) => c / 255);
        this.rows.add(x, land.at(x, y), y, TALL * (0.35 + 0.65 * much), ...colour, chance(t, 7) * 6);
      }
    this.model.load(this.rows);
  }

  draw(scene) {
    if (!this.model.copies) return;
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, snowy: 1, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    this.model.draw();
  }
}
