// Homes: a windbreak, then a hut whose walls and roof grow into those of a house. What is worn is seen
// to be missing. The roof lifts off for whoever looks closely, and the walls in front come down.

import { Model, Rows } from "./gl.js";
import { Solid, own, programs } from "./solids.js";
import { rgb } from "./theme.js";

export const HOME = 12; // numbers for each home
export const HUT = 2; // strength from which there are walls and a roof
const HOUSE = 3;
export const LAYERS = 4; // of logs or stones in a full wall
const LAYER = 0.145; // height of one, in tiles
export const HALF = 0.62; // of the width of a home, in tiles
const DOOR = 0.2; // and of its door
const RIDGE = 0.46; // height of the roof above the walls
const BARS = 5; // strips of thatch on each side of it
const LOG = "#9a7350";
const STONES = ["#aeaba4", "#c0bcb3", "#a29f9a"];
const THATCH = [own("#e2c68e", 0.6), own("#dabd86", 0.6)]; // with the colour of the family

/** Turns a point of the front wall to side k of the home: front, right, back, left. */
const toSide = (k, [x, y, z]) => [[x, y, z], [z, y, -x], [-x, y, -z], [-z, y, x]][k];

/** A wall on one side, in layers of logs and of stones: the shader shows one or the other. */
export function wall(solid, side, from, to) {
  for (let layer = 0; layer < LAYERS; layer++) {
    const ends = [from, to].map((x) => {
      const corner = Math.abs(x) === HALF ? Math.sign(x) * 0.05 : 0;
      return toSide(side, [x + corner, (layer + 0.5) * LAYER, HALF]);
    });
    solid.part(side * 10 + layer).rod(...ends, [0.078, 0.078], LOG, { sides: 6 });
    solid.part(100 + side * 10 + layer);
    stones(solid, side, layer, [from, to]);
  }
  return solid;
}

/** Part: the layer, plus 10 for each side, plus 100 for stone. */
function walls() {
  const solid = wall(wall(new Solid(), 0, -HALF, -DOOR), 0, DOOR, HALF);
  return [1, 2, 3].reduce((all, side) => wall(all, side, -HALF, HALF), solid);
}

/** One layer of a wall of stone, two or three to a side, never joint over joint. */
function stones(solid, side, layer, [from, to]) {
  const cut = from + (to - from) * (layer % 2 ? 0.36 : 0.6);
  [[from, cut], [cut, to]].forEach(([a, b], k) => {
    const [low, high] = [layer * LAYER, (layer + 1) * LAYER - 0.012];
    const deep = 0.09 + 0.015 * ((layer + k) % 2);
    const p = [toSide(side, [a + 0.006, low, HALF - deep]), toSide(side, [b - 0.006, high, HALF + deep])];
    const corner = (pick) => [0, 1, 2].map((n) => pick(p[0][n], p[1][n]));
    solid.box(corner(Math.min), corner(Math.max), STONES[(layer + side + k) % 3]);
  });
}

/** Part: which of the strips of thatch it is, in the order in which they go; 20 for what stays. */
function roof() {
  const solid = new Solid();
  const [eave, long] = [HALF + 0.17, HALF + 0.12];
  const drop = (RIDGE * (eave - HALF)) / HALF;
  for (const side of [-1, 1])
    for (let k = 0; k < BARS; k++) {
      const [z0, z1] = [k, k + 1].map((n) => -long + (2 * long * n) / BARS);
      solid.part(((k * 2 + (side > 0 ? 1 : 0)) * 7) % 10);
      const low = (y, z) => [side * eave, -drop + y, z];
      const top = (y, z) => [0, RIDGE + y, z];
      const thick = 0.08;
      const faces = [
        [low(thick, z0), low(thick, z1), top(thick, z1), top(thick, z0)],
        [low(0, z1), low(0, z0), top(0, z0), top(0, z1)],
        [low(0, z0), low(0, z1), low(thick, z1), low(thick, z0)],
        [low(0, z1), top(0, z1), top(thick, z1), low(thick, z1)],
        [top(0, z0), low(0, z0), low(thick, z0), top(thick, z0)],
      ];
      for (const face of faces) solid.face(side > 0 ? face.toReversed() : face, THATCH[k % 2]);
    }
  solid.part(20).rod([0, RIDGE + 0.05, -long - 0.03], [0, RIDGE + 0.05, long + 0.03], [0.05, 0.05], LOG);
  for (const z of [-HALF, HALF]) {
    const gable = [[-HALF, 0, z], [HALF, 0, z], [0, RIDGE, z]];
    solid.face(z > 0 ? gable : gable.toReversed(), "#8a6748");
  }
  return solid;
}

