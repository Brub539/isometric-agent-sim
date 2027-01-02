// A person as a small painted figure: a head with hair, a body in the colour of the village, arms and legs that end in
// hands and feet. And what people carry, wear and hold, each a model of its own that is drawn only for those who have
// it. All of them move by the same few numbers, on the graphics chip: see SHAPE.

import { ALL } from "./advances.js";
import { pail, pailWater } from "./buckets.js";
import { Solid, OF_LEAVES, OF_STONE, OF_WOOD, made, own } from "./solids.js";
import { CORNER } from "./lighter.js";
import { GROWN } from "./measures.js";
import { outfit } from "./pieces.js";
import { bow, shield, spear } from "./weapons.js";

export const WIDE = 36; // numbers for each of them
// Parts that the shader moves by themselves.
const [BODY, LEFT_LEG, RIGHT_LEG, LEFT_ARM, RIGHT_ARM, LEFT_HAND, RIGHT_HAND, HEAD, EYE, FOOT_L, FOOT_R] = Array(11).keys();
const [HAIR, BUN, CURLS, BEARD, HAT] = [12, 13, 14, 15, 16]; // not everybody has all of it
const [FOOD_HELD, TOOL, SPEAR, BOW, SHIELD, BUCKET, WATER, TIMBER, ROCK, SHOOT, PICKAXE, HORN, PACK, FLASK, TRADE_LEFT, TRADE_RIGHT] = Array.from({ length: 16 }, (_, k) => 20 + k);
const FIST = 0.07;
const HEADS = 0.86; // of the size that they are modelled in
const NECK = 0.5; // how high the head begins: it nods and turns there
const HIP = 0.2; // and where the body leans and the legs hang

