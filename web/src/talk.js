// Talk: a bubble over whoever is telling somebody something, with a heart if they speak well of somebody, a cross if ill, and
// an exclamation mark if with fear, in the colour of that one's group.
// While one person is followed, everybody shows what they think of that one instead: the larger, the more, and in gold
// if it is their master or their helper.
// What they say changes how the listener feels about that one: see src/agent/regard.rs.

import { Model, Rows } from "./gl.js";
import { stature } from "./moves.js";
import { feels } from "./owners.js";
import { Solid, own, programs } from "./solids.js";
import { rgb } from "./theme.js";

const WIDE = 8;
const LASTS = 12; // ticks for which a word is seen; the engine looks every 8
const TURN = 24; // ticks after which the other one speaks
const NEAR = 46; // tiles of distance from which on nobody could read a bubble
const [AT_ONCE, ROOM] = [2, 5]; // bubbles that show, and tiles between two of them at least
const PALE = "#b9b2c9"; // about places, and nobody

const THINKS = ["#ff4f6d", "#4a4062", "#ff9a2e"]; // well, ill, with fear

const TIED = "#ffc928"; // the same from its master or its helper

const SHAPE = `
void main() {
  vec3 p = point;
  p.y += 0.06 * sin(time * 3.0 + spot.x + spot.z);
  settle(p, facing, visible(spot.w, 11.0));
}`;

const MARKS = [
  (s) => { for (const x of [0.35, 0.55, 0.75]) s.ball([x, 0.62, 0.3], [0.06, 0.06, 0.05], own(), { sides: 7, rows: 4 }); },
  (s) => {
    for (const x of [0.45, 0.65]) s.ball([x, 0.7, 0.28], [0.14, 0.13, 0.09], own(), { sides: 9, rows: 5 });
    s.rod([0.55, 0.67, 0.29], [0.55, 0.4, 0.29], [0.2, 0.01], own(), { sides: 8 });
  },
  (s) => { for (const k of [-1, 1]) s.rod([0.55 - 0.2 * k, 0.43, 0.3], [0.55 + 0.2 * k, 0.81, 0.3], [0.06, 0.06], own()); },
  (s) => {
    s.rod([0.55, 0.85, 0.3], [0.55, 0.57, 0.3], [0.09, 0.05], own());
    s.ball([0.55, 0.43, 0.3], [0.07, 0.07, 0.06], own(), { sides: 7, rows: 4 });
  },
  (s) => {
    s.rod([0.55, 0.4, 0.29], [0.55, 0.78, 0.29], [0.05, 0.05], own());
    s.rod([0.36, 0.76, 0.3], [0.74, 0.76, 0.3], [0.1, 0.1], own());
  },
]; // about places or nobody, well, ill, with fear, and a hammer for work to do

function bubble(mark) {
  const solid = new Solid();
  solid.ball([0.55, 0.62, 0], [0.62, 0.42, 0.3], "#fffdf6", { sides: 12, rows: 7 });
  solid.ball([0.12, 0.14, 0], [0.13, 0.11, 0.1], "#fffdf6", { sides: 8, rows: 5 });
  solid.ball([0.0, -0.04, 0], [0.07, 0.06, 0.06], "#fffdf6", { sides: 7, rows: 4 });
  mark(solid);
  return solid;
}

function alone(mark) {
  const solid = new Solid();
  mark(solid);
  return solid;
}

/** Whether one of the two is the other's helper. */
const tied = (now, i, j) => now.master[i] === now.uid[j] || now.master[j] === now.uid[i];

/** Whether i is the one of a pair who speaks now. */
export const speaks = (now, i) => now.talked_at !== undefined && now.energy[i] > 0 && now.tick - now.talked_at[i] <= LASTS && (Math.floor(now.tick / TURN) % 2 === 0) === now.uid[i] < now.talks_with[i];

export class Talk {
  constructor(gl) {
    this.programs = programs(gl, SHAPE);
    const kind = (solid) => ({ model: new Model(gl, solid, WIDE), rows: new Rows(WIDE) });
    this.said = MARKS.map((mark) => kind(bubble(mark)));
    this.felt = MARKS.slice(1).map((mark) => kind(alone(mark)));
    this.kinds = [...this.said, ...this.felt];
  }

  gather({ moves, camera, groups, engine, selected, lens, now, insides }) {
    for (const { rows } of this.kinds) rows.clear();
    now = lens ? { px: [] } : now; // a view says one thing at a time
    const thinks = selected >= 0 ? engine.ask("regarded", selected) : null;
    const near = now.talked_at && camera.now.far < NEAR;
    const over = ({ rows }, i, size, colour) => {
      const [x, y] = moves.place(i);
      if (!camera.sees(x, y)) return;
      const high = (moves.bodies[i].feet?.high ?? 0) + stature(now.age[i], now.size[i]) + 0.12;
      rows.add(x, high, y, size, ...rgb(colour).map((c) => c / 255), camera.now.turn);
    };
    for (let i = 0; i < now.px.length; i++) {
      const [how, much] = thinks ? feels(thinks[2 * i] ?? 0, thinks[2 * i + 1] ?? 0) : [-1, 0];
      if (how >= 0) over(this.felt[how], i, 0.4 + 0.5 * Math.min(1, much), tied(now, selected, i) ? TIED : THINKS[how]);
    }
    for (const i of !thinks && near ? this.heard({ now, moves, camera, open: [...insides.rooms.values()].some((room) => room.open > 0.5) }) : []) {
      const of = now.told_of[i] < 0 ? -1 : now.uid.indexOf(now.told_of[i]);
      over(this.said[now.told[i]], i, 0.24, of < 0 ? PALE : groups.of(now, of, -1));
    }
    for (const { model, rows } of this.kinds) model.load(rows, camera);
  }

  /** Those whose bubbles show: a few, each with room around it. First who spoke in the last picture too, then
   * whoever is nearest to the middle. */
  heard({ now, moves, camera, open }) {
    const all = [];
    for (let i = 0; i < now.px.length; i++) {
      if (!speaks(now, i) || (!open && (now.told_of[i] < 0 || now.told[i] < 2))) continue; // only what may come to something: ill words, fear and work; but all of it in a room that one looks into
      const [x, y] = moves.place(i);
      if (!camera.sees(x, y) || (open && !moves.bodies[i].in)) continue; // while a building is open only those in it are heard
      const first = this.shown?.has(now.uid[i]) ? 0 : 200;
      all.push({ i, x, y, rank: first + Math.hypot(x - camera.now.x, y - camera.now.y) });
    }
    const chosen = [];
    for (const one of all.sort((a, b) => a.rank - b.rank)) if (chosen.length < AT_ONCE && chosen.every(({ x, y }) => Math.hypot(x - one.x, y - one.y) > ROOM)) chosen.push(one);
    this.shown = new Set(chosen.map(({ i }) => now.uid[i]));
    return chosen.map(({ i }) => i);
  }

  draw(scene) {
    if (scene.shading || this.kinds.every(({ model }) => !model.copies)) return;
    this.programs.lit.use({ ...scene, snowy: 0 });
    for (const { model } of this.kinds) if (model.copies) model.draw(scene);
  }
}
