// Caverns: a dark mouth at the foot of a cliff. The rock over one lifts like the roof of a home, and
// whoever makes a home of it closes its mouth with a wall.

import { Model, Rows } from "./gl.js";
import { HOME, LAYERS, STATE, WALLS, wall } from "./homes.js";
import { Solid, own, programs } from "./solids.js";
import { chance, clamp } from "./theme.js";

const REACH = 1.2; // of the rock from the middle of its tile, in tiles
const HIGH = 1.02;
const MOUTH = [0.46, 0.6]; // half of its width, and its height
const SIDES = 20;
const ROWS = 7;
const STAYS = 2; // rows of the rock that are left when it is open
const GREEN = 4; // and from which on it is overgrown like the ground around it
const ROCK = "#a8a195";
const FULL = 3; // strength of a home that is as good as can be

/** A hollow hill of rock, open towards the front. Part 1 is what lifts. */
function shell() {
  const solid = new Solid();
  const at = (i, j) => {
    const [round, up] = [(((i % SIDES) + 0.5) / SIDES) * 2 * Math.PI, (j / ROWS) * (Math.PI / 2)];
    const rough = j === ROWS ? 1 : 0.93 + 0.14 * chance(i % SIDES, j + 7);
    const flat = Math.cos(up) ** 0.6 * REACH * rough;
    const [a, b, c] = [flat * Math.sin(round), Math.sin(up) ** 0.85 * HIGH * rough, flat * Math.cos(round)];
    const long = Math.hypot(a, b * 1.6, c);
    return [[a, b, c], [a / long, (b * 1.6) / long, c / long]];
  };
  for (let j = 0; j < ROWS; j++)
    for (let i = 0; i < SIDES; i++) {
      const [x, y, z] = [0, 1, 2].map((k) => (at(i, j)[0][k] + at(i + 1, j + 1)[0][k]) / 2);
      if (z > 0 && Math.abs(x) < MOUTH[0] && y < MOUTH[1]) continue;
      const colour = j < GREEN ? ROCK : own();
      solid.part(j < STAYS ? 0 : 1).weave(1, 1, (u, v) => at(i + u, j + 1 - v), colour);
    }
  return solid;
}

const SHELL = `${STATE}
void main() {
  vec3 p = point;
  p.y += part * 1.5 * state.z * state.z;
  stand(p, facing);
  fade = part * smoothstep(0.35, 0.95, state.z);
}`;

export class Caves {
  constructor(gl) {
    const kind = (solid, shape, fades) => ({
      programs: programs(gl, shape, { fades }),
      model: new Model(gl, solid, HOME),
      rows: new Rows(HOME),
    });
    this.rock = kind(shell(), SHELL, true);
    const door = 0.13;
    const front = wall(wall(new Solid(), 0, -MOUTH[0], -door), 0, door, MOUTH[0]);
    this.front = kind(front, WALLS);
  }

  /** `ground`: the Ground that the hill is a part of. */
  gather(view, dt, ground) {
    const { now, land } = view;
    const { rock, front } = this;
    rock.rows.clear();
    front.rows.clear();
    land.caves.forEach((t) => {
      const [x, y] = land.centre(t);
      const way = land.outlook(t);
      const cover = ground.colour(x - 2 * Math.sin(way), y - 2 * Math.cos(way));
      const place = [x, land.at(x, y), y, 1, ...cover, way];
      const open = view.openness(t);
      rock.rows.add(...place, 0, 0, open, 0);
      const h = now.home[t];
      if (h < 0) return;
      const layers = clamp(now.strength[h] / FULL) * LAYERS;
      front.rows.add(...place, layers, now.stone[h], open, view.tremor(t));
    });
    rock.model.load(rock.rows);
    front.model.load(front.rows);
  }

  draw(scene) {
    for (const { programs: pair, model } of [this.rock, this.front]) {
      if (!model.copies) continue;
      (scene.shading ? pair.shade : pair.lit).use({ ...scene, snowy: 1 });
      model.draw();
    }
  }
}