export const SHAPE = `
layout(location = 6) in vec4 pose; // steps, lean, crouch, lying
layout(location = 7) in vec4 hands; // left: forward, up; right: forward, up
layout(location = 8) in vec4 held; // food: its colour and size. Below 0 a tool
layout(location = 9) in vec4 gear; // spear, bow, shield, and how far they are raised
layout(location = 10) in vec4 load; // a bucket, how full it is, and how much of a load of wood and of stone, or -1 with a young tree
layout(location = 11) in vec4 calls; // a horn: 1 on its belt, 2 at its mouth; a pack, from a half when it is empty to 1, how full its water skin is, and who it is, from 0 to 1, or -0.5 for the dead; 2 more with the tool of a trade in hand, 4 with its hat on, and 8 with none on, as in a house
layout(location = 12) in vec4 goes; // how far steps reach, for which part of one a foot stands, how much it runs, and how heavy its load is, below 1, and 2 more for each clan
const vec3 SKINS[5] = vec3[](vec3(0.97, 0.80, 0.66), vec3(0.90, 0.68, 0.50), vec3(0.76, 0.53, 0.36), vec3(0.58, 0.39, 0.26), vec3(0.42, 0.28, 0.20));
const vec3 HAIRS[6] = vec3[](vec3(0.20, 0.13, 0.10), vec3(0.36, 0.22, 0.13), vec3(0.62, 0.38, 0.18), vec3(0.85, 0.66, 0.34), vec3(0.72, 0.32, 0.16), vec3(0.78, 0.76, 0.72));
uniform float quiet; // while a view colours people by one question
float own_() { return calls.w < 0.0 ? calls.w : mod(calls.w, 2.0); }
/** Another number from 0 to 1 for each person. */
float trait(float k) { return fract(own_() * 91.7 + k * 0.618); }
vec2 turned(vec2 p, float a) { float s = sin(a), c = cos(a); return vec2(p.x * c - p.y * s, p.y * c + p.x * s); }
/** Where a hand is, before the body leans. */
vec3 handAt(float side) {
  vec2 reach = side < 0.0 ? hands.xy : hands.zw;
  return vec3(side * (0.3 - 0.11 * smoothstep(0.1, 0.5, reach.x)), reach.y, reach.x);
}
void main() {
  vec3 p = point, n = facing;
  int which = int(part + 0.5);
  float side = p.x < 0.0 ? -1.0 : 1.0;
  float size = spot.w;
  float awake = 1.0 - pose.w, alive = step(0.0, calls.w), who = abs(own_()) * 40.0, laden = mod(goes.w, 2.0), clan = floor(goes.w / 2.0);
  float walks = clamp(goes.x * 6.0, 0.0, 1.0) * awake, stride = pose.x * 6.2832;
  float calm = (1.0 - walks) * awake * (1.0 - smoothstep(0.02, 0.2, abs(pose.y))); // stands about, with nothing to do
  float breath = alive * sin(time * mix(2.1, 1.3, pose.w) + who);
  bool low = which == ${LEFT_LEG} || which == ${RIGHT_LEG} || which == ${FOOT_L} || which == ${FOOT_R}; // does not lean with the body
  vec3 skin = alive > 0.0 ? SKINS[int(trait(1.0) * 4.99)] : vec3(0.72, 0.71, 0.7);
  vec3 hair = alive > 0.0 ? HAIRS[int(trait(2.0) * 5.99)] : vec3(0.5);
  vec3 dyed = tone;

  if (low) {
    // On the ground a foot goes back as fast as the body goes on. Then it swings forward, toes up.
    float leg = which == ${LEFT_LEG} || which == ${FOOT_L} ? -1.0 : 1.0;
    float at = fract(pose.x + (leg > 0.0 ? 0.0 : 0.5)), swing = max(at - goes.y, 0.0) / (1.0 - goes.y);
    float reach = goes.x * awake;
    vec3 foot = vec3(leg * 0.115, 0.045, 0.02);
    foot.z += reach * (at < goes.y ? 1.0 - 2.0 * at / goes.y : -cos(swing * 3.1416));
    float lifts = min(reach * 2.0, 0.08 + 0.1 * goes.z) * sin(swing * 3.1416);
    foot.y += lifts;
    if (which == ${FOOT_L} || which == ${FOOT_R}) {
      p.x -= leg * 0.115;
      float tips = -3.0 * lifts;
      p.yz = turned(p.yz, tips);
      n.yz = turned(n.yz, tips);
      p += foot;
    } else {
      vec3 hip = vec3(leg * 0.1, ${HIP + 0.08} - 0.1 * pose.z, 0.0), along = foot - hip;
      float t = 1.0 - p.y;
      p = hip + along * t + vec3(p.x, 0.0, p.z + 0.05 * sin(t * 3.1416) * smoothstep(0.0, 0.1, lifts));
    }
  } else {
    bool head = which == ${HEAD} || which == ${EYE} || (which >= ${HAIR} && which <= ${HAT});
    bool hand = which == ${LEFT_HAND} || which == ${RIGHT_HAND} || which == ${FOOD_HELD} || which == ${TOOL} || which == ${PICKAXE};
    bool wields = mod(calls.w, 4.0) > 1.99, hatted = mod(calls.w, 8.0) > 3.99;
    // The tool of a trade is put away while the hands are at something else.
    if (which == ${TRADE_LEFT} || which == ${TRADE_RIGHT}) p = wields ? p + (which == ${TRADE_LEFT} ? handAt(-1.0) : handAt(1.0)) : vec3(0, 0.3, 0);
    if (which == ${TOOL} && wields) p = vec3(0.3, 0, 0);
    vec3 left = handAt(-1.0), right = handAt(1.0);
    if (which == ${LEFT_ARM} || which == ${RIGHT_ARM}) {
      // From the shoulder to the hand, with a bent elbow.
      float arm = which == ${LEFT_ARM} ? -1.0 : 1.0;
      vec3 from = vec3(arm * 0.19, 0.47, 0.0), to = arm < 0.0 ? left : right, way = normalize(to - from + vec3(0, 1e-4, 0));
      vec3 wide = normalize(cross(way, vec3(0, 0, 1)) + vec3(1e-4, 0, 0)), deep = cross(wide, way);
      float slack = clamp(0.42 - distance(from, to), 0.0, 0.3);
      vec3 q = p;
      p = mix(from, to, q.y) + wide * q.x + deep * q.z + vec3(arm * 0.3, -0.35, -0.25) * slack * sin(q.y * 3.1416);
      n = wide * n.x + deep * n.z;
    }
    if (which == ${FOOD_HELD}) p = (p + vec3(0.3, 0, 0)) * held.w - vec3(0.3, 0, 0);
    if (hand) p += (which == ${LEFT_HAND} || which == ${FOOD_HELD} ? left - vec3(-0.3, 0, 0) : right - vec3(0.3, 0, 0));
    if (which == ${BODY} && p.y > 0.3) p.xz *= 1.0 + 0.02 * breath;
    if (head) {
      // A head as large as a child would draw it, but not so large that a crowd is all heads.
      p = (p - vec3(0, ${NECK}, 0)) * ${HEADS} + vec3(0, ${NECK}, 0);
      if (which == ${HAT} && calls.w > 7.99) p = vec3(0, 0.7, 0);
      if (which == ${BUN} && (hatted || trait(3.0) < 0.55)) p = vec3(0, 0.8, 0);
      if (which == ${CURLS} && (hatted || trait(3.0) >= 0.55)) p = vec3(0, 0.8, 0);
      if (which == ${BEARD} && (trait(4.0) < 0.62 || spot.w < ${(0.88 * GROWN).toFixed(3)})) p = vec3(0, 0.7, 0);
      // Eyes shut when asleep, and for a moment now and then.
      if (which == ${EYE}) { float open = min(awake, step(0.04, fract(time * 0.23 + who))) * max(alive, 0.25); p.y = mix(0.7, p.y, max(0.16, open)); }
      // It nods against the body, and looks around when there is nothing to do.
      float looks = calm * alive * 0.75 * smoothstep(0.25, 0.75, sin(time * 0.37 + who * 1.7)) * sin(time * 0.21 + who * 2.9);
      float nods = -0.45 * pose.y + 0.05 * walks * sin(stride * 2.0) + 0.03 * calm * breath, tilts = 0.06 * walks * cos(stride);
      p.y -= ${NECK};
      p.xz = spin(p.xz, looks); n.xz = spin(n.xz, looks);
      p.yz = turned(p.yz, nods); n.yz = turned(n.yz, nods);
      p.xy = turned(p.xy, tilts);
      p.y += ${NECK} + 0.008 * breath;
    }
    if (which == ${SPEAR}) {
      // Slung across the back, so that a crowd isn't a thicket of spears; levelled at somebody; or beside whoever sleeps.
      float up = max(smoothstep(0.0, 0.5, gear.w), pose.w), a = gear.w * 1.15;
      vec3 q = vec3(p.x, turned(p.yz, a)) + vec3(0.31, hands.w, hands.z + 0.12 * gear.w), m = vec3(n.x, turned(n.yz, a));
      vec2 slant = vec2(0.82, 0.57);
      p.y -= 0.25;
      p = mix(vec3(p.x * slant.y + p.y * slant.x, p.y * slant.y - p.x * slant.x + 0.47, p.z - 0.3), q, up);
      n = mix(vec3(n.x * slant.y + n.y * slant.x, n.y * slant.y - n.x * slant.x, n.z), m, up);
    }
    // On the back, or in the left hand.
    if (which == ${BOW}) p = mix(vec3(p.x + 0.12 * p.y / 0.3, p.y * 0.9 + 0.5, -0.29 - p.z * 0.4), vec3(p.x - 0.2, p.y + 0.52, p.z + 0.62), gear.x > 0.0 || gear.z > 0.0 ? 0.0 : gear.w);
    if (which == ${SHIELD}) {
      p *= 0.75 + 0.25 * gear.z;
      float a = mix(-1.35, -0.25, gear.w);
      p.xz = spin(p.xz, a); n.xz = spin(n.xz, a);
      p += vec3(mix(-0.37, -0.12, gear.w), mix(0.4, 0.46, gear.w), mix(0.08, 0.42, gear.w));
    }
    if (which == ${BUCKET} || which == ${WATER}) {
      // It hangs from the right hand and swings, and tips over when water is poured.
      if (which == ${WATER}) p = load.y > 0.02 ? vec3(p.x * (0.8 + 0.2 * load.y), mix(-0.2, -0.05, load.y), p.z * (0.8 + 0.2 * load.y)) : vec3(0);
      float a = max(0.0, hands.w - 0.44) * step(0.45, hands.z) * 9.0 + 0.16 * walks * sin(stride);
      p.yz = turned(p.yz, a); n.yz = turned(n.yz, a);
      p += right + vec3(0.03, 0, 0);
    }
    // A load rests on the shoulder, and gives with every step.
    float gives = 0.02 * walks * sin(stride * 2.0 + 1.0);
    if (which == ${TIMBER}) p = vec3(p.x, p.y + gives * (1.0 + abs(p.z) * 3.0), p.z * (0.35 + 0.65 * load.z)) + vec3(0.27, 0.6, 0);
    // Ore comes as 2 and more, blocks as 4 and more, and earth as 6 and more.
    float stone = load.w > 0.0 ? mod(load.w, 2.0) : 0.0; // a barrel as 8 and charcoal as 10 and more
    if (which == ${ROCK}) p = p * (0.45 + 0.55 * stone) * (load.w > 10.0 ? vec3(1.2, 0.75, 1.15) : load.w > 8.0 ? vec3(1.0, 1.35, 1.2) : load.w > 6.0 ? vec3(1.2, 0.75, 1.15) : load.w > 4.0 ? vec3(1.15, 0.85, 1.0) : vec3(1)) + vec3(0, 0.38 + gives, 0.37);
    if (which == ${HORN}) p = calls.x > 1.5 ? p + vec3(0.0, 0.62, 0.3) : vec3(p.z * 0.8 - 0.3, p.y * 0.8 + 0.3, p.x * 0.8 + 0.05);
    // A pack sits on the back and grows with what is in it, and the water skin hangs at its side.
    if (which == ${PACK}) p = vec3(p.x, p.y, p.z * calls.y) + vec3(0.0, 0.4 + gives, -0.17);
    if (which == ${FLASK}) p = vec3(p.x * (0.6 + 0.4 * calls.z), p.y, p.z * (0.6 + 0.4 * calls.z)) + vec3(-0.27, 0.28, -0.14);
    if (which == ${SHOOT}) p += left;
    // The body sinks when it crouches, sways from foot to foot, and leans from the hips.
    p.y -= pose.z * 0.2 * smoothstep(0.1, 0.9, p.y);
    p.y += walks * (0.022 - 0.01 * laden) * abs(sin(stride)) - 0.035 * laden * smoothstep(0.1, 0.5, p.y);
    p.y -= ${HIP};
    float turns = hand ? 0.0 : 0.16 * walks * sin(stride) * (1.0 - laden), rolls = (0.045 + 0.03 * laden) * walks * cos(stride) + 0.03 * calm * sin(time * 0.6 + who);
    p.xz = spin(p.xz, turns); n.xz = spin(n.xz, turns);
    p.xy = turned(p.xy, rolls);
    p.yz = turned(p.yz, pose.y); n.yz = turned(n.yz, pose.y); // forward, to what its hands are at
    p.y += ${HIP};
  }
  // Whoever runs is off the ground between two steps.
  p.y += 0.06 * goes.z * awake * (0.5 - 0.5 * cos((2.0 * pose.x - goes.y) * 6.2832));
  // Asleep they lie on their backs.
  float s = sin(pose.w * 1.5), c = cos(pose.w * 1.5);
  p.yz = vec2(p.y * c + p.z * s, p.z * c - p.y * s + 0.5 * s);
  n.yz = vec2(n.y * c + n.z * s, n.z * c - n.y * s);
  p.y += 0.25 * pose.w;
  // A clan is known by its build: necromancers are tall and thin, mountain people short and broad.
  p *= clan > 1.5 ? vec3(1.22, 0.9, 1.22) : clan > 0.5 ? vec3(0.84, 1.16, 0.84) : vec3(1);
  settle(p, n, size);
  open += share() > 0.5 || which == ${HEAD} || which == ${EYE} ? 10.0 : 0.0; // what a view may colour
  // Then a brown face or red hair would hide the colour that tells it.
  skin = mix(skin, vec3(0.93, 0.9, 0.85), 0.8 * quiet);
  hair = mix(hair, vec3(0.62, 0.59, 0.56), 0.85 * quiet);
  if (share() < 0.5 && stuff < 0.5) {
    if (which == ${HEAD} && paint.b > 0.9) tone = skin;
    else if (which == ${HEAD}) tone = mix(skin, vec3(0.93, 0.42, 0.36), 0.42); // cheeks
    if (which == ${LEFT_HAND} || which == ${RIGHT_HAND}) tone = skin;
  }
  if (which >= ${HAIR} && which <= ${BEARD}) tone = hair * paint.rgb;
  if (which == ${EYE}) tone = mix(hair * 0.5, tone, smoothstep(0.4, 0.6, awake)); // shut
  if (which == ${FOOD_HELD}) tone = held.rgb;
  if (which == ${ROCK} && load.w > 2.0) tone = load.w > 10.0 ? vec3(0.13, 0.12, 0.115) : load.w > 8.0 ? vec3(0.59, 0.41, 0.25) : load.w > 6.0 ? vec3(0.45, 0.33, 0.22) : load.w > 4.0 ? vec3(0.86, 0.84, 0.78) : vec3(0.62, 0.33, 0.2);
  if (which == ${TOOL} && held.w < -1.5) tone = vec3(0.86, 0.9, 0.96); // iron
}`;

