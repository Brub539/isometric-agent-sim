// The front of a home: a door of boards that swings, is beaten in and is barred with planks, the
// firewood beside it, and the food that hangs under the eaves. All of it is there in the world: a
// board, a log or a bundle stands for so much of what the engine counts.

import { DOOR, HALF, STATE, kind } from "./house.js";
import { FOOD } from "./food.js";
import { Solid, own } from "./solids.js";

const BOARDS = 4;
const LEAF = 0.57; // height of the leaf
const PLANKS = 3; // across a door that is barred as well as it can be
const LOGS = 10; // beside a home, one for each load of wood
const BUNDLES = 8; // of food under the eaves
const BUNDLE = 1.25; // biomass in each
const WIDE_OPEN = 1.9; // radians
const [FRAME, BOARD, PLANK] = [0, 10, 20];

/** Part: 0 for the frame, 10 and more for a board of the leaf, 20 and more for a plank across. */
function door() {
  const solid = new Solid().part(FRAME);
  for (const side of [-1, 1]) {
    const x = side * (DOOR + 0.03);
    solid.box([x - 0.035, 0, HALF - 0.1], [x + 0.035, LEAF + 0.05, HALF + 0.1], "#7b583a");
  }
  solid.box([-DOOR - 0.1, LEAF, HALF - 0.09], [DOOR + 0.1, LEAF + 0.07, HALF + 0.11], "#7b583a");
  const wide = (2 * DOOR) / BOARDS;
  for (let k = 0; k < BOARDS; k++) {
    const [x, up] = [-DOOR + wide * k, LEAF - 0.02 - 0.015 * (k % 2)];
    solid.part(BOARD + k).box([x + 0.006, 0.02, HALF - 0.025], [x + wide - 0.006, up, HALF + 0.025], k % 2 ? "#c39a69" : "#b88d5c");
  }
  for (let k = 0; k < PLANKS; k++) {
    const [y, lean] = [[0.3, 0.05], [0.13, -0.05], [0.46, -0.03]][k];
    const at = (x, dy, z) => [x, y + dy + lean * Math.sign(x), z];
    const [l, r, z0, z1] = [-DOOR - 0.13, DOOR + 0.13, HALF + 0.09, HALF + 0.135];
    solid.part(PLANK + k);
    solid.face([at(l, 0, z1), at(r, 0, z1), at(r, 0.085, z1), at(l, 0.085, z1)], "#dfbd8b");
    solid.face([at(l, 0.085, z1), at(r, 0.085, z1), at(r, 0.085, z0), at(l, 0.085, z0)], "#ead0a4");
    solid.face([at(l, 0, z0), at(r, 0, z0), at(r, 0, z1), at(l, 0, z1)], "#b08a5a");
  }
  return solid;
}

/** Logs in a heap under the front eaves, beside the door, with their ends to whoever comes. Part: in which order they are laid. */
function woodpile() {
  const solid = new Solid();
  const rows = [0, 4, 7, 9]; // four logs below, and one less in each row above
  for (let k = 0; k < LOGS; k++) {
    const row = rows.findLastIndex((first) => k >= first);
    const [x, y] = [-0.38 - 0.084 * (k - rows[row] + row / 2), 0.042 + 0.072 * row];
    const z = HALF + 0.17 + 0.012 * ((k * 7) % 3);
    solid.part(k).rod([x, y, z - 0.24], [x, y, z], [0.042, 0.042], k % 3 ? "#a47c52" : "#b88f62", { sides: 7 });
  }
  return solid;
}

/** Strings of food under both eaves, the ones near the door first. */
function bundles() {
  const solid = new Solid();
  for (let k = 0; k < BUNDLES; k++) {
    const [side, z] = [k % 2 ? 1 : -1, 0.48 - 0.32 * (k >> 1)];
    const x = side * (HALF + 0.13);
    solid.part(k).rod([x, -0.16, z], [x, -0.04, z], [0.008, 0.008], "#7b583a", { sides: 3, caps: false });
    for (const [dy, dz, r] of [[-0.15, 0.05, 0.07], [-0.17, -0.05, 0.07], [-0.26, 0, 0.08]])
      solid.ball([x, dy, z + dz], [r, r, r], own(), { sides: 5, rows: 3 });
  }
  return solid;
}

/** The leaf turns on its left edge. Whatever is in front comes down with the front wall. */
const DOORS = `${STATE}
layout(location = 7) in vec4 front; // boards left, how far open, planks across, a jolt
void main() {
  vec3 p = point, n = facing;
  float before = smoothstep(0.0, 0.35, dot(vec2(sin(dress.w), cos(dress.w)), normalize(eye.xz - spot.xz)));
  float there = 1.0;
  if (part >= ${PLANK}.0) there = grown(part - ${PLANK}.0, front.z);
  else if (part >= ${BOARD}.0) {
    float k = part - ${BOARD}.0;
    there = step(0.02, grown(mod(k * 3.0 + 1.0, ${BOARDS}.0), front.x));
    vec2 hinge = vec2(${-DOOR}, ${HALF});
    float turn = -front.y + front.w * (0.5 + 0.3 * k);
    p.xz = hinge + spin(p.xz - hinge, turn);
    n.xz = spin(n.xz, turn);
  }
  p *= step(0.001, there);
  p.y *= state.x * (1.0 - 0.75 * state.z * before);
  p.z -= state.y;
  stand(p, n);
}`;

const HEAP = `${STATE}
void main() {
  vec3 p = point * step(0.5, state.x - part);
  p.z -= state.y;
  stand(p, facing);
}`;

const HUNG = `${STATE}
layout(location = 7) in vec4 inward; // how much nearer to the middle the eaves are
void main() {
  float left = clamp(state.y - part, 0.0, 1.0);
  vec3 p = point;
  p.y *= 0.5 + 0.5 * left;
  p.y += state.x;
  p.x -= sign(p.x) * inward.x;
  p *= step(0.05, left);
  stand(p, facing);
  fade = smoothstep(0.35, 0.95, state.z);
}`;

export class Doors {
  constructor(gl) {
    this.leaves = kind(gl, door(), DOORS);
    this.wood = kind(gl, woodpile(), HEAP);
    this.food = kind(gl, bundles(), HUNG, true);
    this.kinds = [this.leaves, this.wood, this.food];
  }

  /** One home: `place` is its spot and dress, `plan` how it is drawn out, `eaves` how high they are, `door` how high the door is, and `inward` how much nearer to the middle all is than in a house. */
  add(home, place, plan, { eaves, door, inward }, open, tilt, distant) {
    const { sound, opens, planks, jolt, wood, food, look } = home;
    const swing = opens * WIDE_OPEN;
    this.leaves.rows.add(...place, door, inward, open, tilt, sound * BOARDS, swing, planks * PLANKS, jolt, ...plan);
    if (distant) return;
    if (wood >= 0.5) this.wood.rows.add(...place, Math.min(LOGS, wood), inward, open, tilt, 0, 0, 0, 0, ...plan);
    if (food < BUNDLE * 0.05 || open > 0.97) return;
    const hung = [...place.slice(0, 4), ...FOOD[look], place[7]];
    this.food.rows.add(...hung, eaves, Math.min(BUNDLES, food / BUNDLE), open, tilt, inward, 0, 0, 0, ...plan);
  }
}
