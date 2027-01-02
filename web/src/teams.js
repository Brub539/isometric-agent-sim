// What animals pull: a plow in front of whoever walks behind it, or a sledge with the harvest.

import { Model, Rows } from "./gl.js";
import { LONG } from "./measures.js";
import { CATTLE, goal } from "./names.js";
import { COPY, STANDING, Solid, programs } from "./solids.js";

const NEARBY = 60; // tiles from the eye within which they are drawn
const IN_THE_GROUND = 2; // ticks since a plow last cut, up to which it is in the ground
const DELIVERS = 2; // what an animal is about, as in the engine
const SMALL = LONG[CATTLE] / 0.84; // of the measures below, which fit an animal that is 0.84 tiles long
const FULL = 30; // biomass on a full sledge, as in the engine
const YOKE = 1.17 * LONG[CATTLE]; // tiles from the handle of a plow to the middle of the animal, whose shoulders are under the yoke
const BEHIND = 0.93 * LONG[CATTLE]; // tiles that a sledge is behind the animal
const [WOOD, PALE, DARK, IRON, STRAW] = ["#a97c4f", "#c49a68", "#6f5038", "#4b4a4c", "#e0c06a"];

/** An ard: a share, a beam to the yoke and a stilt to hold it by. The yoke lies across the animal's shoulders, and whoever holds it walks behind. */
export function plow() {
  const solid = new Solid().rod([0, 0.52, 0.02], [0, 0.06, 0.34], [0.022, 0.032], WOOD, { sides: 6 });
  solid.rod([-0.09, 0.52, 0.02], [0.09, 0.52, 0.02], [0.018, 0.018], DARK, { sides: 5 });
  solid.rod([0, 0.12, 0.3], [0, 0.27, 0.5], [0.03, 0.024], PALE, { sides: 6 }).rod([-0.19, 0.27, 0.5], [0.19, 0.27, 0.5], [0.02, 0.02], DARK, { sides: 5 });
  solid.rod([0, 0.07, 0.24], [0, -0.04, 0.5], [0.045, 0.004], IRON, { sides: 5 });
  for (const x of [-0.19, 0.19]) solid.rod([x, 0.27, 0.5], [x, 0.56, 1.28], [0.012, 0.012], PALE, { sides: 4 }); // along both flanks
  return solid.rod([-0.23, 0.58, 1.28], [0.23, 0.58, 1.28], [0.032, 0.032], DARK, { sides: 6 });
}

/** Two runners and some boards, drawn by shafts. */
function sledge() {
  const solid = new Solid();
  for (const x of [-0.19, 0.19]) {
    solid.rod([x, 0.035, -0.34], [x, 0.035, 0.28], [0.03, 0.03], DARK, { sides: 5 }).rod([x, 0.035, 0.28], [x, 0.14, 0.4], [0.03, 0.02], DARK, { sides: 5 });
    solid.rod([x, 0.1, 0.34], [x * 0.9, 0.44, 0.98], [0.018, 0.016], PALE, { sides: 5 });
  }
  for (let k = 0; k < 5; k++) solid.box([-0.23, 0.075, -0.32 + 0.13 * k], [0.23, 0.1, -0.22 + 0.13 * k], k % 2 ? WOOD : PALE);
  return solid;
}

/** Sheaves, as on a full sledge. */
function sheaves() {
  const solid = new Solid();
  for (const [x, y, z] of [[-0.12, 0.17, -0.02], [0.1, 0.17, -0.06], [-0.01, 0.17, 0.08], [0, 0.29, -0.03]]) {
    solid.rod([x, y, z - 0.25], [x, y + 0.01, z + 0.2], [0.05, 0.085], STRAW, { sides: 7 });
    solid.rod([x, y, z - 0.05], [x, y, z + 0.0], [0.082, 0.084], "#b98d3e", { sides: 7, caps: false });
  }
  return solid;
}

export class Teams {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    this.things = Object.entries({ plow, sledge, sheaves }).map(([name, make]) => [name, { model: new Model(gl, make(), COPY), rows: new Rows(COPY) }]);
    this.rows = Object.fromEntries(this.things.map(([name, { rows }]) => [name, rows]));
  }

  gather(view) {
    const { now, land, camera, beasts = [] } = view;
    this.things.forEach(([, { rows }]) => rows.clear());
    if (now.teams && !camera.distant) {
      const leader = new Map();
      for (let i = 0; i < now.uid.length; i++) if (now.leads?.[i] >= 0 && now.energy[i] > 0) leader.set(now.leads[i], i);
      const rows = new Map(Array.from(now.teams.house, (house, p) => [house, p]));
      const teams = new Map();
      for (let a = 0; a < now.ax.length; a++) {
        if (!now.toils[a] || now.aowner[a] < 0) continue;
        const [p, body] = [rows.get(now.aowner[a]), beasts[a]];
        if (p !== undefined && body && camera.sees(body.x, body.y)) teams.set(p, [...(teams.get(p) ?? []), a]);
      }
      for (const [p, all] of teams) this.show(view, p, all, leader.get(p));
    }
    this.things.forEach(([, { model, rows }]) => model.load(rows, camera));
  }

  /** What the animals of team p are about, led by i or by nobody. Two of them go before one plow or one sledge. */
  show(view, p, all, i) {
    const { now, land, beasts } = view;
    const put = (rows, x, y, heading, size = 1) => rows.add(x, land.at(x, y), y, SMALL * size, 1, 1, 1, heading);
    const at = (a) => [0, 1].map((k) => [beasts[a].x, beasts[a].y][k] + (beasts[a].apart?.[k] ?? 0));
    const aim = i === undefined ? -1 : now.aim[i];
    const [u, v] = i === undefined ? [0, 0] : view.where(i);
    const taught = all.filter((a) => now.taught[a] >= 0.99);
    // Two that lost each other don't pull together.
    const pull = taught.filter((a) => Math.hypot(at(a)[0] - at(taught[0])[0], at(a)[1] - at(taught[0])[1]) < 1.4);
    const [x, y] = [0, 1].map((k) => pull.reduce((sum, a) => sum + at(a)[k], 0) / pull.length);
    if (pull.length && aim === goal("Tend plants") && now.tick - now.teams.cuts[p] <= IN_THE_GROUND) {
      const way = pull.length > 1 ? Math.atan2(x - u, y - v) : beasts[pull[0]].heading;
      return put(this.rows.plow, x - YOKE * Math.sin(way), y - YOKE * Math.cos(way), way);
    }
    if (!pull.length || (now.toils[pull[0]] < DELIVERS && aim !== goal("Gather food"))) return;
    const { heading } = beasts[pull[0]];
    const [s, t] = [x - BEHIND * Math.sin(heading), y - BEHIND * Math.cos(heading)];
    put(this.rows.sledge, s, t, heading);
    if (now.teams.load[p] > 0.5) put(this.rows.sheaves, s, t, heading, 0.6 + 0.4 * Math.min(1, now.teams.load[p] / FULL));
  }

  draw(scene) {
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    const used = this.things.filter(([, { model }]) => model.copies);
    if (!used.length) return;
    program.use({ ...scene, snowy: 1, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    used.forEach(([, { model }]) => model.draw(scene));
  }
}
