// The people: rounded bodies with eyes, feet and hands, in the colour of their family.

import { Model, Rows } from "./gl.js";
import { FRESH, SEA } from "./names.js";
import { stature } from "./moves.js";
import { FOOD } from "./food.js";
import { Solid, own, programs } from "./solids.js";
import { clamp, mix, rgb } from "./theme.js";

const WIDE = 24; // numbers for each of them
const FAR = 70; // tiles of distance from which the simple body will do
const HURT = [214, 60, 60];
const ASHES = [126, 124, 128];
const DROPPED = [0.02, 0.3]; // where the hands of the dead are
const FULL_HANDS = 1.5; // biomass, as in the engine
const FIST = 0.075;
const [, LEFT_FOOT, RIGHT_FOOT, LEFT_HAND, RIGHT_HAND, EYE, FOOD_HELD, TOOL, SPEAR, BOW, SHIELD] = Array(11).keys();

const SHAPE = `
layout(location = 6) in vec4 pose; // steps, lean, crouch, lying
layout(location = 7) in vec4 hands; // left: forward, up; right: forward, up
layout(location = 8) in vec4 held; // food: its colour and size. Below 0 a tool
layout(location = 9) in vec4 gear; // spear, bow, shield, and how far they are raised
void main() {
  vec3 p = point, n = facing;
  float side = p.x < 0.0 ? -1.0 : 1.0;
  float size = visible(spot.w, 8.0);
  float awake = 1.0 - pose.w;
  if (part == ${SPEAR}.0) {
    // Upright by the side, or levelled at somebody.
    p = gear.x > 0.0 ? p : vec3(0);
    float a = gear.w * 1.15, s = sin(a), c = cos(a);
    p.yz = vec2(p.y * c - p.z * s, p.z * c + p.y * s);
    n.yz = vec2(n.y * c - n.z * s, n.z * c + n.y * s);
    p += vec3(0.31, hands.w, hands.z + 0.12 * gear.w);
  }
  if (part == ${BOW}.0) {
    // On the back, or in the left hand.
    p = gear.y > 0.0 ? p : vec3(0);
    p = mix(vec3(p.x + 0.12 * p.y / 0.3, p.y * 0.9 + 0.5, -0.31 - p.z * 0.4), vec3(p.x - 0.26, p.y + 0.52, p.z + 0.46), gear.x > 0.0 || gear.z > 0.0 ? 0.0 : gear.w);
  }
  if (part == ${SHIELD}.0) {
    p = gear.z > 0.0 ? p * (0.75 + 0.25 * gear.z) : vec3(0);
    float a = mix(-1.35, -0.25, gear.w), s = sin(a), c = cos(a);
    p.xz = vec2(p.x * c + p.z * s, p.z * c - p.x * s);
    n.xz = vec2(n.x * c + n.z * s, n.z * c - n.x * s);
    p += vec3(mix(-0.36, -0.12, gear.w), mix(0.4, 0.46, gear.w), mix(0.08, 0.42, gear.w));
  }
  bool hand = part == ${LEFT_HAND}.0 || part == ${RIGHT_HAND}.0 || part == ${FOOD_HELD}.0 || part == ${TOOL}.0;
  if (part == ${FOOD_HELD}.0) p *= max(held.w, 0.0);
  if (part == ${TOOL}.0) p *= held.w < 0.0 ? 1.0 : 0.0;
  if (part == ${EYE}.0) p.y = mix(0.7, p.y, mix(0.12, 1.0, awake));
  if (part == ${LEFT_FOOT}.0 || part == ${RIGHT_FOOT}.0) {
    float round = (pose.x + (side > 0.0 ? 0.0 : 0.5)) * 6.2832;
    float walks = step(0.001, pose.x) * awake;
    p.z += 0.13 * sin(round) * walks;
    p.y += 0.07 * max(0.0, cos(round)) * walks;
  } else {
    if (hand) {
      vec2 reach = part == ${LEFT_HAND}.0 || part == ${FOOD_HELD}.0 ? hands.xy : hands.zw;
      p += vec3(side * -0.12 * smoothstep(0.1, 0.5, reach.x), reach.y, reach.x);
    }
    p.y -= pose.z * 0.22 * smoothstep(0.1, 0.9, p.y);
    float s = sin(pose.y), c = cos(pose.y);
    p.yz = vec2(p.y * c - p.z * s, p.z * c + p.y * s);
    n.yz = vec2(n.y * c - n.z * s, n.z * c + n.y * s);
  }
  // Asleep they lie on their backs.
  float s = sin(pose.w * 1.5), c = cos(pose.w * 1.5);
  p.yz = vec2(p.y * c + p.z * s, p.z * c - p.y * s + 0.5 * s);
  n.yz = vec2(n.y * c + n.z * s, n.z * c - n.y * s);
  p.y += 0.26 * pose.w;
  settle(p, n, size);
  if (part == ${FOOD_HELD}.0) tone = held.rgb;
}`;

const SKIN = own("#ffffff");
const LIMB = own("#c9c4cf");

/** All there is of someone far away. */
const trunk = (solid, detail) => solid.capsule(0.35, 0.71, [0.29, 0.29, 0.27], SKIN, detail);

