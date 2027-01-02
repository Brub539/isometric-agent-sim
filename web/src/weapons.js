// Weapons that nobody holds: arrows in the air, those that stuck where they came down, and what was
// laid down or lies where its owner fell. Also the shapes of them all, which people.js holds up.

import { Model, Rows } from "./gl.js";
import { GROWN } from "./measures.js";
import { DAY, EVENTS } from "./names.js";
import { Solid, own, programs } from "./solids.js";
import { chance, rgb } from "./theme.js";

const WIDE = 12;
const BEAST = -2; // whom an arrow was meant for is this, less the row of the animal
const FLIES = 11; // tiles that an arrow covers in a second on the page
const RISES = 0.07; // of its way: how high it flies above a straight line
const CHEST = 0.42; // tiles above the feet, where it leaves and arrives
const LYING = 0.16; // the same of the dead
const STICKS = 4; // seconds that it stays in whoever it hit
const STANDS = DAY / 6; // ticks that a miss stands in the ground
const MOST = 30; // of those
const NOTICED = 14; // tiles across the screen from which on it shows what lies about
const SCRAP = 0.35; // soundness below which nobody would take it up
const LONG = 0.42; // of an arrow, in tiles
const [ACROSS, FLAT, STUCK] = [Math.PI / 2, 1.45, 2.3]; // angles from upright

export function spear(solid) {
  solid.rod([0, -0.42, 0], [0, 0.72, 0], [0.022, 0.02], "#9b7047", { sides: 5, caps: false });
  return solid.rod([0, 0.7, 0], [0, 0.92, 0], [0.05, 0], "#8d9197", { sides: 4 });
}

/** With its string. */
export function bow(solid) {
  const bend = (k) => [0, 0.42 * Math.sin(k), 0.2 * Math.cos(k) - 0.08];
  for (let k = -3; k < 3; k++) solid.rod(bend(k * 0.45), bend((k + 1) * 0.45), [0.022, 0.022], "#7b583a", { sides: 4, caps: false });
  return solid.rod(bend(-1.35), bend(1.35), [0.006, 0.006], "#f0e6d0", { sides: 3, caps: false });
}

/** Round, in the colour of the group. */
export function shield(solid) {
  solid.rod([0, 0, 0], [0, 0, 0.03], [0.27, 0.25], own("#f1ece4"), { sides: 14 });
  solid.rod([0, 0, 0.005], [0, 0, 0.022], [0.295, 0.295], "#7b583a", { sides: 14 });
  return solid.ball([0, 0, 0.035], [0.075, 0.075, 0.045], "#b9b5ad", { sides: 7, rows: 4 });
}

/** Its point is at 0, and its feathers have the colour of the group that shot it. */
function arrow() {
  const solid = new Solid().rod([0, -1, 0], [0, -0.14, 0], [0.028, 0.028], "#8a6844", { sides: 4, caps: false });
  solid.rod([0, -0.16, 0], [0, 0, 0], [0.06, 0], "#6d7178", { sides: 4 });
  for (const [x, z] of [[1, 0], [0, 1]]) {
    const leaf = [[-0.09 * x, -1.02, -0.09 * z], [0.09 * x, -1.02, 0.09 * z], [0.07 * x, -0.72, 0.07 * z], [-0.07 * x, -0.72, -0.07 * z]];
    solid.face(leaf, own()).face(leaf.toReversed(), own());
  }
  return solid;
}

/** Leans over by an angle from upright towards its heading. The least size is in pixels. */
const LEANS = `
layout(location = 6) in vec4 lies; // angle, least size
void main() {
  float s = sin(lies.x), c = cos(lies.x);
  vec3 p = vec3(point.x, point.y * c - point.z * s, point.z * c + point.y * s);
  vec3 n = vec3(facing.x, facing.y * c - facing.z * s, facing.z * c + facing.y * s);
  settle(p, n, visible(spot.w, lies.y));
}`;

/** Where a person or a beast is that somebody shot at or was struck by. `whom`: BEAST less its row. */
export function aimed(now, body, whom, otherwise) {
  const row = BEAST - whom;
  if (body) return [body.x, body.y];
  return now.afood[row] > 0 ? [now.ax[row], now.ay[row]] : otherwise;
}

/** Arrows on their way and where they came down, after the engine has told how each shot ended. */
export class Arrows {
  constructor(land) {
    Object.assign(this, { land, flying: [], standing: [] });
  }

