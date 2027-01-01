// Holes in the ice of frozen lakes: dark water with the broken ice around it, the rods that stand beside it, and a
// skin of new ice over one that nobody uses.

import { Model, Rows } from "./gl.js";
import { COPY, STANDING, Solid, programs } from "./solids.js";
import { chance } from "./theme.js";

const OPEN = 0.5; // as in the engine: less than that is a dent, or frozen over again
const WIDE = 0.27; // tiles from the middle of a hole to its edge
const MOST = 4; // rods at one
const NEARBY = 60; // tiles from the eye within which they are drawn

/** Broken ice, and in it water or what has frozen on it. */
function hole(water) {
  const solid = new Solid().rod([0, -0.02, 0], [0, 0.008, 0], [WIDE, WIDE], water, { sides: 9 });
  for (let k = 0; k < 9; k++) {
    const turn = (k / 9) * 2 * Math.PI + 0.3 * chance(k, 3);
    const far = WIDE + 0.03 + 0.05 * chance(k, 4);
    const size = 0.05 + 0.05 * chance(k, 5);
    solid.ball([far * Math.sin(turn), 0.01, far * Math.cos(turn)], [size, 0.03 + 0.04 * chance(k, 6), size * 0.8], k % 2 ? "#dcecf4" : "#f4fafd", { sides: 5, rows: 2 });
  }
  return solid;
}

/** Stuck into the ice beside the hole, with its line in the water. */
function rod() {
  const [foot, tip] = [[0, 0, -WIDE - 0.12], [0, 0.34, -0.03]];
  const solid = new Solid().rod(foot, tip, [0.014, 0.006], "#8a6a3f", { sides: 5 });
  solid.rod(tip, [0, 0, 0.02], [0.004, 0.004], "#e8e4d8", { sides: 3, caps: false });
  return solid;
}

export class Holes {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    const all = { open: hole("#16384c"), shut: hole("#9cc3d6"), rod: rod() };
    this.kinds = Object.fromEntries(Object.entries(all).map(([name, solid]) => [name, { model: new Model(gl, solid, COPY), rows: new Rows(COPY) }]));
  }

  gather({ now, land, camera }) {
    for (const { rows } of Object.values(this.kinds)) rows.clear();
    const { holes } = now;
    if (holes && !camera.distant) {
      for (let k = 0; k < holes.tile.length; k++) {
        const t = holes.tile[k];
        if (t < 0) continue;
        const [x, y] = land.centre(t);
        if (!camera.sees(x, y)) continue;
        const open = holes.open[k];
        const height = land.surface(x, y) + 0.01;
        const turn = chance(t, 8) * 6;
        this.kinds[open >= OPEN ? "open" : "shut"].rows.add(x, height, y, 0.45 + 0.55 * open, 1, 1, 1, turn);
        for (let r = 0; r < Math.min(MOST, Math.ceil(holes.rods[k])); r++) this.kinds.rod.rows.add(x, height, y, 1, 1, 1, 1, turn + 0.5 + r * 1.6);
      }
    }
    for (const { model, rows } of Object.values(this.kinds)) model.load(rows, camera);
  }

  draw(scene) {
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, snowy: 0, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    for (const { model } of Object.values(this.kinds)) if (model.copies) model.draw(scene);
  }
}

/** What there is to say about a hole on tile t, or null. */
export function aboutHole({ holes, ice }, t) {
  const k = holes ? holes.tile.indexOf(t) : -1;
  if (k < 0 || !ice?.[t]) return null;
  const rods = Math.ceil(holes.rods[k]);
  const sit = holes.lines_were[k];
  const lines = ["Hole in the ice"];
  if (holes.open[k] < OPEN) lines.push("Not open yet, or frozen over again");
  else if (sit > 0) lines.push(sit === 1 ? "Somebody fishes here" : `${sit} people fish here`);
  else lines.push("Nobody is here, so it will freeze over");
  if (rods > 0) lines.push(rods === 1 ? "1 fishing rod" : `${rods} fishing rods`);
  return lines;
}
