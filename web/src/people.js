// The people: rounded bodies with eyes, feet and hands, in the colour of their group.

import { tread } from "./tread.js";
import { Model, Rows } from "./gl.js";
import { ADULT, FRESH, SEA, TRADES, act } from "./names.js";
import { stature } from "./moves.js";
import { FOOD } from "./food.js";
import { ALL } from "./advances.js";
import { outfit } from "./pieces.js";
import { SWITCHES } from "./switches.js";
import { CORNER, Solid, own, programs } from "./solids.js";
import { clamp, mix, rgb } from "./theme.js";
import { pail, pailWater } from "./buckets.js";
import { bow, shield, spear } from "./weapons.js";

const WIDE = 36; // numbers for each of them
const FAR = 70; // tiles of distance from which the simple body will do
const HURT = [214, 60, 60];
const SICK = [138, 168, 72];
const WET = { dark: 0.2, blue: [0, 8, 44] }; // darker and a little blue, but still in the colour of their group
const ASHES = [126, 124, 128];
const DROPPED = [0.02, 0.3]; // where the hands of the dead are
const FULL_HANDS = 1.5; // biomass, as in the engine
const FIST = 0.075;
const CUT = act("Cut");
const [, LEFT_FOOT, RIGHT_FOOT, LEFT_HAND, RIGHT_HAND, EYE, FOOD_HELD, TOOL, SPEAR, BOW, SHIELD, BUCKET, WATER, TIMBER, ROCK, SHOOT, PICKAXE, HORN, PACK, FLASK, TRADE_LEFT, TRADE_RIGHT] = Array(22).keys();

const soak = (colour, wet) => colour.map((c, k) => c * (1 - WET.dark * wet) + WET.blue[k] * wet);