  /** Notes the shots among what happened. `rows` finds the row of a uid. */
  mark(events, view, rows) {
    const { now, moves, groups } = view;
    const body = (uid) => (now.energy[rows.get(uid)] > 0 ? moves.body(now, rows.get(uid)) : null);
    for (const [kind, who, whom, t] of events) {
      const name = EVENTS[kind];
      const archer = body(who);
      const shot = name === "missed" || name === "pierced" || (name === "blocked" && now.drawn?.[rows.get(who)]);
      if (!shot || !archer) continue;
      const met = body(whom);
      const [x, y] = aimed(now, met, whom, this.land.centre(t));
      const colour = rgb(groups.of(now, rows.get(who), -1)).map((c) => c / 255);
      const [dx, dy] = [x - archer.x, y - archer.y];
      // A miss passes by and comes down behind, a little to one side.
      const [over, side] = [1.15 + 0.2 * chance(now.tick, who), 0.3 * (chance(now.tick, who + 1) - 0.5)];
      const to = name === "missed" ? [archer.x + dx * over - dy * side, archer.y + dy * over + dx * side, 0.02] : [x, y, CHEST + 0.16 * (chance(now.tick, who + 2) - 0.5)];
      const far = Math.hypot(to[0] - archer.x, to[1] - archer.y);
      if (far < 0.05) continue;
      const from = [archer.x, archer.y, CHEST];
      const heights = [from, to].map((p) => this.land.at(p[0], p[1]) + p[2]);
      this.flying.push({ name, from, to, heights, colour, far, met, whom, born: moves.time, since: now.tick, lasts: far / FLIES });
    }
  }

  /** One frame on. An arrow stays in whoever it hit, and one that missed in the ground. */
  step({ now, moves }) {
    const { time } = moves;
    Object.assign(this, { now, moves });
    this.flying = this.flying.filter((a) => {
      const age = time - a.born - a.lasts;
      if (age < 0) return true;
      if (a.name === "pierced" && a.met && !a.felt) a.met.reels = time;
      a.felt = true;
      if (a.name === "missed") this.standing.push(a);
      return a.name === "pierced" && age < STICKS;
    });
    this.standing = this.standing.filter((a) => now.tick - a.since < STANDS).slice(-MOST);
  }

  /** Where each one is, by its point: x, height, y, heading, angle from upright, and its colour. */
  *all(time) {
    for (const a of [...this.flying, ...this.standing]) {
      const part = Math.min(1, (time - a.born) / a.lasts);
      const heading = Math.atan2(a.to[0] - a.from[0], a.to[1] - a.from[1]);
      const rise = 4 * RISES * a.far;
      const slope = (a.heights[1] - a.heights[0] + rise * (1 - 2 * part)) / a.far;
      let [x, y] = [0, 1].map((k) => a.from[k] + (a.to[k] - a.from[k]) * part);
      let high = a.heights[0] + (a.heights[1] - a.heights[0]) * part + rise * part * (1 - part);
      if (part === 1 && a.name === "pierced") {
        [x, y] = aimed(this.now, a.met, a.whom, [x, y]);
        high = this.land.at(x, y) + (a.met && !this.moves.bodies.includes(a.met) ? LYING : a.to[2]);
      }
      const stands = part === 1 && a.name === "missed";
      yield { x, high, y, heading, lean: stands ? STUCK : ACROSS - Math.atan(slope), colour: a.colour };
    }
  }
}

export class Weapons {
  constructor(gl) {
    this.programs = programs(gl, LEANS);
    const shapes = [spear(new Solid()), bow(new Solid()), shield(new Solid()), arrow()];
    this.kinds = shapes.map((solid) => ({ model: new Model(gl, solid, WIDE), rows: new Rows(WIDE) }));
  }

  gather(view) {
    const { now, camera, moves, arrows } = view;
    this.kinds.forEach(({ rows }) => rows.clear());
    const near = camera.spans < NOTICED;
    for (const { x, high, y, heading, lean, colour } of arrows.all(moves.time))
      if (near && camera.sees(x, y)) this.kinds[3].rows.add(x, high, y, LONG, ...colour, heading, lean, 11, 0, 0);
    if (now.arms && near) now.arms.tile.forEach((t, k) => view.past.fell.has(t) && this.lay(view, t, k));
    this.kinds.forEach(({ model, rows }) => model.load(rows, camera));
  }

  /** Of all that lies on a tile only the best piece shows, and no scraps: the ground stays calm. */
  lay({ now: { arms }, land, room, camera, layout }, t, k) {
    const sound = [arms.spear[k], arms.bow[k], arms.shield[k]];
    const kind = sound.indexOf(Math.max(...sound));
    const [cx, cy] = land.centre(t);
    if (sound[kind] < SCRAP || !camera.sees(cx, cy)) return;
    const [x, y] = room.clear(...[cx, cy].map((c, side) => c + 0.6 * (chance(t, 40 + side) - 0.5)), 0.12);
    const lean = kind === 2 ? -FLAT : FLAT;
    const place = [x, land.at(x, y) + layout.deck(t) + 0.04, y, GROWN * (0.6 + 0.4 * sound[kind])];
    this.kinds[kind].rows.add(...place, 0.85, 0.82, 0.76, chance(t, 50) * 6.28, lean, 0, 0, 0);
  }

  draw(scene) {
    if (!this.kinds.some(({ model }) => model.copies)) return;
    (scene.shading ? this.programs.shade : this.programs.lit).use({ ...scene, snowy: 0 });
    for (const { model } of this.kinds) if (model.copies) model.draw(scene);
  }
}
