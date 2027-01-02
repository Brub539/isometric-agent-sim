// The dead: people and animals that lie where they fell and rot in stages, whoever carries one away, and graves.
// A body goes pale, swells and turns green, sinks in and turns brown, and ends as bones. Flies and a green haze say
// from afar that one should keep away.

import { boar, cow, hunter } from "./animals.js";
import { family, person as nameOf } from "./calling.js";
import { Model, Rows } from "./gl.js";
import { RISE } from "./land.js";
import { LONG } from "./measures.js";
import { ADULT, ANIMALS, DEATHS } from "./names.js";
import { stature } from "./moves.js";
import { CORNER } from "./lighter.js";
import { Solid, own, programs } from "./solids.js";
import { chance, clamp, mix, rgb } from "./theme.js";

const WIDE = 16;
export const A_PERSON = 4; // a body that is no animal's, as in the engine
export const NOBODY = 255;
/** How many a room below holds, as in the engine. */
const LIE_BELOW = 6;
/** How far a body has rotted where a stage begins, as in the engine. */
const [SWELLS, SINKS, BARE] = [0.12, 0.35, 1];
const ASHEN = [150, 146, 146];
const [GREEN, BROWN] = [[0.44, 0.44, 0.37], [0.36, 0.31, 0.23]];
const DULL = [0.74, 0.66, 0.5]; // what bones turn to
const HAZE = [0.66, 0.7, 0.48];
const SMELLS = 0.08; // from which on a body has flies about it
const RISES = 3.2; // seconds that a breath of haze takes
const BONES = 20; // pixels to a tile from which on bones are drawn
const [SHOWN, HAZED] = [12, 18]; // and the dead, who are no more than a speck before that, and the haze over them
const HIGH = 0.86; // of whoever carries a body: how high it lies

const DUSTY = 0.45; // how much of the colour of the ground they have
/** How a body changes: wider, flatter, and how much of the last colour. */
const SHAPE = `
uniform sampler2D ground;
uniform vec2 size; // of the land, in tiles
layout(location = 6) in vec4 state; // how swollen, how high it still is, how much of its new colour, of a rope: 1
layout(location = 7) in vec4 turns; // that colour
void main() {
  vec3 p = point * vec3(state.x, state.y * state.x, mix(1.0, state.x, 0.3));
  settle(p, facing, visible(spot.w, 7.0));
  tone = mix(tone, turns.rgb * (0.75 + 0.5 * tone.g), state.z);
  // Dust settles on them: they are not what one should see first in a village.
  tone = mix(tone, texture(ground, spot.xz / size).rgb * 0.8, ${DUSTY});
}`;

/** Flies go around, each in its own way. */
const FLIES = `
void main() {
  float a = time * (3.0 + part) + part * 2.1 + dress.w, b = time * (2.2 + 0.6 * part) + part;
  vec3 p = point + vec3(0.42 * sin(a) + 0.1 * sin(b * 2.3), 0.38 + 0.2 * sin(b), 0.42 * cos(a * 0.9));
  settle(p, facing, spot.w);
}`;

const BREATH = `
layout(location = 6) in vec4 age; // how old, from 0 to 1, and how strong
void main() {
  vec3 p = point * (0.35 + 0.75 * age.x);
  p.y += 1.5 * age.x;
  p.x += 0.25 * sin(age.x * 5.0 + dress.w);
  settle(p, facing, visible(spot.w, 11.0));
  fade = 1.0 - age.y * smoothstep(0.0, 0.2, age.x) * (1.0 - age.x);
}`;

const GRAVE = "void main() { settle(point, facing, visible(spot.w, 6.0)); }";

/** The same solid turned: `turn` says where a point or a direction goes, `by` how far it moves. */
function laid(solid, turn, [x, y, z]) {
  const { points } = solid;
  for (let at = 0; at < points.length; at += CORNER) {
    const [p, n] = [turn(points.slice(at, at + 3)), turn(points.slice(at + 3, at + 6))];
    points.splice(at, 6, p[0] + x, p[1] + y, p[2] + z, ...n);
  }
  return solid;
}
const back = ([x, y, z]) => [x, z, -y];
const side = ([x, y, z]) => [-y, x, z];

