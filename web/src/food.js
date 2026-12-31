// Food that lies on the ground, is stored in a home or passes from hand to hand. A heap is as large as
// there is food in it.

import { Model, Rows } from "./gl.js";
import { COPY, STANDING, Solid, around, own, programs } from "./solids.js";
import { rgb } from "./theme.js";

/** What each of the eight looks of plant bears. */
export const FRUIT = [
  "#c8625a", "#6688c4", "#d3a650", "#8f7dc0", "#a5bf62", "#d98d76", "#e6e6e2", "#5aa89c",
];
const MEAT = "#b8434a";
/** The colour of food by its look, from 0 to 1. The last is meat. */
export const FOOD = [...FRUIT, MEAT].map((hex) => rgb(hex).map((c) => c / 255));
const SIZE = 0.17; // of a heap that holds one unit of biomass, in tiles
const CORNER = 0.74; // tiles from the middle of a home to its corner

function heap() {
  const solid = new Solid();
  const lump = { sides: 6, rows: 3 };
  for (const [x, z] of around(6, 0.55)) solid.ball([x, 0.2, z], [0.36, 0.3, 0.36], own("#e9e2ec"), lump);
  for (const [x, z] of around(3, 0.26, 0.5)) solid.ball([x, 0.55, z], [0.34, 0.3, 0.34], own(), lump);
  return solid.ball([0, 0.85, 0], [0.3, 0.26, 0.3], own(), lump);
}

export class Food {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    this.model = new Model(gl, heap(), COPY);
    this.rows = new Rows(COPY);
  }

  gather({ now, land, moves, camera, standing }) {
    this.rows.clear();
    if (camera.distant) return this.model.load(this.rows, camera);
    now.places.pile.forEach((t) => {
      if (now.pile_look[t] < 0) return;
      const indoors = now.home[t] >= 0;
      const size = SIZE * Math.cbrt(now.pile[t]);
      const way = land.outlook(t) + (3 * Math.PI) / 4; // to a corner at the back of the home
      const home = standing.of(t);
      const out = indoors ? (CORNER - size) * home.size : 0;
      const [x, y] = [home.x + out * Math.sin(way), home.y + out * Math.cos(way)];
      if (camera.sees(x, y)) this.rows.add(x, land.at(x, y), y, size, ...FOOD[now.pile_look[t]], t);
    });
    for (const { from, to, part, look } of moves.handovers()) {
      const [x, y] = [from.x + (to.x - from.x) * part, from.y + (to.y - from.y) * part];
      const high = land.at(x, y) + 0.3 + 0.35 * Math.sin(part * Math.PI);
      this.rows.add(x, high, y, 0.09, ...FOOD[look], 0);
    }
    this.model.load(this.rows, camera);
  }

  draw(scene) {
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, sway: 0, nearby: 1e4, clearing: [0, 0, 1, 0] });
    this.model.draw(scene);
  }
}
