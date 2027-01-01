// Pillars that people set where the ground does not carry: posts at the corners of a tile, and on four of them a
// floor of planks, over water or beside it. A load of earth on the floor makes a bed.

import { Model, Rows } from "./gl.js";
import { PILLARS } from "./land.js";
import { COPY, STANDING, Solid, programs } from "./solids.js";

const NEARBY = 70; // tiles from the eye within which they are drawn
const LONG = 1.5; // tiles that a post reaches down from its top. The ground hides the rest
const OUT = 0.4; // tiles from the middle of the tile to a post
const PROUD = 0.1; // tiles that a post stands out of the ground while there is no floor on it
const CORNERS = [[-1, -1], [1, 1], [1, -1], [-1, 1]];
const [WOOD, PALE, DARK] = ["#a97c4f", "#c49a68", "#6f5038"];

function post() {
  const solid = new Solid().rod([0, -LONG, 0], [0, 0, 0], [0.07, 0.06], DARK, { sides: 7 });
  return solid.rod([0, -0.16, 0], [0, -0.11, 0], [0.078, 0.078], "#d9c08f", { sides: 7, caps: false }); // the rope around it
}

/** Planks on two beams. What stands on them stands at height 0. */
function floor() {
  const solid = new Solid();
  for (const z of [-0.34, 0.34]) solid.box([-0.49, -0.12, z - 0.045], [0.49, -0.05, z + 0.045], DARK);
  for (let k = 0; k < 6; k++) solid.box([-0.495 + 0.166 * k, -0.05, -0.5], [-0.337 + 0.166 * k, 0, 0.5], k % 2 ? PALE : WOOD);
  return solid;
}

/** Earth between low boards. */
function bed() {
  const solid = new Solid().box([-0.44, 0, -0.44], [0.44, 0.07, 0.44], "#7d5c3f");
  for (const s of [-1, 1]) {
    solid.box([-0.47, 0, s * 0.455 - 0.02], [0.47, 0.1, s * 0.455 + 0.02], WOOD);
    solid.box([s * 0.455 - 0.02, 0, -0.44], [s * 0.455 + 0.02, 0.1, 0.44], WOOD);
  }
  return solid;
}

export class Pillars {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    const kind = (solid) => ({ model: new Model(gl, solid, COPY), rows: new Rows(COPY) });
    Object.assign(this, { post: kind(post()), floor: kind(floor()), bed: kind(bed()) });
    this.kinds = [this.post, this.floor, this.bed];
  }

  gather({ land, camera }, dt, still) {
    if (still && this.moved === land.moved) return;
    if (land !== this.land || this.moved !== land.moved) {
      Object.assign(this, { land, moved: land.moved });
      this.places = [];
      for (let t = 0; t < (land.props?.length ?? 0); t++) if (land.props[t]) this.places.push(t);
    }
    for (const { rows } of this.kinds) rows.clear();
    for (const t of this.places) {
      const [x, y] = land.centre(t);
      if (!camera.sees(x, y)) continue;
      const [n, high] = [land.props[t], land.floors.get(t)];
      CORNERS.slice(0, n).forEach(([dx, dy]) => {
        const [u, v] = [x + OUT * dx, y + OUT * dy];
        const top = high ?? Math.max(land.at(u, v), land.surface(u, v)) + PROUD;
        this.post.rows.add(u, top - (high === undefined ? 0 : 0.05), v, -1, 1, 1, 1, 0);
      });
      if (n >= PILLARS) this.floor.rows.add(x, high, y, -1, 1, 1, 1, 0);
      if (n > PILLARS) this.bed.rows.add(x, high, y, -1, 1, 1, 1, 0);
    }
    for (const { model, rows } of this.kinds) model.load(rows, camera);
  }

  draw(scene) {
    if (!this.places.length) return;
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, snowy: 1, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    for (const { model } of this.kinds) if (model.copies) model.draw(scene);
  }
}