function man() {
  const [cloth, skin, hair, shoe] = [own("#ffffff"), "#b9b4ae", "#6f6862", "#4a4540"];
  const solid = new Solid().turned([[0.235, 0.14], [0.262, 0.17], [0.22, 0.33], [0.13, 0.535], [0.06, 0.56]], cloth, { sides: 8, deep: 0.8 });
  solid.ball([0, 0.745, 0.01], [0.235, 0.235, 0.22], skin, { sides: 9, rows: 6 }).ball([0, 0.765, -0.022], [0.252, 0.246, 0.236], hair, { sides: 9, rows: 4, to: 0.52 });
  for (const s of [-1, 1]) {
    solid.rod([s * 0.1, 0.18, 0], [s * 0.15, -0.04, 0.02], [0.065, 0.055], "#6a6058", { sides: 5, caps: false }).ball([s * 0.16, -0.06, 0.05], [0.065, 0.055, 0.1], shoe, { sides: 6, rows: 3 });
    solid.rod([s * 0.17, 0.47, 0], [s * 0.33, 0.27, 0.02], [0.065, 0.05], cloth, { sides: 5, caps: false }).ball([s * 0.35, 0.24, 0.03], [0.065, 0.065, 0.065], skin, { sides: 6, rows: 4 });
    solid.rod([s * 0.085 - 0.04, 0.71, 0.222], [s * 0.085 + 0.04, 0.705, 0.222], [0.012, 0.012], "#2a2230", { sides: 4 }); // its eyes are shut
  }
  return laid(solid, back, [0, 0.2, 0.5]);
}

const BONE = "#efe8d6";
const PIT = "#4a4038";
const HORN = "#cdbf9e"; // on a grave: old and dull, for a village has many
const stick = (solid, a, b, r, tone = BONE) => solid.rod(a, b, [r, r], tone, { sides: 4, caps: false });

/** Bones lie flat: a skull, a back with ribs, and limbs. */
function skeleton(beastly) {
  const solid = new Solid();
  const [skull, neck, hip] = beastly ? [0.52, 0.36, -0.34] : [-0.42, -0.24, 0.16];
  const on = Math.sign(hip - neck);
  solid.ball([0, 0.1, skull], beastly ? [0.09, 0.09, 0.17] : [0.15, 0.14, 0.15], BONE, { sides: 7, rows: 5 });
  for (const s of [-1, 1]) solid.ball([s * 0.055, 0.2 - (beastly ? 0.03 : 0), skull + (beastly ? 0.02 : 0.02)], [0.035, 0.03, 0.04], PIT, { sides: 5, rows: 3 });
  stick(solid, [0, 0.06, neck], [0, 0.06, hip], 0.028);
  for (let k = 0; k < 4; k++) {
    const z = neck + on * (0.06 + 0.085 * k);
    const r = 0.17 - 0.018 * k;
    for (const s of [-1, 1]) {
      stick(solid, [0, 0.07, z], [s * r, 0.15, z + on * 0.02], 0.018);
      stick(solid, [s * r, 0.15, z + on * 0.02], [s * r * 1.15, 0.02, z + on * 0.03], 0.015);
    }
  }
  if (beastly) {
    for (const [z, x] of [[0.3, 0.45], [0.18, 0.4], [-0.28, 0.45], [-0.38, 0.38]]) stick(solid, [0.04, 0.05, z], [x, 0.03, z + 0.06], 0.022);
    return solid;
  }
  for (const s of [-1, 1]) {
    stick(solid, [s * 0.14, 0.05, neck], [s * 0.33, 0.03, neck + 0.3], 0.022);
    stick(solid, [s * 0.07, 0.05, hip], [s * 0.15, 0.03, hip + 0.38], 0.026);
  }
  return solid;
}