const [CLOTH, SLEEVE, TRIM] = [own("#ffffff"), own("#e2dde4"), own("#b9aebb")];
const [SKIN, CHEEK, HOSE, SHOE, BELT] = ["#ffffff", "#ff8080", "#6a5140", "#4a3728", "#5b4230"];

/** `fine`: 2 for whoever is close, 1 for a crowd, 0 for specks far off. */
export function person(fine) {
  const solid = new Solid();
  const sides = [5, 7, 9][fine];
  // A tunic that widens to its hem, with a belt, and shoulders that the head rests on.
  const tunic = [[0.01, 0.135], [0.235, 0.14], [0.262, 0.17, CLOTH], [0.222, 0.3], [0.22, 0.345], [0.2, 0.45], [0.13, 0.535], [0.06, 0.56]];
  solid.part(BODY).turned(fine ? tunic : [tunic[1], tunic[2], tunic[5], tunic[7]], fine ? TRIM : CLOTH, { sides, deep: 0.86 });
  if (fine > 1) solid.turned([[0.236, 0.29], [0.24, 0.318], [0.226, 0.35]], BELT, { sides, deep: 0.87 });
  const ball = [{ sides: 5, rows: 3 }, { sides: 7, rows: 4 }, { sides: 10, rows: 6 }][fine];
  solid.part(HEAD).ball([0, 0.745, 0.01], [0.235, 0.235, 0.22], SKIN, ball);
  // Hair lies over the head from the brow to the neck.
  solid.part(HAIR).ball([0, 0.765, -0.022], [0.252, 0.246, 0.236], "#ffffff", { ...ball, rows: Math.max(2, ball.rows - 2), to: 0.52 });
  for (const side of [-1, 1]) {
    const [leg, arm, hand, foot] = side < 0 ? [LEFT_LEG, LEFT_ARM, LEFT_HAND, FOOT_L] : [RIGHT_LEG, RIGHT_ARM, RIGHT_HAND, FOOT_R];
    if (!fine) {
      solid.part(leg).rod([0, 0, 0], [0, 1, 0], [0.06, 0.06], HOSE, { sides: 3, caps: false });
      solid.part(arm).rod([0, 0, 0], [0, 1, 0], [0.055, 0.05], SLEEVE, { sides: 3, caps: false });
      continue;
    }
    solid.part(leg).turned([[0.052, 0], [0.06, 0.5], [0.07, 1]], HOSE, { sides: fine > 1 ? 6 : 4 });
    solid.part(arm).turned([[0.07, 0], [0.056, 0.45], [0.064, 0.86], [0.045, 0.9]].slice(0, fine > 1 ? 4 : 3), SLEEVE, { sides: fine > 1 ? 7 : 4 });
    solid.part(hand).ball([side * 0.3, 0, 0], [FIST, FIST, FIST], SKIN, { sides: fine > 1 ? 6 : 4, rows: fine > 1 ? 4 : 3 });
    solid.part(foot).ball([side * 0.115, 0.0, 0.035], [0.07, 0.055, 0.115], SHOE, { sides: fine > 1 ? 7 : 5, rows: fine > 1 ? 3 : 2, to: 0.62 });
    const eye = fine > 1 ? { sides: 6, rows: 3 } : { sides: 4, rows: 2 };
    solid.part(EYE).ball([side * 0.085, 0.715, 0.212], [0.032, 0.046, 0.022], "#1d1a22", eye);
    if (fine < 2) continue;
    solid.ball([side * 0.085 + 0.011, 0.732, 0.231], [0.011, 0.013, 0.006], "#ffffff", { sides: 4, rows: 2 });
    solid.part(HEAD).ball([side * 0.145, 0.66, 0.176], [0.042, 0.03, 0.02], CHEEK, { sides: 6, rows: 2 });
    solid.ball([side * 0.232, 0.725, 0.0], [0.035, 0.05, 0.04], SKIN, { sides: 5, rows: 3 });
  }
  if (!fine) return solid;
  solid.part(BUN).ball([0, 0.95, -0.13], [0.1, 0.09, 0.1], "#f0f0f0", { sides: fine > 1 ? 7 : 5, rows: fine > 1 ? 4 : 3 });
  const curls = fine > 1 ? [[0.1, 0.93, 0.13], [-0.03, 0.965, 0.15], [-0.14, 0.91, 0.1], [0.2, 0.82, 0.03], [-0.21, 0.81, 0.02]] : [[0.05, 0.94, 0.13], [-0.12, 0.92, 0.1]];
  for (const [x, y, z] of curls) solid.part(CURLS).ball([x, y, z], [0.085, 0.06, 0.08], "#f4f4f4", { sides: fine > 1 ? 6 : 4, rows: fine > 1 ? 3 : 2 });
  solid.part(BEARD).ball([0, 0.61, 0.13], [0.15, 0.11, 0.11], "#ececec", { sides: fine > 1 ? 8 : 5, rows: fine > 1 ? 4 : 3, from: 0.35 });
  if (fine > 1) solid.part(HEAD).ball([0, 0.675, 0.232], [0.028, 0.024, 0.026], SKIN, { sides: 5, rows: 3 }); // a nose
  return solid;
}

