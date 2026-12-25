// Homes: a windbreak, then a hut whose walls and roof grow into those of a house. What is worn is seen
// to be missing. The roof lifts off for whoever looks closely, and the walls in front come down.

import { Doors } from "./doors.js";
import { DOOR, HALF, HOUSE, HUT, LAYER, LAYERS, STATE, kind } from "./house.js";
import { Solid, own } from "./solids.js";
import { rgb } from "./theme.js";

const RIDGE = 0.46; // height of the roof above the walls
const BARS = 5; // strips of thatch on each side of it
const LOG = "#9a7350";
const ROOFS = 0.55; // how much of the snow stays on them: one should see whose they are
const THATCH = [own("#ece2cf", 0.72), own("#e2d7c1", 0.72)]; // with the colour of the group
const HIDE = [own("#d9c4a4", 0.72), own("#c8b190", 0.72)]; // and on a shelter: darker than any ground
const BAR = 0.66; // height of a shelter

/** Turns a point of the front wall to side k of the home: front, right, back, left. */
const toSide = (k, [x, y, z]) => [[x, y, z], [z, y, -x], [-x, y, -z], [-z, y, x]][k];

/** A wall on one side, in layers of logs. */
function wall(solid, side, from, to) {
  for (let layer = 0; layer < LAYERS; layer++) {
    const ends = [from, to].map((x) => {
      const corner = Math.abs(x) === HALF ? Math.sign(x) * 0.05 : 0;
      return toSide(side, [x + corner, (layer + 0.5) * LAYER, HALF]);
    });
    solid.part(side * 10 + layer).rod(...ends, [0.078, 0.078], LOG, { sides: 6 });
  }
  return solid;
}

/** Part: the layer, plus 10 for each side. */
function walls() {
  const solid = wall(wall(new Solid(), 0, -HALF, -DOOR), 0, DOOR, HALF);
  return [1, 2, 3].reduce((all, side) => wall(all, side, -HALF, HALF), solid);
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

/** A shelter: strips laid over a bar between two poles, down to the ground behind and halfway down in
 * front, closed at both ends. Part: which strip. */
function windbreak() {
  const solid = new Solid().part(20);
  const [wide, front, back] = [0.72, 0.12, -0.6];
  const [eave, low] = [front + 0.42, BAR * 0.45];
  for (const x of [-wide, wide]) solid.rod([x, 0, front], [x, BAR + 0.1, front], [0.05, 0.04], LOG, { sides: 5 });
  solid.rod([-wide - 0.1, BAR, front], [wide + 0.1, BAR, front], [0.045, 0.045], LOG, { sides: 5 });
  for (const x of [-wide, wide]) {
    const end = [[x, 0, back], [x, 0, front], [x, BAR, front]];
    solid.face(x > 0 ? end.toReversed() : end, "#8a6748").face(x > 0 ? end : end.toReversed(), "#6f5440");
  }
  const strips = 6;
  for (let k = 0; k < strips; k++) {
    const [a, b] = [k, k + 0.94].map((n) => -wide - 0.06 + ((2 * wide + 0.12) * n) / strips);
    const at = (x, up, over) => [x, up * BAR + over, back - 0.05 + (front - back + 0.05) * up];
    solid.part((k * 5 + 2) % strips);
    solid.face([at(a, 0, 0.06), at(a, 1, 0.06), at(b, 1, 0.06), at(b, 0, 0.06)], HIDE[k % 2]);
    solid.face([at(b, 0, 0), at(b, 1, 0), at(a, 1, 0), at(a, 0, 0)], "#6f5440");
    const flap = (x, down, over) => [x, BAR + (low - BAR) * down + over, front + (eave - front) * down];
    solid.face([flap(a, 0, 0.06), flap(a, 1, 0.06), flap(b, 1, 0.06), flap(b, 0, 0.06)], HIDE[k % 2]);
    solid.face([flap(b, 0, 0), flap(b, 1, 0), flap(a, 1, 0), flap(a, 0, 0)], "#6f5440");
  }
  return solid;
}

const WALLS = `${STATE}
void main() {
  float side = floor(part / 10.0), layer = mod(part, 10.0);
  float layers = min(${LAYERS}.0, state.x), angle = side * 1.5708;
  vec2 out_ = spin(vec2(sin(angle), cos(angle)), dress.w);
  float before = smoothstep(0.0, 0.35, dot(out_, normalize(eye.xz - spot.xz)));
  float there = grown(layer, min(layers, mix(9.0, 1.0, state.z * before)));
  vec3 p = point;
  p.y = layer * ${LAYER} + (p.y - layer * ${LAYER}) * there;
  if (there == 0.0) p = vec3(0);
  stand(p, facing);
}`;

/** A roof that changes hands takes on the colour of the new group strip by strip. */
const ROOF = `${STATE}
layout(location = 7) in vec4 was; // the colour it had, and how many strips have the new one
void main() {
  vec3 p = point;
  float left = part >= 20.0 ? 1.0 : grown(part, 10.0 - state.y);
  p = mix(vec3(0, ${RIDGE}, p.z), p, left);
  p.y += state.x + 1.5 * state.z * state.z;
  stand(p, facing);
  if (part < 20.0 && part >= was.w) tone = paint.rgb * mix(vec3(1), was.rgb, paint.a);
  fade = smoothstep(0.35, 0.95, state.z);
}`;

const SCREEN = `${STATE}
void main() {
  vec3 p = point;
  float left = part >= 20.0 ? 1.0 : grown(part, 2.0 + state.x * 4.0);
  p = mix(vec3(p.x, ${BAR}, 0.12), p, left);
  p.y *= (0.7 + 0.15 * state.x) * (1.0 - 0.55 * state.z);
  stand(p, facing);
}`;

export class Homes {
  constructor(gl) {
    this.walls = kind(gl, walls(), WALLS);
    this.roofs = kind(gl, roof(), ROOF, true);
    this.screens = kind(gl, windbreak(), SCREEN);
    this.doors = new Doors(gl);
    this.kinds = [this.walls, this.roofs, this.screens, ...this.doors.kinds];
  }

  gather(view, dt) {
    const { now, land, past } = view;
    const { time } = view.moves;
    this.kinds.forEach(({ rows }) => rows.clear());
    now.house.forEach((t, h) => {
      const strength = now.strength[h];
      if (strength <= 0) return;
      const [x, y] = land.centre(t);
      if (!view.camera.sees(x, y)) return;
      const [is, was, strips] = past.colours(t, now, time);
      const [colour, old] = [is, was].map((name) => rgb(name).map((c) => c / 255));
      const place = [x, land.at(x, y), y, 1, ...colour, land.outlook(t)];
      const [open, tilt] = [view.openness(t), past.tremor(t, time)];
      if (strength < HUT) return this.screens.rows.add(...place, strength, 0, open, tilt, 0, 0, 0, 0);
      const layers = LAYERS * (0.6 + 0.4 * (strength - HUT));
      this.walls.rows.add(...place, layers, 0, open, tilt, 0, 0, 0, 0);
      this.doors.add(past.front(h, now, time, dt), place, layers, open, tilt, view.camera.distant);
      if (open > 0.97) return;
      this.roofs.rows.add(...place, layers * LAYER, 5 * (HOUSE - strength), open, tilt, ...old, strips);
    });
    this.kinds.forEach(({ model, rows }) => model.load(rows));
  }

  draw(scene) {
    for (const { programs: pair, model } of this.kinds) {
      if (!model.copies) continue;
      (scene.shading ? pair.shade : pair.lit).use({ ...scene, snowy: ROOFS });
      model.draw();
    }
  }
}