/** An animal's body that was opened and closed again around somebody: cords hold it. */
function bound(solid) {
  for (const z of [-0.2, 0, 0.2]) solid.rod([0, 0.46, z - 0.02], [0, 0.46, z + 0.02], [0.2, 0.2], "#f0dfae", { sides: 10 });
  return laid(solid, side, [0.46, 0.17, 0]);
}

/** Earth over a body. A plain grave has a bare stone; one with an animal its horns, and grass that grows. */
export function mound(safe) {
  const solid = new Solid().ball([0, -0.02, 0], [0.3, 0.2, 0.52], safe ? "#6f5a36" : "#5d4738", { sides: 10, rows: 3, to: 0.5 });
  if (!safe) {
    solid.box([-0.15, 0, -0.62], [0.15, 0.42, -0.53], "#8d8b8c");
    return solid.ball([0, 0.42, -0.575], [0.15, 0.1, 0.045], "#8d8b8c", { sides: 8, rows: 2, to: 0.5 });
  }
  solid.rod([0, 0, -0.56], [0, 0.42, -0.58], [0.045, 0.035], "#8a6a45", { sides: 5 });
  for (const s of [-1, 1]) {
    stick(solid, [0, 0.38, -0.58], [s * 0.2, 0.58, -0.6], 0.025, HORN);
    stick(solid, [s * 0.2, 0.58, -0.6], [s * 0.17, 0.78, -0.56], 0.02, HORN);
    stick(solid, [s * 0.13, 0.51, -0.59], [s * 0.05, 0.66, -0.54], 0.016, HORN);
  }
  for (const [x, z, h] of [[-0.12, 0.2, 0.16], [0.1, 0.05, 0.2], [0, 0.33, 0.14], [-0.08, -0.15, 0.18], [0.15, -0.25, 0.15], [0.02, -0.02, 0.17]])
    for (const a of [-0.05, 0, 0.05]) solid.rod([x, 0.1, z], [x + a, 0.14 + h, z + a / 2], [0.022, 0], "#79a94f", { sides: 3, caps: false });
  return solid;
}

/** Stones that close the place of somebody who lies in a room below, against a wall. */
function cairn() {
  const solid = new Solid();
  const greys = ["#9b948a", "#b0a99d", "#857e76"];
  for (const [x, z, r, k] of [[-0.09, 0, 0.085, 0], [0.08, 0.02, 0.09, 1], [0, 0.06, 0.08, 2], [-0.03, 0, 0.075, 1]]) solid.ball([x, k === 1 && x < 0 ? 0.13 : 0.05, z], [r, r * 0.8, r], greys[k], { sides: 6, rows: 3 });
  return solid;
}

/** A pole with antlers by the way in to a burial cave. */
function pole() {
  const solid = new Solid().rod([0, 0, 0], [0, 0.62, 0], [0.05, 0.038], "#8a6a45", { sides: 6 });
  for (const s of [-1, 1]) {
    stick(solid, [0, 0.56, 0], [s * 0.2, 0.76, 0], 0.028, HORN);
    stick(solid, [s * 0.2, 0.76, 0], [s * 0.17, 0.97, 0.03], 0.022, HORN);
    stick(solid, [s * 0.12, 0.68, 0], [s * 0.05, 0.84, 0.04], 0.018, HORN);
  }
  return solid;
}

const fly = () => {
  const solid = new Solid();
  for (let k = 1; k <= 6; k++) solid.part(k).ball([0, 0, 0], [0.018, 0.014, 0.022], "#17140f", { sides: 4, rows: 2 });
  return solid;
};

/** How much a body smells, from 0 to 1, as in the engine. */
const smell = (rot) => clamp((rot - SWELLS) / 0.18) * clamp((BARE - rot) / 0.3);