const pole = made("#8a6440", OF_WOOD);

/** What somebody may have about them: which solid, and whether the person with these numbers has it. More can be added. */
export const CARRIED = [
  { has: (r, at) => r[at + 19] > 0, solid: () => new Solid().part(FOOD_HELD).ball([-0.3, 0.1, 0.05], [0.13, 0.11, 0.13], "#ffffff", { sides: 7, rows: 5 }) },
  { has: (r, at) => r[at + 19] < 0 && r[at + 19] > -2.5 && !(r[at + 24] > 0), solid: () => new Solid().part(TOOL).rod([0.3, -0.05, 0.02], [0.3, 0.24, 0.14], [0.055, 0], "#8d9197", { sides: 4 }) },
  {
    has: (r, at) => r[at + 19] < -2.5 && !(r[at + 24] > 0),
    solid: () =>
      new Solid().part(PICKAXE).rod([0.3, -0.12, -0.02], [0.3, 0.42, 0.1], [0.028, 0.024], pole, { sides: 5 })
        .rod([0.3, 0.4, 0.06], [0.3, 0.27, 0.36], [0.05, 0.008], "#8d9197", { sides: 4 }).rod([0.3, 0.4, 0.12], [0.3, 0.36, -0.16], [0.05, 0.02], "#8d9197", { sides: 4 }),
  },
  { has: (r, at) => r[at + 20] > 0, solid: () => spear(new Solid().part(SPEAR)) },
  { has: (r, at) => r[at + 21] > 0, solid: () => bow(new Solid().part(BOW)) },
  { has: (r, at) => r[at + 22] > 0, solid: () => shield(new Solid().part(SHIELD)) },
  {
    has: (r, at) => r[at + 24] > 0,
    solid: () => {
      const solid = new Solid();
      pail(solid.part(BUCKET));
      pailWater(solid.part(WATER));
      return solid;
    },
  },
  {
    large: true,
    has: (r, at) => r[at + 26] > 0,
    solid: () => {
      const solid = new Solid().part(TIMBER);
      for (const [x, y] of [[0, 0], [0.115, 0.01], [0.055, 0.1]]) solid.rod([x, y, -0.55], [x, y, 0.55], [0.058, 0.054], made("#8f6a48", OF_WOOD), { sides: 7, caps: false }).rod([x, y, -0.555], [x, y, 0.555], [0.05, 0.047], "#d9b98a", { sides: 7 });
      return solid;
    },
  },
  { large: true, has: (r, at) => r[at + 27] > 0, solid: () => new Solid().part(ROCK).block([-0.16, -0.12, -0.13], [0.16, 0.12, 0.13], made("#b4b0a8", OF_STONE), 0.035) },
  {
    has: (r, at) => r[at + 27] < 0,
    solid: () => {
      const solid = new Solid().part(SHOOT).ball([0, -0.05, 0], [0.065, 0.06, 0.065], "#6b4f36", { sides: 6, rows: 3 });
      solid.rod([0, 0, 0], [0, 0.24, 0], [0.018, 0.012], "#7d6655", { sides: 4, caps: false });
      for (const [x, y, z] of [[-0.09, 0.26, 0.02], [0.08, 0.3, 0.04], [0, 0.36, -0.05], [0.01, 0.22, 0.08]]) solid.ball([x, y, z], [0.06, 0.05, 0.06], made("#7fae5a", OF_LEAVES), { sides: 5, rows: 3 });
      return solid;
    },
  },
  { has: (r, at) => r[at + 28] > 0, solid: () => new Solid().part(HORN).rod([0, 0, 0], [0, 0.03, 0.16], [0.02, 0.04], "#efe6d2", { sides: 6 }).rod([0, 0.03, 0.16], [0, 0.13, 0.32], [0.04, 0.085], "#d9c7a0", { sides: 6 }) },
  {
    has: (r, at) => r[at + 29] > 0,
    solid: () => {
      const [hide, seam] = ["#a9744a", "#6e4528"];
      const solid = new Solid().part(PACK).block([-0.17, -0.15, -0.23], [0.17, 0.13, 0], hide, 0.04).block([-0.18, 0.1, -0.245], [0.18, 0.18, 0.02], seam, 0.03);
      for (const side of [-0.09, 0.09]) solid.box([side - 0.02, -0.06, -0.255], [side + 0.02, 0.12, -0.22], "#e0c08c");
      solid.rod([-0.2, 0.225, -0.11], [0.2, 0.225, -0.11], [0.055, 0.055], "#d8c8a0", { sides: 7 });
      return solid.part(FLASK).ball([0, 0, 0], [0.075, 0.11, 0.075], "#c98f5a", { sides: 7, rows: 4 }).rod([0, 0.09, 0], [0, 0.16, 0], [0.026, 0.03], seam, { sides: 5 });
    },
  },
];