const SHAPE = `
layout(location = 6) in vec4 pose; // steps, lean, crouch, lying
layout(location = 7) in vec4 hands; // left: forward, up; right: forward, up
layout(location = 8) in vec4 held; // food: its colour and size. Below 0 a tool
layout(location = 9) in vec4 gear; // spear, bow, shield, and how far they are raised
layout(location = 10) in vec4 load; // a bucket, how full it is, and how much of a load of wood and of stone, or -1 with a young tree
layout(location = 11) in vec4 calls; // a horn: 1 on its belt, 2 at its mouth; a pack, from a half when it is empty to 1, how full its water skin is, and whether the tool of a trade is in hand
layout(location = 12) in vec4 goes; // how far steps reach, for which part of one a foot stands, how much it runs, and the clan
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
  float stone = load.w > 0.0 ? mod(load.w, 2.0) : 0.0; // a barrel as 8 and charcoal as 10 and more
  if (part == ${ROCK}.0) p = stone > 0.0 ? p * (0.45 + 0.55 * stone) * (load.w > 10.0 ? vec3(1.2, 0.75, 1.15) : load.w > 8.0 ? vec3(1.0, 1.35, 1.2) : load.w > 6.0 ? vec3(1.2, 0.75, 1.15) : load.w > 4.0 ? vec3(1.15, 0.85, 1.0) : vec3(1)) + vec3(0, 0.4, 0.42) : vec3(0);
  if (part == ${HORN}.0) {
    p = calls.x > 1.5 ? vec3(p.x, p.y, p.z) + vec3(0.0, 0.62, 0.3) : calls.x > 0.5 ? vec3(p.z * 0.8 - 0.3, p.y * 0.8 + 0.3, p.x * 0.8 + 0.05) : vec3(0);
  }
  // A pack sits on the back and grows with what is in it, and the water skin hangs at its side.
  if (part == ${PACK}.0) p = calls.y > 0.0 ? vec3(p.x, p.y, p.z * calls.y) + vec3(0.0, 0.44, -0.24) : vec3(0);
  if (part == ${FLASK}.0) p = calls.y > 0.0 ? vec3(p.x * (0.6 + 0.4 * calls.z), p.y, p.z * (0.6 + 0.4 * calls.z)) + vec3(-0.3, 0.3, -0.16) : vec3(0);
  if (part == ${SHOOT}.0) p = load.w < 0.0 ? p + vec3(-0.31, hands.y, hands.x) : vec3(0);
  bool hand = part == ${LEFT_HAND}.0 || part == ${RIGHT_HAND}.0 || part == ${FOOD_HELD}.0 || part == ${TOOL}.0 || part == ${PICKAXE}.0;
  if (part == ${FOOD_HELD}.0) p *= max(held.w, 0.0);
  // The tool of a trade is put away while the hands are at something else.
  if (part == ${TRADE_LEFT}.0 || part == ${TRADE_RIGHT}.0) {
    side = part == ${TRADE_LEFT}.0 ? -1.0 : 1.0;
    p = calls.w > 0.0 ? p + vec3(side * 0.31, 0, 0) : vec3(0);
    hand = true;
  }
  if (part == ${TOOL}.0) p *= calls.w <= 0.0 && held.w < 0.0 && held.w > -2.5 && load.x <= 0.0 ? 1.0 : 0.0;
  if (part == ${PICKAXE}.0) p *= held.w < -2.5 && load.x <= 0.0 ? 1.0 : 0.0;
  if (part == ${EYE}.0) p.y = mix(0.7, p.y, mix(0.16, 1.0, awake));
  if (part == ${LEFT_FOOT}.0 || part == ${RIGHT_FOOT}.0) {
    // On the ground a foot goes back as fast as the body goes on. Then it swings forward.
    float at = fract(pose.x + (side > 0.0 ? 0.0 : 0.5)), swing = max(at - goes.y, 0.0) / (1.0 - goes.y);
    float reach = goes.x * awake;
    p.z += reach * (at < goes.y ? 1.0 - 2.0 * at / goes.y : -cos(swing * 3.1416));
    p.y += min(reach * 2.0, 0.08 + 0.1 * goes.z) * sin(swing * 3.1416);
  } else {
    if (hand) {
      vec2 reach = part == ${LEFT_HAND}.0 || part == ${TRADE_LEFT}.0 || part == ${FOOD_HELD}.0 ? hands.xy : hands.zw;
      p += vec3(side * -0.12 * smoothstep(0.1, 0.5, reach.x), reach.y, reach.x);
    }
    p.y -= pose.z * 0.22 * smoothstep(0.1, 0.9, p.y);
    float s = sin(pose.y), c = cos(pose.y);
    p.yz = vec2(p.y * c - p.z * s, p.z * c + p.y * s);
    n.yz = vec2(n.y * c - n.z * s, n.z * c + n.y * s);
  }
  // Whoever runs is off the ground between two steps.
  p.y += 0.05 * goes.z * awake * (0.5 - 0.5 * cos((2.0 * pose.x - goes.y) * 6.2832));
  // Asleep they lie on their backs.
  float s = sin(pose.w * 1.5), c = cos(pose.w * 1.5);
  p.yz = vec2(p.y * c + p.z * s, p.z * c - p.y * s + 0.5 * s);
  n.yz = vec2(n.y * c + n.z * s, n.z * c - n.y * s);
  p.y += 0.26 * pose.w;
  // Clans can be told by their build: one tall and thin, one short and broad. Nobody has a clan yet.
  p *= goes.w > 1.5 ? vec3(1.22, 0.9, 1.22) : goes.w > 0.5 ? vec3(0.84, 1.16, 0.84) : vec3(1);
  settle(p, n, size);
  open += 10.0;
  if (part == ${FOOD_HELD}.0) tone = held.rgb;
  if (part == ${ROCK}.0 && load.w > 2.0) tone = load.w > 10.0 ? vec3(0.13, 0.12, 0.115) : load.w > 8.0 ? vec3(0.59, 0.41, 0.25) : load.w > 6.0 ? vec3(0.45, 0.33, 0.22) : load.w > 4.0 ? vec3(0.86, 0.84, 0.78) : vec3(0.62, 0.33, 0.2);
  if (part == ${TOOL}.0 && held.w < -1.5) tone = vec3(0.86, 0.9, 0.96); // iron
  if (part == ${EYE}.0) tone = mix(dress.rgb * 0.35, tone, smoothstep(0.4, 0.6, awake)); // shut
}`;