/** What a body of `rot` looks like. */
function looks(rot) {
  const swells = clamp((rot - SWELLS) / (SINKS - SWELLS));
  const sinks = clamp((rot - SINKS) / (BARE - SINKS));
  const colour = GREEN.map((c, k) => c + (BROWN[k] - c) * clamp(sinks * 1.6));
  return { state: [1 + 0.16 * swells * (1 - sinks) - 0.06 * sinks, 1 - 0.55 * sinks, 0.5 * swells + 0.38 * sinks, 0], colour };
}

export class Bodies {
  constructor(gl) {
    this.gl = gl;
    const kind = (solid, shape = SHAPE, how = {}) => ({ programs: programs(gl, shape, how), model: new Model(gl, solid, WIDE), rows: new Rows(WIDE) });
    this.whole = [laid(hunter(), side, [0.46, 0.15, 0]), laid(cow(), side, [0.46, 0.15, 0]), laid(boar(), side, [0.46, 0.15, 0]), laid(boar(), side, [0.46, 0.15, 0]), man()].map((solid) => kind(solid));
    this.bones = [kind(skeleton(true)), kind(skeleton(false))];
    this.bound = [hunter(), cow(), boar()].map((solid) => kind(bound(solid)));
    this.graves = [kind(mound(false), GRAVE), kind(mound(true), GRAVE)];
    [this.cairns, this.poles] = [kind(cairn(), GRAVE), kind(pole(), GRAVE)];
    this.flies = kind(fly(), FLIES);
    const puff = new Solid();
    for (const [x, y, z, r] of [[0, 0, 0, 0.5], [0.4, -0.1, 0.15, 0.36], [-0.35, 0.05, 0.25, 0.38]]) puff.ball([x, y, z], [r, r * 0.8, r], own(), { sides: 7, rows: 4 });
    this.haze = kind(puff, BREATH, { veils: true });
    this.solid = [...this.whole, ...this.bones, ...this.bound, ...this.graves, this.cairns, this.poles];
  }

