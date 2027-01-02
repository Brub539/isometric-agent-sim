// What lies in the ground and what is made at home: boulders, veins of iron with rust in the cracks, and
// barrels beside the door of whoever has made some.

import { Model, Rows } from "./gl.js";
import { COPY, STANDING, Solid, programs } from "./solids.js";
import { chance } from "./theme.js";

const [BOULDERS, IRON] = [1, 2]; // as in the engine
const NEARBY = 60; // tiles from the eye within which they are drawn
const SPOTS = [[0.56, 0.3], [0.6, 0.02], [0.52, -0.27], [-0.55, 0.32]]; // of barrels, beside the door and behind it

/** A few rocks leaning on each other. `seam`: what runs through them. */
export function rocks(tones, seam) {
  const solid = new Solid()
    .ball([-0.12, 0.12, -0.06], [0.36, 0.42, 0.32], tones[0], { sides: 6, rows: 3 })
    .ball([0.26, 0.04, 0.14], [0.26, 0.28, 0.24], tones[1], { sides: 5, rows: 3 })
    .ball([0.02, 0, 0.36], [0.2, 0.17, 0.18], tones[2], { sides: 5, rows: 2 });
  if (!seam) return solid;
  for (const [a, b] of [[[-0.38, 0.2, 0.12], [0.02, 0.5, 0.1]], [[-0.3, 0.05, 0.24], [0.12, 0.34, 0.2]], [[0.14, 0.2, 0.3], [0.44, 0.14, 0.26]], [[-0.44, 0.3, -0.14], [-0.06, 0.52, -0.2]]])
    solid.rod(a, b, [0.05, 0.035], seam, { sides: 4 });
  return solid;
}

export function barrel() {
  const [stave, hoop] = ["#a4713f", "#4d4a4c"];
  const solid = new Solid().rod([0, 0, 0], [0, 0.17, 0], [0.115, 0.145], stave, { sides: 9, caps: false });
  solid.rod([0, 0.17, 0], [0, 0.34, 0], [0.145, 0.115], "#b27f4a", { sides: 9 });
  for (const [y, r] of [[0.05, 0.13], [0.26, 0.137]]) solid.rod([0, y, 0], [0, y + 0.028, 0], [r, r], hoop, { sides: 9, caps: false });
  return solid.rod([0, 0.335, 0], [0, 0.345, 0], [0.095, 0.095], "#8a5c33", { sides: 9 });
}

export class Mines {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    const all = { [BOULDERS]: rocks(["#a9a6a0", "#bab6ae", "#98958f"]), [IRON]: rocks(["#7a6a66", "#8a7670", "#6b5d5a"], "#c4602c"), barrel: barrel() };
    this.kinds = Object.fromEntries(Object.entries(all).map(([name, solid]) => [name, { model: new Model(gl, solid, COPY), rows: new Rows(COPY) }]));
  }

  gather({ now, land, camera }, dt, still) {
    if (still) return;
    for (const { rows } of Object.values(this.kinds)) rows.clear();
    if (land !== this.land) {
      this.land = land;
      this.places = Array.from(land.mines.keys()).filter((t) => this.kinds[land.mines[t]]);
    }
    for (const t of this.places) {
      const [x, y] = land.centre(t).map((c, k) => c + 0.3 * (chance(t, 70 + k) - 0.5));
      if (camera.sees(x, y)) this.kinds[land.mines[t]].rows.add(x, land.at(x, y), y, 0.85 + 0.4 * chance(t, 72), 1, 1, 1, chance(t, 73) * 6);
    }
    now.house.forEach((t, h) => {
      const some = now.strength[h] > 0 && !camera.distant ? Math.floor(now.barrels[h]) : 0;
      const turn = land.outlook(t);
      for (let k = 0; k < some; k++) {
        const [u, v] = SPOTS[k];
        const [cx, cy] = land.centre(t);
        const [x, y] = [cx + u * Math.cos(turn) + v * Math.sin(turn), cy - u * Math.sin(turn) + v * Math.cos(turn)];
        if (camera.sees(x, y)) this.kinds.barrel.rows.add(x, land.at(x, y), y, 1, 1, 1, 1, chance(t, 74 + k) * 6);
      }
    });
    for (const { model, rows } of Object.values(this.kinds)) model.load(rows, camera);
  }

  draw(scene) {
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, snowy: 1, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    for (const { model } of Object.values(this.kinds)) model.draw(scene);
  }
}