/** Strips that lean on a bar between two poles. Part: which strip. */
function windbreak() {
  const solid = new Solid().part(20);
  for (const x of [-0.5, 0.5]) solid.rod([x, 0, 0.12], [x, 0.66, 0.12], [0.035, 0.03], LOG, { sides: 5 });
  solid.rod([-0.6, 0.63, 0.12], [0.6, 0.63, 0.12], [0.032, 0.032], LOG, { sides: 5 });
  for (let k = 0; k < 6; k++) {
    const [a, b] = [-0.57 + 0.19 * k, -0.57 + 0.19 * (k + 1) - 0.015];
    const at = (x, up, over) => [x, up * 0.66 + over, -0.52 + 0.66 * up];
    solid.part((k * 5 + 2) % 6);
    solid.face([at(a, 0, 0.05), at(a, 1, 0.05), at(b, 1, 0.05), at(b, 0, 0.05)], THATCH[k % 2]);
    solid.face([at(b, 0, 0), at(b, 1, 0), at(a, 1, 0), at(a, 0, 0)], own("#cdb78f", 0.5));
  }
  return solid;
}

/** What all three have in common: strength, share of stone, how far open and how far tilted. */
export const STATE = `
layout(location = 6) in vec4 state;
float grown(float index, float have) { return clamp(have - index, 0.0, 1.0); }
void stand(vec3 p, vec3 n) {
  float size = visible(spot.w, 9.0);
  p.x += p.y * state.w;
  settle(p, n, size);
}
`;

export const WALLS = `${STATE}
void main() {
  bool stone = part >= 100.0;
  float side = floor(mod(part, 100.0) / 10.0), layer = mod(part, 10.0);
  float layers = min(${LAYERS}.0, state.x), angle = side * 1.5708;
  vec2 out_ = spin(vec2(sin(angle), cos(angle)), dress.w);
  float before = smoothstep(0.0, 0.35, dot(out_, normalize(eye.xz - spot.xz)));
  float there = grown(layer, min(layers, mix(9.0, 1.0, state.z * before)));
  if (stone != (layer + 0.5 < state.y * layers)) there = 0.0;
  vec3 p = point;
  p.y = layer * ${LAYER} + (p.y - layer * ${LAYER}) * there;
  if (there == 0.0) p = vec3(0);
  stand(p, facing);
}`;

const ROOF = `${STATE}
void main() {
  vec3 p = point;
  float left = part >= 20.0 ? 1.0 : grown(part, 10.0 - state.y);
  p = mix(vec3(0, ${RIDGE}, p.z), p, left);
  p.y += state.x + 1.5 * state.z * state.z;
  stand(p, facing);
  fade = smoothstep(0.35, 0.95, state.z);
}`;

const SCREEN = `${STATE}
void main() {
  vec3 p = point;
  float left = part >= 20.0 ? 1.0 : grown(part, 1.0 + state.x * 2.6);
  p = mix(vec3(p.x, 0.63, 0.12), p, left);
  p.y *= (0.62 + 0.19 * state.x) * (1.0 - 0.55 * state.z);
  stand(p, facing);
}`;

export class Homes {
  constructor(gl) {
    const kind = (solid, shape, fades) => ({
      programs: programs(gl, shape, { fades }),
      model: new Model(gl, solid, HOME),
      rows: new Rows(HOME),
    });
    this.walls = kind(walls(), WALLS);
    this.roofs = kind(roof(), ROOF, true);
    this.screens = kind(windbreak(), SCREEN);
    this.kinds = [this.walls, this.roofs, this.screens];
  }

  gather(view) {
    const { now, land } = view;
    this.kinds.forEach(({ rows }) => rows.clear());
    now.house.forEach((t, h) => {
      const strength = now.strength[h];
      if (strength <= 0 || land.cave[t]) return; // a cavern has walls of its own
      const [x, y] = land.centre(t);
      const colour = rgb(view.families.colour(now, now.family[h])).map((c) => c / 255);
      const place = [x, land.at(x, y), y, 1, ...colour, land.outlook(t)];
      const [open, tilt] = [view.openness(t), view.tremor(t)];
      if (strength < HUT) return this.screens.rows.add(...place, strength, 0, open, tilt);
      const layers = LAYERS * (0.6 + 0.4 * (strength - HUT));
      this.walls.rows.add(...place, layers, now.stone[h], open, tilt);
      if (open > 0.97) return;
      this.roofs.rows.add(...place, layers * LAYER, 5 * (HOUSE - strength), open, tilt);
    });
    this.kinds.forEach(({ model, rows }) => model.load(rows));
  }

  draw(scene) {
    for (const { programs: pair, model } of this.kinds) {
      if (!model.copies) continue;
      (scene.shading ? pair.shade : pair.lit).use({ ...scene, snowy: 1 });
      model.draw();
    }
  }
}