  gather(view) {
    const { now, land, camera, moves } = view;
    for (const { rows } of [...this.solid, this.flies, this.haze]) rows.clear();
    const { bodies } = now;
    const close = 1 / (camera.pixel * camera.now.far);
    const near = close > BONES;
    this.rooms(view);
    for (let b = 0; b < (bodies?.what.length ?? 0); b++) {
      const what = bodies.what[b];
      if (what === NOBODY || bodies.below?.[b] >= 0) continue;
      const by = bodies.by[b];
      const beneath = by >= 0 ? view.beneath(by) : null;
      if (beneath && !beneath.seen) continue;
      const [x, y] = beneath ? [beneath.x, beneath.y] : by >= 0 && moves.bodies[by] ? moves.place(by) : view.room.clear(bodies.x[b], bodies.y[b], 0.2);
      if (!camera.sees(x, y) || (close < SHOWN && by < 0 && !bodies.buried[b])) continue;
      const rot = bodies.rot[b];
      const wrapped = bodies.within[b] !== NOBODY;
      const kind = wrapped ? bodies.within[b] : what;
      const size = kind === A_PERSON ? stature(ADULT, 0.5) * Math.min(1.15, Math.cbrt(bodies.size[b])) : LONG[kind] * (wrapped ? 1.15 : 0.5 + 0.5 * Math.min(1, bodies.size[b]));
      const heading = by >= 0 ? moves.bodies[by].heading + Math.PI / 2 : chance(bodies.uid[b], 5) * 6.28;
      const up = by >= 0 ? HIGH * stature(now.age[by], now.size[by]) : 0;
      const ground = beneath ? beneath.high : land.at(x, y);
      if (bodies.buried[b]) {
        // Where the ground was set aside they lie in rows, each in the middle of its square.
        const [u, v, turn] = now.rest?.[bodies.tile[b]] ? [...land.centre(bodies.tile[b]), 0.12 * (chance(bodies.uid[b], 5) - 0.5)] : [x, y, heading];
        this.graves[wrapped ? 1 : 0].rows.add(u, ground, v, 0.5 + 0.3 * Math.min(1, Math.cbrt(bodies.size[b])), 1, 1, 1, turn, ...Array(8).fill(0));
        continue;
      }
      const digs = by < 0 ? bodies.grave[b] : 0;
      const pale = what === A_PERSON ? mix(rgb(view.groups.colour(this.group(view, bodies.house[b]))), ASHEN, 0.45).map((c) => c / 255) : [1, 1, 1];
      if (rot >= BARE) {
        if (!near) continue;
        // Old bones sink into the ground, and sooner where many walk.
        const sunk = (0.04 + 0.12 * clamp((rot - 1.6) * 2.5) + 0.16 * (by >= 0 ? 0 : view.press.at(x, y))) * size;
        this.bones[what === A_PERSON ? 1 : 0].rows.add(x, ground + up - sunk, y, size, 1, 1, 1, heading, 1, 1, 0.45, 0, ...DULL, 0);
      } else {
        const { state, colour } = looks(rot);
        (wrapped ? this.bound : this.whole)[kind].rows.add(x, ground + up - 0.2 * digs, y, size, ...pale, heading, ...state, ...colour, 0);
      }
      if (digs > 0) this.graves[0].rows.add(x + 0.45, ground, y, 0.2 + 0.25 * digs, 1, 1, 1, heading, ...Array(8).fill(0));
      const strong = smell(rot) * (wrapped ? 0.35 : 1) * (kind === A_PERSON ? 1 : 0.6);
      if (strong < SMELLS || close < HAZED) continue;
      if (!camera.distant) this.flies.rows.add(x, ground + up, y, 1, 1, 1, 1, b, ...Array(8).fill(0));
      for (const k of [0, 0.5]) {
        const age = (moves.time / RISES + chance(bodies.uid[b], 6) + k) % 1;
        this.haze.rows.add(x, ground + up + 0.1, y, 0.5, ...HAZE, b + 3 * k, age, 0.5 * strong, 0, 0, 0, 0, 0, 0);
      }
    }
    for (const { model, rows } of this.solid) model.load(rows, camera);
    this.flies.model.load(this.flies.rows);
    this.haze.model.load(this.haze.rows);
  }

  /** Those who lie below: a pole by the way in, and where the island is cut open the stones over each of them. */
  rooms({ now: { bodies }, land, camera, stack }) {
    const many = new Map();
    for (let b = 0; b < (bodies?.what.length ?? 0); b++) {
      const room = bodies.below?.[b] ?? -1;
      if (bodies.what[b] === NOBODY || room < 0) continue;
      const k = many.get(room) ?? 0;
      many.set(room, k + 1);
      const [x, y] = land.centre(bodies.tile[b]);
      if (!k && camera.sees(x, y)) this.poles.rows.add(x + 0.36, land.at(x + 0.36, y + 0.3), y + 0.3, 1, 1, 1, 1, 0.3, ...Array(8).fill(0));
      if (!stack?.on) continue;
      const [t, z] = stack.place(room);
      if (z > stack.cut || !stack.cuts(t) || stack.top(t).high !== z) continue;
      const [u, v] = land.centre(t);
      const at = (k / LIE_BELOW + 1 / 12) * 2 * Math.PI;
      this.cairns.rows.add(u + 0.32 * Math.cos(at), z * RISE + 0.02, v + 0.32 * Math.sin(at), 0.9, 1, 1, 1, -at, ...Array(8).fill(0));
    }
  }

  /** The colours in which the family of the dead goes about: those of any of them who lives. */
  group({ now }, house) {
    if (this.now !== now) Object.assign(this, { now, known: new Map() });
    if (!this.known.has(house)) this.known.set(house, now.group[now.kin.findIndex((kin, i) => kin === house && now.energy[i] > 0)] ?? -1);
    return this.known.get(house);
  }

