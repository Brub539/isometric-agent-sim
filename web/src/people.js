// The people: rounded bodies with eyes, feet and hands, in the colour of their group.

import { tread } from "./tread.js";
import { Model, Rows } from "./gl.js";
import { FRESH, SEA } from "./names.js";
import { stature } from "./moves.js";
import { FOOD } from "./food.js";
import { Solid, own, programs } from "./solids.js";
import { clamp, mix, rgb } from "./theme.js";
import { bow, shield, spear } from "./weapons.js";

const WIDE = 28; // numbers for each of them
const FAR = 70; // tiles of distance from which the simple body will do
const HURT = [214, 60, 60];
const WET = { dark: 0.2, blue: [0, 8, 44] }; // darker and a little blue, but still in the colour of their group
const ASHES = [126, 124, 128];
const DROPPED = [0.02, 0.3]; // where the hands of the dead are
const FULL_HANDS = 1.5; // biomass, as in the engine
const FIST = 0.075;
const [, LEFT_FOOT, RIGHT_FOOT, LEFT_HAND, RIGHT_HAND, EYE, FOOD_HELD, TOOL, SPEAR, BOW, SHIELD, BUCKET, WATER, TIMBER, ROCK, SHOOT] = Array(16).keys();

const soak = (colour, wet) => colour.map((c, k) => c * (1 - WET.dark * wet) + WET.blue[k] * wet);

const SHAPE = `
layout(location = 6) in vec4 pose; // steps, lean, crouch, lying
layout(location = 7) in vec4 hands; // left: forward, up; right: forward, up
layout(location = 8) in vec4 held; // food: its colour and size. Below 0 a tool
layout(location = 9) in vec4 gear; // spear, bow, shield, and how far they are raised
layout(location = 10) in vec4 load; // a bucket, how full it is, and how much of a load of wood and of stone, or -1 with a young tree
void main() {
  vec3 p = point, n = facing;
  float side = p.x < 0.0 ? -1.0 : 1.0;
  float size = visible(spot.w, 9.0);
  float awake = 1.0 - pose.w;
  if (part == ${SPEAR}.0) {
    // Slung across the back, so that a crowd isn't a thicket of spears; levelled at somebody; or beside whoever sleeps.
    p = gear.x > 0.0 ? p : vec3(0);
    float up = max(smoothstep(0.0, 0.5, gear.w), pose.w), a = gear.w * 1.15, s = sin(a), c = cos(a);
    vec3 q = vec3(p.x, p.y * c - p.z * s, p.z * c + p.y * s) + vec3(0.31, hands.w, hands.z + 0.12 * gear.w);
    vec3 m = vec3(n.x, n.y * c - n.z * s, n.z * c + n.y * s);
    vec2 slant = vec2(0.82, 0.57);
    p.y -= 0.25;
    p = mix(vec3(p.x * slant.y + p.y * slant.x, p.y * slant.y - p.x * slant.x + 0.47, p.z - 0.33), q, up);
    n = mix(vec3(n.x * slant.y + n.y * slant.x, n.y * slant.y - n.x * slant.x, n.z), m, up);
  }
  if (part == ${BOW}.0) {
    // On the back, or in the left hand.
    p = gear.y > 0.0 ? p : vec3(0);
    p = mix(vec3(p.x + 0.12 * p.y / 0.3, p.y * 0.9 + 0.5, -0.31 - p.z * 0.4), vec3(p.x - 0.2, p.y + 0.52, p.z + 0.62), gear.x > 0.0 || gear.z > 0.0 ? 0.0 : gear.w);
  }
  if (part == ${SHIELD}.0) {
    p = gear.z > 0.0 ? p * (0.75 + 0.25 * gear.z) : vec3(0);
    float a = mix(-1.35, -0.25, gear.w), s = sin(a), c = cos(a);
    p.xz = vec2(p.x * c + p.z * s, p.z * c - p.x * s);
    n.xz = vec2(n.x * c + n.z * s, n.z * c - n.x * s);
    p += vec3(mix(-0.36, -0.12, gear.w), mix(0.4, 0.46, gear.w), mix(0.08, 0.42, gear.w));
  }
  if (part == ${BUCKET}.0 || part == ${WATER}.0) {
    // It hangs from the right hand, and tips over when water is poured.
    p *= load.x > 0.0 ? 1.0 : 0.0;
    if (part == ${WATER}.0) p = load.y > 0.02 ? vec3(p.x * (0.8 + 0.2 * load.y), mix(-0.2, -0.05, load.y), p.z * (0.8 + 0.2 * load.y)) : vec3(0);
    float a = max(0.0, hands.w - 0.44) * step(0.45, hands.z) * 9.0, s = sin(a), c = cos(a);
    p.yz = vec2(p.y * c - p.z * s, p.z * c + p.y * s);
    n.yz = vec2(n.y * c - n.z * s, n.z * c + n.y * s);
    p += vec3(0.33, hands.w, hands.z);
  }
  // A load rests on the shoulder.
  if (part == ${TIMBER}.0) p = load.z > 0.0 ? vec3(p.x, p.y, p.z * (0.35 + 0.65 * load.z)) + vec3(0.2, 0.86, 0) : vec3(0);
  // Ore comes as 2 and more, blocks as 4 and more, and earth as 6 and more.
  float stone = load.w > 0.0 ? mod(load.w, 2.0) : 0.0;
  if (part == ${ROCK}.0) p = stone > 0.0 ? p * (0.45 + 0.55 * stone) * (load.w > 6.0 ? vec3(1.2, 0.75, 1.15) : load.w > 4.0 ? vec3(1.15, 0.85, 1.0) : vec3(1)) + vec3(0, 0.4, 0.42) : vec3(0);
  if (part == ${SHOOT}.0) p = load.w < 0.0 ? p + vec3(-0.31, hands.y, hands.x) : vec3(0);
  bool hand = part == ${LEFT_HAND}.0 || part == ${RIGHT_HAND}.0 || part == ${FOOD_HELD}.0 || part == ${TOOL}.0;
  if (part == ${FOOD_HELD}.0) p *= max(held.w, 0.0);
  if (part == ${TOOL}.0) p *= held.w < 0.0 && load.x <= 0.0 ? 1.0 : 0.0;
  if (part == ${EYE}.0) p.y = mix(0.7, p.y, mix(0.16, 1.0, awake));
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
  if (part == ${ROCK}.0 && load.w > 2.0) tone = load.w > 6.0 ? vec3(0.45, 0.33, 0.22) : load.w > 4.0 ? vec3(0.86, 0.84, 0.78) : vec3(0.62, 0.33, 0.2);
  if (part == ${TOOL}.0 && held.w < -1.5) tone = vec3(0.86, 0.9, 0.96); // iron
  if (part == ${EYE}.0) tone = mix(dress.rgb * 0.35, tone, smoothstep(0.4, 0.6, awake)); // shut
}`;

