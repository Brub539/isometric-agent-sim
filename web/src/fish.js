// The fish that come up the rivers in autumn: silver and red backs in every shallow, and now and then one leaps.
// And the mussels that low water bares.

import { Model, Rows } from "./gl.js";
import { FRESH, SEA } from "./names.js";
import { COPY, STANDING, Solid, own, programs } from "./solids.js";
import { chance } from "./theme.js";

const EACH = 0.13; // biomass for each fish that is drawn
const MOST = 5; // of them on a tile
const LEAPS = 0.16; // share of the time that one is in the air
const BACKS = [[0.72, 0.3, 0.26], [0.62, 0.68, 0.72], [0.8, 0.42, 0.32]];
export const MEAT = 8; // the look of a heap

/** Whether what lies on tile t swims there. */
export const swims = ({ pile_look, wet }, land, t) => pile_look[t] === MEAT && land.kind[t] === FRESH && wet[t];

function fish() {
  const solid = new Solid().ball([0, 0, 0], [0.34, 0.12, 0.09], own(), { sides: 7, rows: 4 });
  solid.ball([-0.36, 0.02, 0], [0.12, 0.13, 0.025], own("#d8dde0"), { sides: 5, rows: 2 });
  return solid.ball([0.02, 0.12, 0], [0.09, 0.07, 0.02], own("#c9ced2"), { sides: 5, rows: 2 });
}

/** Whether what lies on tile t are mussels. */
export const clings = ({ pile_look }, land, t) => pile_look[t] === MEAT && land.kind[t] === SEA;

function mussels() {
  const solid = new Solid();
  for (let k = 0; k < 6; k++) {
    const [turn, far] = [k * 2.4, 0.1 + 0.3 * Math.sqrt(k / 6)];
    solid.ball([far * Math.cos(turn), 0.05, far * Math.sin(turn)], [0.12, 0.06, 0.07], own(k % 2 ? "#39455c" : "#2b3345"), { sides: 6, rows: 3 });
  }
  return solid;
}

export class Fish {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    this.model = new Model(gl, fish(), COPY);
    this.rows = new Rows(COPY);
    this.shells = { model: new Model(gl, mussels(), COPY), rows: new Rows(COPY) };
  }

  gather({ now, land, moves, camera }) {
    const { rows: shells, model } = this.shells;
    [this.rows, shells].forEach((rows) => rows.clear());
    for (const t of camera.distant ? [] : now.places.pile) {
      if (clings(now, land, t)) {
        const [x, y] = land.centre(t);
        if (camera.sees(x, y)) shells.add(x, land.at(x, y), y, 0.5 + 4 * Math.min(0.12, now.pile[t]), 1, 1, 1, chance(t, 81) * 6.28);
      }
      if (!swims(now, land, t)) continue;
      const [cx, cy] = land.centre(t);
      if (!camera.sees(cx, cy)) continue;
      const water = land.waters[t];
      const [fx, fy] = [land.flowx[t], land.flowy[t]];
      const some = Math.min(MOST, Math.ceil(now.pile[t] / EACH));
      for (let k = 0; k < some; k++) {
        const time = moves.time * (0.35 + 0.2 * chance(t, 80 + k)) + 9 * chance(t, 86 + k);
        const part = time % 1;
        const up = part < LEAPS ? Math.sin((part / LEAPS) * Math.PI) : 0;
        // It holds its place against the current, a little to and fro.
        const sway = 0.12 * Math.sin(time * 5 + k);
        const [u, v] = [0.7 * (chance(t, 92 + k) - 0.5), 0.7 * (chance(t, 98 + k) - 0.5)];
        const turn = Math.atan2(fy, -fx) + 0.35 * Math.sin(time * 7);
        const back = BACKS[(t + k) % BACKS.length];
        this.rows.add(cx + u - fx * sway, water - 0.035 + 0.3 * up, cy + v - fy * sway, 0.42 + 0.2 * chance(t, 104 + k), ...back, turn);
      }
    }
    this.model.load(this.rows, camera);
    model.load(shells, camera);
  }

  draw(scene) {
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, sway: 0, nearby: 1e4, clearing: [0, 0, 1, 0] });
    this.model.draw(scene);
    this.shells.model.draw(scene);
  }
}