/** A spear, a bow with its string, and a round shield in the colour of the family. */
function arms(solid) {
  solid.part(SPEAR).rod([0, -0.42, 0], [0, 0.72, 0], [0.022, 0.02], "#9b7047", { sides: 5, caps: false });
  solid.rod([0, 0.7, 0], [0, 0.92, 0], [0.05, 0], "#8d9197", { sides: 4 });
  solid.part(BOW);
  const bend = (k) => [0, 0.42 * Math.sin(k), 0.2 * Math.cos(k) - 0.08];
  for (let k = -3; k < 3; k++) solid.rod(bend(k * 0.45), bend((k + 1) * 0.45), [0.022, 0.022], "#7b583a", { sides: 4, caps: false });
  solid.rod(bend(-1.35), bend(1.35), [0.006, 0.006], "#f0e6d0", { sides: 3, caps: false });
  solid.part(SHIELD).rod([0, 0, 0], [0, 0, 0.03], [0.27, 0.25], own("#f1ece4"), { sides: 14 });
  solid.rod([0, 0, 0.005], [0, 0, 0.022], [0.295, 0.295], "#7b583a", { sides: 14 });
  return solid.ball([0, 0, 0.035], [0.075, 0.075, 0.045], "#b9b5ad", { sides: 7, rows: 4 });
}

function person() {
  const solid = trunk(new Solid(), { sides: 12, rows: 4 });
  for (const side of [-1, 1]) {
    const [foot, hand] = side < 0 ? [LEFT_FOOT, LEFT_HAND] : [RIGHT_FOOT, RIGHT_HAND];
    solid.part(foot).ball([side * 0.13, 0.05, 0.03], [0.09, 0.06, 0.13], LIMB, { sides: 6, rows: 3 });
    solid.part(hand).ball([side * 0.31, 0, 0], [FIST, FIST, FIST], LIMB, { sides: 6, rows: 4 });
    solid.part(EYE).ball([side * 0.11, 0.7, 0.225], [0.075, 0.09, 0.06], "#ffffff", { sides: 7, rows: 4 });
    solid.ball([side * 0.11, 0.7, 0.268], [0.042, 0.055, 0.03], "#14162c", { sides: 6, rows: 3 });
  }
  solid.part(FOOD_HELD).ball([-0.24, 0.12, 0.05], [0.16, 0.13, 0.16], "#ffffff", { sides: 6, rows: 4 });
  solid.part(TOOL).rod([0.31, -0.05, 0.02], [0.31, 0.24, 0.14], [0.055, 0], "#8d9197", { sides: 4 });
  arms(solid);
  return solid;
}

export class People {
  constructor(gl) {
    this.programs = programs(gl, SHAPE);
    this.near = new Model(gl, person(), WIDE);
    this.far = new Model(gl, trunk(new Solid(), { sides: 6, rows: 2 }), WIDE);
    this.rows = new Rows(WIDE);
  }

  gather(view) {
    const { now, moves } = view;
    this.rows.clear();
    for (let i = 0; i < now.px.length; i++) {
      if (now.energy[i] <= 0) continue;
      const body = moves.bodies[i];
      const [x, y] = moves.place(i);
      if (!view.camera.sees(x, y)) continue;
      const tall = stature(now.age[i], now.size[i]);
      const family = rgb(view.families.of(now, i, view.selected));
      const colour = mix(family, HURT, 0.6 * moves.shock(body)).map((c) => c / 255);
      const { lean, crouch, left, right } = body.pose;
      const spot = [x, this.feet(view, x, y, tall, now.carried[i]) + moves.flight(body), y, tall];
      const pose = [body.walks > 0.1 ? body.steps : 0, lean, crouch, body.lies];
      this.rows.add(...spot, ...colour, body.heading, ...pose, ...left, ...right, ...holds(now, i), ...gear(now, i, body));
    }
    for (const dead of view.past.fallen) this.lay(view, dead);
    this.model = view.camera.now.far > FAR ? this.far : this.near;
    this.model.load(this.rows);
  }

  /** The dead lie where they fell, without colour, and sink into the ground in the end. */
  lay({ now, land, camera, past }, { x, y, tall, colour, heading, killed, since }) {
    if (!camera.sees(x, y)) return;
    const left = 1 - (now.tick - since) / past.lies(killed);
    const sinks = 0.3 * clamp(1 - left * 4);
    const pale = mix(rgb(colour), ASHES, 0.75).map((c) => c / 255);
    const pose = [0, 0, 0, 1, ...DROPPED, ...DROPPED, 0, 0, 0, 0, 0, 0, 0, 0];
    this.rows.add(x, land.at(x, y) - sinks, y, tall, ...pale, heading, ...pose);
  }

  /** The height of someone's feet. Of a swimmer only the head is above the water. */
  feet({ land, now, works }, x, y, tall, carried) {
    const ground = land.at(x, y) + (works?.deck(land.tile(x, y)) ?? 0);
    if (carried) return ground + 0.24;
    const t = land.tile(x, y);
    const swims = land.kind[t] === SEA || (land.kind[t] === FRESH && now.wet[t]);
    return swims ? Math.max(ground, land.surface(x, y) - tall * 0.62) : ground;
  }

  draw(scene) {
    (scene.shading ? this.programs.shade : this.programs.lit).use(scene);
    this.model.draw();
  }
}

/** What someone carries to fight with. None of it exists before the engine tells of it. */
const gear = ({ spear, bow, shield }, i, body) => [spear?.[i] ?? 0, bow?.[i] ?? 0, shield?.[i] ?? 0, body.aims];

/** What is in someone's hands: food in its colour, or else a tool. */
function holds(now, i) {
  if (now.held_look[i] < 0) return [0, 0, 0, now.tool[i] > 0.1 ? -1 : 0];
  return [...FOOD[now.held_look[i]], 0.5 + 0.5 * Math.cbrt(now.held[i] / FULL_HANDS)];
}
