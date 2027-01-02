// What lies in the ground and what is made at home: boulders, veins of iron with rust in the cracks, and
// barrels beside the home of whoever has made some.

import { placesBy } from "./food.js";
import { Model, Rows } from "./gl.js";
import { COPY, STANDING, Solid, programs } from "./solids.js";
import { chance } from "./theme.js";

const [BOULDERS, IRON] = [1, 2]; // as in the engine
const SMALLER = 0.82; // than they were modelled
const CASK = 0.74; // of a barrel's measures, which fit a boat
const NEARBY = 60; // tiles from the eye within which they are drawn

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
  const [stave, hoop, lid] = ["#a4713f", "#4d4a4c", "#d0a06a"];
  const solid = new Solid().rod([0, 0, 0], [0, 0.17, 0], [0.115, 0.145], stave, { sides: 9, caps: false });
  solid.rod([0, 0.17, 0], [0, 0.34, 0], [0.145, 0.115], "#b27f4a", { sides: 9 });
  for (const [y, r] of [[0.05, 0.13], [0.26, 0.137]]) solid.rod([0, y, 0], [0, y + 0.028, 0], [r, r], hoop, { sides: 9, caps: false });
  // A lid of boards with a bung: from above it would be a tub or a stump otherwise.
  solid.rod([0, 0.335, 0], [0, 0.346, 0], [0.1, 0.1], lid, { sides: 9 }).rod([0.035, 0.346, 0.03], [0.035, 0.362, 0.03], [0.02, 0.016], "#6b4526", { sides: 6 });
  for (const x of [-0.035, 0.035]) solid.box([x - 0.005, 0.346, -0.09], [x + 0.005, 0.349, 0.09], "#8a5c33");
  return solid;
}

export class Mines {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    const all = { [BOULDERS]: rocks(["#a9a6a0", "#bab6ae", "#98958f"]), [IRON]: rocks(["#7a6a66", "#8a7670", "#6b5d5a"], "#c4602c"), barrel: barrel() };
    this.kinds = Object.fromEntries(Object.entries(all).map(([name, solid]) => [name, { model: new Model(gl, solid, COPY), rows: new Rows(COPY) }]));
  }

  /** Every rock: its tile, where it lies and how large it is. */
  lie(land, use) {
    if (land !== this.land) {
      this.land = land;
      this.places = Array.from(land.mines.keys()).filter((t) => this.kinds[land.mines[t]]);
    }
    for (const t of this.places) use(t, ...land.centre(t).map((c, k) => c + 0.3 * (chance(t, 70 + k) - 0.5)), SMALLER * (0.85 + 0.4 * chance(t, 72)));
  }

  /** Tells where rocks are in the way, and how wide. */
  rocks(land, tell) {
    this.lie(land, (t, x, y, size) => tell(x, y, 0.36 * size));
  }

  gather(view, dt, still) {
    const { now, land, camera } = view;
    if (still) return;
    for (const { rows } of Object.values(this.kinds)) rows.clear();
    this.lie(land, (t, x, y, size) => {
      if (camera.sees(x, y)) this.kinds[land.mines[t]].rows.add(x, land.at(x, y), y, size, 1, 1, 1, chance(t, 73) * 6);
    });
    now.house.forEach((t, h) => {
      const some = now.strength[h] > 0 && !camera.distant ? Math.floor(now.barrels[h]) : 0;
      if (!some || !camera.sees(...land.centre(t))) return;
      placesBy(view, t).barrels.forEach(({ at: [x, high, y] }, k) => this.kinds.barrel.rows.add(x, high, y, CASK, 1, 1, 1, chance(t, 74 + k) * 6));
    });
    for (const { model, rows } of Object.values(this.kinds)) model.load(rows, camera);
  }

  draw(scene) {
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, snowy: 1, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    for (const { model } of Object.values(this.kinds)) model.draw(scene);
  }
}
