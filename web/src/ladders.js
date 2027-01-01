// Ladders that people have leaned against tall steps: two poles, and rungs tied between them.

import { Model, Rows } from "./gl.js";
import { RISE } from "./land.js";
import { COPY, STANDING, Solid, programs } from "./solids.js";

const NEARBY = 90; // tiles from the eye within which they are drawn
export const SIDES = [[1, 0], [0, 1], [-1, 0], [0, -1]]; // as the engine counts them
export const PIECE = RISE / 2; // tiles of height in one piece: half a level
export const LEANS = 0.045; // tiles that each piece stands further from the face than the one above it
const [WOOD, RUNG] = ["#8a6544", "#c49a68"];

/** Half a level of a ladder, which leans towards +z. */
function piece() {
  const solid = new Solid();
  for (const x of [-0.13, 0.13]) solid.rod([x, -0.01, -LEANS], [x, PIECE + 0.01, 0], [0.026, 0.026], WOOD, { sides: 5 });
  for (const part of [0.25, 0.75]) {
    const [y, z] = [PIECE * part, LEANS * (part - 1) - 0.02];
    solid.rod([-0.16, y, z], [0.16, y, z], [0.018, 0.018], RUNG, { sides: 5 });
  }
  return solid;
}

export class Ladders {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    this.model = new Model(gl, piece(), COPY);
    this.rows = new Rows(COPY);
  }

  gather({ land, camera }) {
    this.rows.clear();
    // Few tiles ever have one, so they are looked up once after each change of the ground.
    if (this.known !== land.rungs) {
      this.known = land.rungs;
      this.all = [];
      land.rungs?.forEach((bits, t) => bits && SIDES.forEach((side, k) => bits & (1 << k) && this.all.push([t, side])));
    }
    for (const [t, [dx, dy]] of this.all ?? []) {
      const [x, y] = land.centre(t);
      const low = land.at(x, y);
      const rise = land.at(x + dx, y + dy) - low;
      if (rise <= 0 || !camera.sees(x, y)) continue; // the same one, seen from above
      const pieces = Math.round(rise / PIECE) + 1;
      for (let k = 0; k < pieces; k++) {
        const off = 0.47 - LEANS * (pieces - 1 - k);
        this.rows.add(x + off * dx, low + k * PIECE, y + off * dy, 1, 1, 1, 1, Math.atan2(dx, dy));
      }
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