  draw(scene) {
    for (const { programs: pair, model } of scene.shading ? this.solid : [...this.solid, this.flies]) {
      if (!model.copies) continue;
      (scene.shading ? pair.shade : pair.lit).use({ ...scene, snowy: 0 });
      model.draw(scene);
    }
  }

  /** Call after everything that is solid. */
  veil(scene) {
    const { gl } = this;
    const { programs: pair, model } = this.haze;
    if (!model.copies) return;
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    pair.lit.use({ ...scene, snowy: 0 });
    model.draw();
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }
}

/** The dead that lie about or are in the ground on tile t. */
const lying = ({ bodies }, t) => (bodies ? Array.from(bodies.what.keys()).filter((b) => bodies.what[b] !== NOBODY && bodies.by[b] < 0 && !(bodies.below?.[b] >= 0) && bodies.tile[b] === t) : []);

const STAGE = [[BARE, "Bare bones"], [SINKS, "Rotting"], [SWELLS, "Swollen"], [0, "Fresh"]];

/** The burial cave that one gets to from tile t, or that lies there where the island is cut open, as lines to read, or null. */
export function aboutVault({ bodies }, t, room = null) {
  if (!bodies?.below) return null;
  const all = [...bodies.what.keys()].filter((b) => bodies.what[b] !== NOBODY && bodies.below[b] >= 0 && (room === null ? bodies.tile[b] === t : bodies.below[b] === room));
  if (!all.length) return null;
  const plain = all.filter((b) => bodies.within[b] === NOBODY).length;
  const [who, lie] = all.length === 1 ? ["One of the dead", "lies"] : [`${all.length} of the dead`, "lie"];
  return [`${all.length} dead lie here`.replace("1 dead lie", "1 dead lies"), plain ? "Can make people ill" : "Safely buried"];
}

/** What lies dead on tile t or fouls the ground there, as lines to read, or null. */
export function aboutDead(now, t) {
  const all = lying(now, t);
  const b = all.find((k) => now.bodies.what[k] === A_PERSON) ?? all[0];
  const foul = now.foul?.[t] ?? 0;
  if (b === undefined && foul < 0.05 && now.rest?.[t]) return ["Burial ground"];
  if (b === undefined) return foul >= 0.05 ? [foul >= 0.25 ? "Foul ground" : "Healing ground", "Can make people ill"] : null;
  const { what, uid, house, ill, rot, within, buried } = now.bodies;
  const beast = (kind) => (ANIMALS[kind]?.[0].toLowerCase() ?? "animal");
  const who = what[b] === A_PERSON ? `${nameOf(uid[b])} ${family(house[b])}` : `a ${beast(what[b])}`;
  if (buried[b]) return [`Grave of ${who}`, within[b] !== NOBODY ? "Safely buried" : "Fouls the ground"];
  const stage = STAGE.find(([from]) => rot[b] >= from)[1];
  return [`The body of ${who}`, `${stage}${within[b] !== NOBODY ? `, laid in a ${beast(within[b])}'s body` : ""}${ill[b] ? `, died of ${DEATHS[6]}` : ""}`, ...(rot[b] < BARE && rot[b] >= SWELLS ? ["Can make people ill"] : [])];
}

/** How many are ill, lie dead and how much ground is fouled, to read. */
export function health(now) {
  const count = (list, fits) => list?.reduce((n, v, k) => n + (fits(v, k) ? 1 : 0), 0) ?? 0;
  const ill = count(now.sick, (v, i) => v > 0 && now.energy[i] > 0);
  const beasts = count(now.asick, (v, a) => v > 0 && now.afood[a] > 0);
  const dead = now.bodies ? count(now.bodies.what, (v, b) => v === A_PERSON && !now.bodies.buried[b] && now.bodies.rot[b] < BARE) : 0;
  const foul = count(now.foul, (v) => v >= 0.25);
  return { ill, beasts, dead, foul };
}