const SLIM = 0.9; // as wide as on the development map, whose figures are stouter
const COLLAR = 0.55; // above it things move with the head

/** What a trade wears and holds: the same as its piece on the development map, whatever the clan, and never in the colour of a village. */
export function dressed(trade) {
  const k = ALL.findIndex(({ name }) => name.toLowerCase() === trade);
  if (k < 0) return null;
  const { worn, left, right } = outfit(k);
  const solid = new Solid();
  for (const [part, { points }] of [[undefined, worn], [TRADE_LEFT, left], [TRADE_RIGHT, right]])
    for (let at = 0; at < points.length; at += 3 * CORNER) {
      const head = (points[at + 1] + points[at + CORNER + 1] + points[at + 2 * CORNER + 1]) / 3 > COLLAR;
      for (let n = at; n < at + 3 * CORNER; n += CORNER) {
        const wide = part === undefined ? SLIM : 1;
        solid.points.push(points[n] * wide, points[n + 1], points[n + 2] * wide * (part === undefined && !head ? 0.85 : 1), ...points.slice(n + 3, n + CORNER - 1), part ?? (head ? HAT : BODY));
      }
    }
  return solid;
}

/** And what a clan has besides its build: nothing on the head or in the hands, since those tell the trade. */
export const BUILDS = [
  null,
  () => new Solid().part(BODY).turned([[0.37, 0.05], [0.33, 0.3], [0.24, 0.54], [0.2, 0.58]], "#3b3348", { sides: 10, deep: 0.8 }),
  () => new Solid().part(HAT).ball([0, 0.56, 0.17], [0.19, 0.22, 0.12], "#f0dcc0", { sides: 9, rows: 6 }),
];