const SKIN = own("#ffffff");
const LIMB = own("#c9c4cf");

/** All there is of someone far away. */
const trunk = (solid, detail) => solid.capsule(0.35, 0.71, [0.29, 0.29, 0.27], SKIN, detail);

/** A bucket with its water, and what is carried to build with. */
function loads(solid) {
  pail(solid.part(BUCKET));
  pailWater(solid.part(WATER));
  solid.part(TIMBER);
  for (const [x, y] of [[0, 0], [0.13, 0.01], [0.06, 0.11]]) solid.rod([x, y, -0.55], [x, y, 0.55], [0.062, 0.058], "#8f6a48", { sides: 6 });
  solid.part(ROCK).box([-0.16, -0.12, -0.13], [0.16, 0.12, 0.13], "#b4b0a8");
  solid.part(HORN).rod([0, 0, 0], [0, 0.03, 0.16], [0.02, 0.04], "#efe6d2", { sides: 6 }).rod([0, 0.03, 0.16], [0, 0.13, 0.32], [0.04, 0.085], "#d9c7a0", { sides: 6 });
  const [hide, seam] = ["#a9744a", "#6e4528"];
  solid.part(PACK).box([-0.19, -0.17, -0.25], [0.19, 0.13, 0], hide).box([-0.2, 0.1, -0.27], [0.2, 0.2, 0.02], seam);
  for (const side of [-0.1, 0.1]) solid.box([side - 0.02, -0.06, -0.275], [side + 0.02, 0.12, -0.24], "#e0c08c");
  solid.rod([-0.22, 0.25, -0.12], [0.22, 0.25, -0.12], [0.06, 0.06], "#d8c8a0", { sides: 6 });
  solid.part(FLASK).ball([0, 0, 0], [0.085, 0.12, 0.085], "#c98f5a", { sides: 7, rows: 4 }).rod([0, 0.1, 0], [0, 0.18, 0], [0.03, 0.035], seam, { sides: 5 });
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
  solid.part(PICKAXE).rod([0.31, -0.12, -0.02], [0.31, 0.42, 0.1], [0.028, 0.024], "#8a6440", { sides: 5 });
  solid.rod([0.31, 0.4, 0.06], [0.31, 0.27, 0.36], [0.05, 0.008], "#8d9197", { sides: 4 }).rod([0.31, 0.4, 0.12], [0.31, 0.36, -0.16], [0.05, 0.02], "#8d9197", { sides: 4 });
  arms(solid);
  return loads(solid);
}

/** What a trade wears and holds: the same as its piece on the development map, whatever the clan, and never in the colour of a village. */
function dressed(trade) {
  const k = ALL.findIndex(({ name }) => name.toLowerCase() === trade);
  if (k < 0) return null;
  const { worn, left, right } = outfit(k);
  const solid = new Solid();
  for (const [part, { points }] of [[0, worn], [TRADE_LEFT, left], [TRADE_RIGHT, right]])
    for (let at = 0; at < points.length; at += CORNER) solid.points.push(...points.slice(at, at + CORNER - 1), part);
  return solid;
}

const MANTLE = "#3b3348";
const BEARD = "#f0dcc0";
/** And what a clan has besides its build: nothing on the head or in the hands, since those tell the trade. */
const BUILDS = [null, () => new Solid().rod([0, 0.06, -0.14], [0, 0.66, -0.07], [0.37, 0.25], MANTLE, { sides: 10, caps: false }), () => new Solid().ball([0, 0.5, 0.2], [0.21, 0.24, 0.13], BEARD, { sides: 9, rows: 6 })];

