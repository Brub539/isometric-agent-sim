// Hay: stacks where a family's animals stand, straw on a field that was cut, and bundles in people's arms.

import { Model, Rows } from "./gl.js";
import { COPY, STANDING, Solid, programs } from "./solids.js";
import { chance } from "./theme.js";
import { stature } from "./moves.js";

const SHOWS = 12; // energy in it from which on it shows, as the engine counts it
const STACK = 500; // what a tall stack holds
const MOST = 1.2; // as many times as much is the most that one holds. What is more stands beside it as another
const ONE = 3; // tiles within which all of it is one stack
const OVER = 0.9; // of its height: where somebody has the bundle that they carry
const [LOW, TALL] = [0.35, 0.85]; // sizes of the smallest and of a full one
const GROWS = 3; // how fast a stack is seen to grow
const ARMFUL = 90; // as in the engine: what a grown one carries
const LIES = 0.5; // seconds between two looks at where it lies
const NEARBY = 40; // tiles from the eye within which it is drawn
const [PALE, GOLD, GREEN, POLE] = ["#e3d08c", "#cdb467", "#a9a65c", "#6b4a2f"];

const stack = () =>
  new Solid()
    .ball([0, 0.1, 0], [0.42, 0.24, 0.42], GREEN, { sides: 10, rows: 3, to: 0.6 })
    .ball([0, 0.16, 0], [0.36, 0.46, 0.36], GOLD, { sides: 10, rows: 4, to: 0.5 })
    .ball([0, 0.36, 0], [0.24, 0.3, 0.24], PALE, { sides: 8, rows: 3, to: 0.5 })
    .rod([0, 0.5, 0], [0.01, 0.8, 0], [0.02, 0.015], POLE, { sides: 4 })
    .rod([0.2, 0.05, 0.28], [0.5, 0.03, 0.44], [0.018, 0.008], PALE, { sides: 3, caps: false })
    .rod([-0.3, 0.04, 0.2], [-0.52, 0.02, 0.4], [0.018, 0.008], PALE, { sides: 3, caps: false })
    .rod([0.1, 0.3, 0.3], [0.16, 0.1, 0.44], [0.014, 0.008], PALE, { sides: 3, caps: false });

/** Hay on tiles close to each other is drawn as one stack. It stands where it stood, or else beside the field rather than in
 * it, or where there is most. */
function heaped({ hay, beds }, land, room, last = []) {
  const all = [];
  for (let t = 0; t < hay.length; t++) if (hay[t] >= SHOWS) all.push(t);
  const stood = new Map(last.map((stack) => [stack.t, stack]));
  const rank = (t) => (stood.has(t) ? 2e6 : 0) + (beds.has(t) ? 0 : 1e6) + hay[t];
  const by = new Map(); // by the square of a few tiles in which it stands
  const square = (x, y) => (y >> 2) * land.width + (x >> 2);
  const stacks = [];
  for (const t of all.sort((a, b) => rank(b) - rank(a))) {
    const [x, y] = [t % land.width, (t / land.width) | 0];
    let near;
    for (let v = (y >> 2) - 1; !near && v <= (y >> 2) + 1; v++) for (let u = (x >> 2) - 1; !near && u <= (x >> 2) + 1; u++) near = by.get(v * land.width + u)?.find((stack) => Math.hypot(stack.x - x, stack.y - y) <= ONE && land.tops[stack.t] === land.tops[t] && stack.hay + hay[t] <= MOST * STACK);
    if (near) {
      near.hay += hay[t];
      continue;
    }
    const stack = { t, x, y, hay: hay[t], size: stood.get(t)?.size ?? LOW };
    stacks.push(stack);
    const k = square(x, y);
    if (by.has(k)) by.get(k).push(stack);
    else by.set(k, [stack]);
  }
  // Not in the way to a door.
  for (const stack of stacks) stack.at = room.behind(...land.centre(stack.t), 0.3);
  return stacks.filter(({ at }) => at);
}

export class Hay {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    this.model = new Model(gl, stack(), COPY);
    this.rows = new Rows(COPY);
  }

  gather(view, dt) {
    const { now, land, room, moves, camera, chores } = view;
    this.rows.clear();
    if (!now.hay || camera.distant) return this.model.load(this.rows, camera);
    if ((now.hay !== this.hay || room.version !== this.built) && (!this.hay || chores.turn("hay", LIES))) {
      Object.assign(this, { hay: now.hay, built: room.version });
      this.stacks = heaped(now, land, room, this.stacks);
      view.stacks = this.stacks;
    }
    this.stacks?.forEach((stack) => {
      const { t, hay } = stack;
      const size = LOW + (TALL - LOW) * Math.sqrt(Math.min(1, hay / (MOST * STACK)));
      stack.size += (size - stack.size) * (1 - Math.exp(-GROWS * dt));
      const [x, y] = stack.at;
      if (camera.sees(x, y)) this.rows.add(x, land.at(x, y), y, stack.size, 1, 1, 1, chance(t, 95) * 6);
    });
    now.bundle?.forEach((hay, i) => {
      if (hay < SHOWS || now.energy[i] <= 0 || now.below?.[i] >= 0) return;
      const [x, y] = moves.place(i);
      const high = moves.bodies[i].feet?.high ?? land.at(x, y);
      if (camera.sees(x, y)) this.rows.add(x, high + OVER * stature(now.age[i], now.size[i]), y, 0.16 + 0.14 * Math.min(1, hay / ARMFUL), 1, 1, 1, i);
    });
    this.model.load(this.rows, camera);
  }

  draw(scene) {
    if (!this.model.copies) return;
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, snowy: 1, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    this.model.draw(scene);
  }
}