const SKIN = own("#ffffff");
const LIMB = own("#c9c4cf");

/** All there is of someone far away. */
const trunk = (solid, detail) => solid.capsule(0.35, 0.71, [0.29, 0.29, 0.27], SKIN, detail);

/** A bucket with its water, and what is carried to build with. */
function loads(solid) {
  const sides = 9;
  solid.part(BUCKET).rod([0, -0.24, 0], [0, -0.03, 0], [0.1, 0.13], "#a57c52", { sides, caps: false });
  solid.rod([0, -0.03, 0], [0, -0.23, 0], [0.12, 0.095], "#6f5238", { sides, caps: false }); // its inside
  solid.rod([0, -0.245, 0], [0, -0.225, 0], [0.1, 0.1], "#80593a", { sides });
  for (const y of [-0.19, -0.08]) solid.rod([0, y, 0], [0, y + 0.025, 0], [0.112 + 0.13 * (y + 0.19), 0.115 + 0.13 * (y + 0.19)], "#6d4e34", { sides, caps: false });
  for (const x of [-1, 1]) solid.rod([x * 0.125, -0.04, 0], [0, 0.04, 0], [0.012, 0.012], "#6d4e34", { sides: 4, caps: false });
  solid.part(WATER).rod([0, -0.01, 0], [0, 0, 0], [0.115, 0.115], "#5fb0cf", { sides });
  solid.part(TIMBER);
  for (const [x, y] of [[0, 0], [0.13, 0.01], [0.06, 0.11]]) solid.rod([x, y, -0.55], [x, y, 0.55], [0.062, 0.058], "#8f6a48", { sides: 6 });
  solid.part(ROCK).box([-0.16, -0.12, -0.13], [0.16, 0.12, 0.13], "#b4b0a8");
  solid.part(SHOOT).ball([0, -0.05, 0], [0.065, 0.06, 0.065], "#6b4f36", { sides: 6, rows: 3 });
  solid.rod([0, 0, 0], [0, 0.24, 0], [0.018, 0.012], "#7d6655", { sides: 4, caps: false });
  for (const [x, y, z] of [[-0.09, 0.26, 0.02], [0.08, 0.3, 0.04], [0, 0.36, -0.05], [0.01, 0.22, 0.08]]) solid.ball([x, y, z], [0.06, 0.05, 0.06], "#7fae5a", { sides: 5, rows: 2 });
  return solid;
}