export class People {
  constructor(gl) {
    this.programs = programs(gl, SHAPE);
    this.near = new Model(gl, person(), WIDE);
    this.far = new Model(gl, trunk(new Solid(), { sides: 6, rows: 2 }), WIDE);
    this.rows = new Rows(WIDE);
    const kind = (solid) => solid && { model: new Model(gl, solid, WIDE), rows: new Rows(WIDE) };
    this.trades = TRADES.map((trade) => (SWITCHES.signs ? kind(dressed(trade)) : null));
    this.clans = BUILDS.map((build) => (SWITCHES.signs ? kind(build?.()) : null));
    this.besides = [...this.trades, ...this.clans].filter(Boolean);
  }

  gather(view, dt) {
    const { now, moves } = view;
    this.rows.clear();
    this.besides.forEach(({ rows }) => rows.clear());
    const close = view.camera.now.far <= FAR;
    for (let i = 0; i < now.px.length; i++) {
      if (now.energy[i] <= 0) continue;
      const body = moves.bodies[i];
      const beneath = view.beneath(i);
      const [x, y] = moves.place(i);
      if (beneath ? !beneath.seen : !view.camera.sees(x, y)) continue;
      if (body.floor && view.storeys[body.floor > 1.5 ? 0 : 1] > 0.5 && view.openness(view.land.tile(x, y)) > 0.5) continue; // that floor is lifted off
      const tall = stature(now.age[i], now.size[i]);
      const group = rgb(view.lens?.of(now, i) ?? view.groups.of(now, i, view.selected));
      const well = view.lens ? group : soak(group, now.soaked[i]);
      const colour = mix(now.sick?.[i] > 0 && !view.lens ? mix(well, SICK, 0.55) : well, HURT, 0.6 * moves.shock(body)).map((c) => c / 255);
      const { crouch } = body.pose;
      // Arms swing against the legs, unless they have something to do.
      const swings = body.aims > 0.1 || body.pose.lean > 0.05 ? 0 : 0.6 * body.reach * Math.cos(2 * Math.PI * (body.steps - (body.stands - 0.5) / 2));
      const bears = now.bucket?.[i] || now.load?.[i] > 0;
      const [left, right] = [[body.pose.left[0] + swings, body.pose.left[1] + 0.06 * body.runs], [body.pose.right[0] - (bears ? 0 : swings), body.pose.right[1] + (bears ? 0 : 0.06 * body.runs)]];
      const lean = body.pose.lean + 0.14 * body.runs + (now.sick?.[i] > 0 && !body.lies ? 0.2 + 0.05 * Math.sin(moves.time * 1.6 + i) : 0); // the sick hang their heads
      const ground = beneath?.high ?? this.feet(view, x, y, tall, now.carried[i]);
      const falls = moves.falling(body);
      if (falls !== undefined) body.feet = { x, y, high: falls };
      const stands = body.deck ?? falls ?? (body.hangs > 0.05 && body.over !== undefined ? this.hangs(moves, body, ground, x, y) : beneath ? ground : tread(body, view.land, x, y, ground, now.carried[i] ? 0 : body.walks, dt));
      const spot = [x, stands + (body.up ?? 0) + moves.flight(body), y, tall];
      const pose = [body.steps, lean, crouch, body.lies];
      const trade = now.age[i] >= ADULT ? this.trades[now.trade?.[i]] : null;
      const clan = SWITCHES.signs ? Math.max(0, now.clan?.[i] ?? 0) : 0; // settlers look like everybody in a camp
      const busy = !trade || bears || body.aims > 0.1 || body.lies > 0.5 || now.held_look[i] >= 0 || now.pick?.[i] > 0.1;
      this.rows.add(...spot, ...colour, body.heading + body.shivers, ...pose, ...left, ...right, ...holds(now, i), ...gear(now, i, body), ...burden(now, i), body.calls === 2 ? 2 : now.horn?.[i] > 0 ? 1 : 0, ...onTheBack(now, i), busy ? 0 : 1, body.reach, body.stands, body.runs, clan);
      if (!close) continue;
      const at = this.rows.length - 1;
      if (trade) trade.rows.copy(this.rows.numbers, at, at + 1);
      if (this.clans[clan]) this.clans[clan].rows.copy(this.rows.numbers, at, at + 1);
    }
    for (const dead of view.past.fallen) this.lay(view, dead);
    this.model = view.camera.now.far > FAR ? this.far : this.near;
    this.model.load(this.rows, view.camera);
    for (const { model, rows } of this.besides) model.load(rows, view.camera);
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
    const pose = [0, 0, 0, 1, ...DROPPED, ...DROPPED, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    this.rows.add(x, land.at(x, y) - sinks, y, tall, ...pale, heading, ...pose);
  }

  /** The height of someone's feet. Of a swimmer only the head is above the water. */
  feet({ land, now, layout }, x, y, tall, carried) {
    const ground = land.at(x, y) + layout.deck(land.tile(x, y));
    if (carried) return ground + 0.24;
    const t = land.tile(x, y);
    const swims = !land.floors.has(t) && !land.bared.has(t) && (land.kind[t] === SEA || (land.kind[t] === FRESH && now.wet[t]));
    return swims ? Math.max(ground, land.surface(x, y) - tall * 0.62) : ground;
  }

  draw(scene) {
    (scene.shading ? this.programs.shade : this.programs.lit).use(scene);
    this.model.draw(scene);
    for (const { model } of this.besides) model.draw(scene);
  }
}

/** What someone carries to fight with. None of it exists before the engine tells of it. */
const gear = (now, i, body) => [now.spear?.[i] ?? 0, now.bow?.[i] ?? 0, now.shield?.[i] ?? 0, body.aims];

/** What somebody carries that is no food: a bucket and its water, and a load of wood or stone. */
const burden = ({ bucket, pail, load, rock, shoot, ore, cut, earth, coal, cask }, i) => [
  bucket?.[i] ?? 0,
  pail?.[i] ?? 0,
  rock?.[i] || coal?.[i] ? 0 : (load?.[i] ?? 0),
  (rock?.[i] || coal?.[i]) && load[i] > 0 ? Math.min(load[i], 0.99) + (coal?.[i] ? 10 : earth?.[i] ? 6 : ore?.[i] ? 2 : cut?.[i] >= 1 ? 4 : 0) : cask?.[i] ? 8.99 : shoot?.[i] ? -1 : 0,
];

const PACK_FOOD = 1.5; // biomass, and units of water, as in the engine
const PACK_WATER = 40;
const PACK_WORN = 0.25;

/** A pack and the water skin beside it: how large it looks, and how full the skin is. */
const onTheBack = ({ pack, pack_food, skin }, i) => (pack?.[i] >= PACK_WORN ? [0.55 + 0.45 * Math.min(1, pack_food[i] / PACK_FOOD), Math.min(1, skin[i] / PACK_WATER)] : [0, 0]);

/** The same in words, or nothing if there is no pack. */
export function aboutPack({ pack, pack_food, skin }, i) {
  if (!(pack?.[i] >= PACK_WORN)) return [];
  const has = [pack_food[i] > 0.1 && "food", skin[i] > 2 && "water"].filter(Boolean);
  return [has.length ? `a pack with ${has.join(" and ")}` : "an empty pack"];
}

/** What is in someone's hands: food in its colour, or else a tool. */
function holds(now, i) {
  const mines = now.pick?.[i] > 0.1 && (now.below?.[i] >= 0 || now.last_action[i] === CUT);
  if (now.held_look[i] < 0 && mines) return [0, 0, 0, -3];
  if (now.held_look[i] < 0) return [0, 0, 0, now.tool[i] > 0.1 ? (now.iron?.[i] > 0 ? -2 : -1) : 0];
  return [...FOOD[now.held_look[i]], 0.5 + 0.5 * Math.cbrt(now.held[i] / FULL_HANDS)];
}