/** What they fight with, one part for each. */
function arms(solid) {
  spear(solid.part(SPEAR));
  bow(solid.part(BOW));
  return shield(solid.part(SHIELD));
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
  return loads(solid);
}

export class People {
  constructor(gl) {
    this.programs = programs(gl, SHAPE);
    this.near = new Model(gl, person(), WIDE);
    this.far = new Model(gl, trunk(new Solid(), { sides: 6, rows: 2 }), WIDE);
    this.rows = new Rows(WIDE);
  }

  gather(view, dt) {
    const { now, moves } = view;
    this.rows.clear();
    for (let i = 0; i < now.px.length; i++) {
      if (now.energy[i] <= 0) continue;
      const body = moves.bodies[i];
      const [x, y] = moves.place(i);
      if (!view.camera.sees(x, y)) continue;
      const tall = stature(now.age[i], now.size[i]);
      const group = rgb(view.groups.of(now, i, view.selected));
      const colour = mix(soak(group, now.soaked[i]), HURT, 0.6 * moves.shock(body)).map((c) => c / 255);
      const { lean, crouch, left, right } = body.pose;
      const ground = this.feet(view, x, y, tall, now.carried[i]);
      const falls = moves.falling(body);
      if (falls !== undefined) body.feet = { x, y, high: falls };
      const stands = falls ?? (body.hangs > 0.05 && body.over !== undefined ? this.hangs(moves, body, ground, x, y) : tread(body, view.land, x, y, ground, now.carried[i] ? 0 : body.walks, dt));
      const spot = [x, stands + moves.flight(body), y, tall];
      const pose = [body.walks > 0.1 ? body.steps : 0, lean, crouch, body.lies];
      this.rows.add(...spot, ...colour, body.heading + body.shivers, ...pose, ...left, ...right, ...holds(now, i), ...gear(now, i, body), ...burden(now, i));
    }
    for (const dead of view.past.fallen) this.lay(view, dead);
    this.model = view.camera.now.far > FAR ? this.far : this.near;
    this.model.load(this.rows, view.camera);
  }

  /** On the face of a step: the ground below somebody is no measure for it there. */
  hangs(moves, body, ground, x, y) {
    const high = moves.footing(body, ground);
    body.feet = { x, y, high };
    return high;
  }

  /** The dead lie where they fell, without colour, and sink into the ground in the end. */
  lay({ now, land, camera, past }, { x, y, tall, colour, heading, killed, since }) {
    if (!camera.sees(x, y)) return;
    const left = 1 - (now.tick - since) / past.lies(killed);
    const sinks = 0.3 * clamp(1 - left * 4);
    const pale = mix(rgb(colour), ASHES, 0.75).map((c) => c / 255);
    const pose = [0, 0, 0, 1, ...DROPPED, ...DROPPED, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    this.rows.add(x, land.at(x, y) - sinks, y, tall, ...pale, heading, ...pose);
  }

  /** The height of someone's feet. Of a swimmer only the head is above the water. */
  feet({ land, now, layout }, x, y, tall, carried) {
    const ground = land.at(x, y) + layout.deck(land.tile(x, y));
    if (carried) return ground + 0.24;
    const t = land.tile(x, y);
    const swims = !land.floors.has(t) && (land.kind[t] === SEA || (land.kind[t] === FRESH && now.wet[t]));
    return swims ? Math.max(ground, land.surface(x, y) - tall * 0.62) : ground;
  }

  draw(scene) {
    (scene.shading ? this.programs.shade : this.programs.lit).use(scene);
    this.model.draw(scene);
  }
}

/** What someone carries to fight with. None of it exists before the engine tells of it. */
const gear = (now, i, body) => [now.spear?.[i] ?? 0, now.bow?.[i] ?? 0, now.shield?.[i] ?? 0, body.aims];

/** What somebody carries that is no food: a bucket and its water, and a load of wood or stone. */
const burden = ({ bucket, pail, load, rock, shoot, ore, cut, earth }, i) => [
  bucket?.[i] ?? 0,
  pail?.[i] ?? 0,
  rock?.[i] ? 0 : (load?.[i] ?? 0),
  rock?.[i] && load[i] > 0 ? Math.min(load[i], 0.99) + (earth?.[i] ? 6 : ore?.[i] ? 2 : cut?.[i] >= 1 ? 4 : 0) : shoot?.[i] ? -1 : 0,
];

/** What is in someone's hands: food in its colour, or else a tool. */
function holds(now, i) {
  if (now.held_look[i] < 0) return [0, 0, 0, now.tool[i] > 0.1 ? (now.iron?.[i] > 0 ? -2 : -1) : 0];
  return [...FOOD[now.held_look[i]], 0.5 + 0.5 * Math.cbrt(now.held[i] / FULL_HANDS)];
}
