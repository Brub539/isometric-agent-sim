// What is where inside of a building: the fire, the beds, what is kept there, and a place for everybody that is clear
// of all of it. Only measures, nothing is drawn here: see insides.js. A room is seen from before its door: x runs to the
// right, z towards the door, and its middle is at 0. All lengths are in tiles.

import { GROWN as TALL } from "./measures.js";

export const GROWN = 0.62; // height of the body that beds, tables and ways are made for, before a room's scale
export const GIRTH = 0.29; // of its height: from its middle to its side
/** How large people and things are inside: nobody would find a bed in a hut that is one tile wide. */
export const SCALE = { screen: 0.6, hut: 0.52, house: 0.68, granary: 0.7, smithy: 0.85, tower: 0.85, center: 0.85 };
/** And by day, when there are fewer beds in the way. */
const BY_DAY = { hut: 0.64, house: 0.82 };
const LARGEST = 1.11; // how much taller than most the tallest are
/** How large people are drawn in a room of this scale, next to outdoors. */
export const bodily = (scale) => Math.min(1, (scale * GROWN) / (TALL * LARGEST));
export const BED = [0.42, 0.68]; // across and along, for a body at full size
const LOW = 0.07; // how high one lies on a low bed, at full size
export const TIER = 0.52; // and how much higher on the one over it
const [BACK, LEFT, RIGHT] = [0, Math.PI / 2, -Math.PI / 2]; // what stands along a wall looks away from it
const HEAD = Math.PI / 2; // somebody lying with the head at the left end, seen from before the bed

/** A room that is being furnished: `things` are drawn, `blocks` are in the way, and `spots` is where people can be. */
class Room {
  constructor(kind, half, round = 0, scale = SCALE[kind]) {
    Object.assign(this, { kind, scale, half, round, things: [], blocks: [], beds: [], spots: [], hearth: null, floor: 0 });
  }

  /** `size`, across and deep at full size, is the ground that it takes; without it one can walk there. */
  put(what, x, z, turn = 0, { size, y = 0, n = 1, more = 0, tone } = {}) {
    this.things.push({ what, x, z, y, turn, n, more, tone });
    if (!size) return this;
    const [w, d] = size.map((v) => (v * this.scale) / 2);
    const across = Math.abs(Math.cos(turn)) > 0.7;
    this.blocks.push({ x, z, w: across ? w : d, d: across ? d : w, what });
    return this;
  }

  /** A bed along a wall that is behind it, or two or three of them one over the other. */
  bed(x, z, turn, tiers = 1) {
    this.put(["", "bed", "bunk", "tower"][tiers], x, z, turn, { size: [BED[1], BED[0]] });
    const at = { x, z, turn: turn + HEAD, looks: turn, thing: this.things.length - 1, tier: 0 };
    this.beds.push({ ...at, high: LOW * this.scale });
    for (let tier = 1; tier < tiers; tier++) this.upper = [...(this.upper ?? []), { ...at, high: (LOW + TIER * tier) * this.scale, tier }];
    return this;
  }

  /** Somewhere to be on one's feet, or to sit: `looks` at a point. `for`, in `more`, says for whom it is: see roles.js. */
  spot(x, z, [u, v], sits = false, more = {}) {
    this.spots.push({ x, z, looks: Math.atan2(u - x, v - z), sits, high: 0, for: "", ...more });
    return this;
  }

  /** Where somebody can lie on the floor, on a mat that is rolled out when it is needed. `turn` is where the feet are. */
  mat(x, z, turn, more = {}) {
    this.beds.push({ x, z, turn, looks: 0, high: LOW * 0.5 * this.scale, mat: true, ...more });
    return this;
  }

  /** What keeps people out without being a thing: a wall, or what is part of the building itself. */
  block(what, x0, x1, z0, z1) {
    this.blocks.push({ x: (x0 + x1) / 2, z: (z0 + z1) / 2, w: (x1 - x0) / 2, d: (z1 - z0) / 2, what });
    return this;
  }

  done() {
    this.beds.push(...(this.upper ?? []));
    // Which places can't be used at the same time, because whoever is in one would be in the way of the other.
    const along = GROWN * this.scale;
    const all = [...this.beds.map((b) => [-0.3, -0.1, 0.1, 0.3].map((k) => [b.x + k * along * Math.sin(b.turn), b.z + k * along * Math.cos(b.turn)])), ...this.spots.map((p) => [[p.x, p.z]])];
    const level = (k) => { const p = this.beds[k] ?? this.spots[k - this.beds.length]; return (p.floor ?? 0) + (p.tier ?? 0); };
    this.clashes = all.map((a, k) => new Set(all.map((_, n) => n).filter((n) => n !== k && level(n) === level(k) && a.some(([x, z]) => all[n].some(([u, v]) => Math.hypot(x - u, z - v) < 1.5 * GIRTH * along)))));
    return this;
  }
}

/** Round, as wide as its square lets it be while it is open. `r`: to the inside of its walls. By day it is a place around a
 * fire, with one bed and the two things that count; by night it is full of beds. */
function hut(r, has) {
  const room = new Room("hut", [r, r], r, has.night || has.many ? SCALE.hut : BY_DAY.hut);
  const s = room.scale;
  room.hearth = { x: 0, z: 0, size: has.night ? 0.2 : 0.25 };
  room.put("hearth", 0, 0, 0, { size: [0.34, 0.34] });
  if (has.night) {
    const [off, tiers] = [0.187 + (BED[0] * s) / 2, Math.min(3, Math.ceil((has.sleepers - 1) / 3) || 1)]; // one more sleeps on the floor
    [[0, -off, BACK], [-off, 0.03, LEFT], [off, 0.03, RIGHT]].slice(0, Math.max(1, has.sleepers)).forEach(([x, z, turn]) => room.bed(x, z, turn, tiers));
    room.spot(-0.1, 0.205, [0, 0], true, { for: "eats tends rests talks" }).spot(0.1, 0.205, [0, 0], true, { for: "eats rests talks" }).spot(0, 0.36, [0, 0], false, { for: "stores makes" });
    room.mat(0, 0.3, HEAD);
    return room.done();
  }
  if (has.many) {
    // So many at once leave room for nothing else: they sit in a ring around the fire, open towards the door.
    for (let k = -4.5; k < 5; k++) room.spot(0.355 * Math.sin(Math.PI + k * 0.575), 0.355 * Math.cos(Math.PI + k * 0.575), [0, 0], true, { for: "eats rests talks" });
    return room.done();
  }
  const kept = goods(has);
  const large = (what, n, tone, x, z) => room.put(what, x, z, Math.atan2(-x, -z), { size: [0.22, 0.22], n, tone });
  const corners = [[-0.315, -0.24], [0.315, -0.24]];
  if (has.store) [[0, -0.33], ...corners].slice(0, kept.length).forEach((at, k) => large(kept[k][0], kept[k][1], kept[k][3], ...at));
  else {
    room.bed(0, -0.265, BACK);
    corners.slice(0, kept.length).forEach((at, k) => large(kept[k][0], kept[k][1], kept[k][3], ...at));
  }
  room.spot(-0.3, 0.03, [0, 0], true, { for: "makes talks tends" }).spot(0.3, 0.03, [0, 0], true, { for: "eats rests talks" });
  room.spot(-0.225, 0.25, [0, 0], true, { for: "eats rests talks" }).spot(0.225, 0.25, [0, 0], true, { for: "eats rests talks" }).spot(0, 0.335, [0, 0], false, { for: "stores waits" });
  return room.done();
}

/** What a home keeps at hand, the food first. Its barrels and the rest of its food stand outside, see food.js: what it is, how much of it from 0 to 1, more about it, and its colour. */
function goods({ food, look, jars, herbs, store }) {
  const all = [];
  if (store) for (let k = 12; k < Math.min(30, food); k += 6) all.push(["basket", Math.min(1, (food - k) / 6), 0, look]);
  if (food > 0.05) all.push(["basket", Math.min(1, food / 6), 0, look]);
  if (jars > 0) all.push([jars > 1 ? "kettle" : "pot", 1, 0]);
  if (herbs > 0) all.push(["herbs", 1, 0]);
  if (food > 6) all.push(["basket", Math.min(1, (food - 6) / 6), 0, look]);
  return all;
}

/** A house. By day a family has the table in the middle, a fireplace under the chimney, a bed and what it keeps. By night
 * the table makes way, and beds stand along the walls. */
function house([w, d], has, chimney) {
  const room = new Room("house", [w, d], 0, has.night || has.many ? SCALE.house : BY_DAY.house);
  const s = room.scale;
  const [wide, long] = [BED[0] * s, BED[1] * s];
  room.hearth = { x: chimney, z: -d + 0.2 * s, size: has.night ? 0.24 : 0.28 };
  room.put("fireplace", chimney, -d + 0.17 * s, BACK, { size: [0.46, 0.34] });
  const kept = goods(has);
  const large = (free) => free.slice(0, kept.length).forEach((at, k) => room.put(kept[k][0], ...at, { size: [0.26, 0.26], n: kept[k][1], tone: kept[k][3] }));
  if (has.night) {
    const side = (x, k) => [x, -d + wide + 0.03 + long / 2 + k * (long + 0.02), x < 0 ? LEFT : RIGHT];
    const [l, r] = [-w + wide / 2 + 0.005, w - wide / 2 - 0.005];
    const places = [side(l, 0), [-w + wide + 0.02 + long / 2, -d + wide / 2 + 0.005, BACK], side(l, 1), side(r, 0), side(r, 1)];
    // Ten in beds, and in a house that is full the others on the floor between them.
    const wants = Math.max(1, Math.min(10, has.sleepers));
    const many = wants > 6 ? Math.min(5, Math.ceil(wants / 2)) : Math.min(3, wants);
    places.slice(0, many).forEach((place, k) => room.bed(...place, 1 + (wants > many + k ? 1 : 0)));
    large([[w - 0.09, -d + 0.1, RIGHT]]);
    room.spot(chimney - 0.07, -d + 0.385, [chimney, -d], true, { for: "tends rests eats" });
    for (const [x, z] of [[-0.12, 0.02], [0.14, 0.02], [0, 0.45]]) room.spot(x, z, [0, 0.2], false, { for: "stores" });
    for (const z of [0.4, -0.08]) for (const x of [0, -0.24, 0.24]) if (z > 0 || x < 0.2) room.mat(x, z, 0);
    return room.done();
  }
  // Seats around the table, three on a side if the family is a large one.
  const [half, deep] = [0.21 * s, 0.15 * s];
  const reach = GIRTH * GROWN * s;
  room.put("trestle", 0, 0.12, 0, { size: [0.42, 0.3] });
  const seats = has.many ? [-0.25, 0, 0.25] : [-1.03 * reach, 1.03 * reach];
  for (const k of [1, -1]) for (const x of seats) room.spot(x, 0.12 + k * (deep + 0.87 * reach), [x, 0.12], true, { for: k > 0 ? "eats talks rests" : "eats makes talks", piece: [x * 0.8, 0.3 * s, 0.12 + k * 0.05] });
  if (!has.many) for (const k of [-1, 1]) room.spot(k * (half + 1.02 * reach), 0.1, [0, 0.12], true, { for: k > 0 ? "rests talks tends" : "talks makes" });
  if (!has.store) room.bed(-w + long / 2 + 0.005, -d + wide / 2 + 0.005, BACK);
  large([[w - 0.11, d - 0.11, RIGHT], [-w + 0.11, d - 0.11, LEFT], ...(has.store ? [[-w + 0.13, -d + 0.13, BACK], [-w + 0.4, -d + 0.12, BACK], [-w + 0.12, -d + 0.42, LEFT]] : [])]);
  for (const [x, z] of [...(has.store ? [] : [[-0.49, -0.17]]), [0.49, 0.33], [-0.49, 0.33]]) room.spot(x, z, [0, 0.12], false, { for: "stores waits" });
  return room.done();
}

/** A smithy: everybody has something to do there, at the anvil, at the fire, or with what is on the rack. The smith has the first place. */
function smithy([w, d], { coal, points, blades }) {
  const room = new Room("smithy", [w, d]);
  const s = room.scale;
  const [fx, fz] = [-w + 0.31 * s + 0.02, -d + 0.4 * s + 0.22];
  room.put("forge", fx, fz, BACK, { size: [0.62, 0.8], n: coal > 0 ? 1 : 0 });
  room.hearth = { x: fx, z: fz + 0.09, size: 0.2, high: 0.31 * s };
  room.put("bellows", fx + 0.38, fz - 0.24, LEFT, { size: [0.4, 0.22] });
  // The smith stands between the forge and the anvil, and looks over the counter at whoever came for a blade.
  const [ax, az] = [0.3, 0.07];
  room.put("anvil", ax, az, 0, { size: [0.36, 0.14] });
  room.put("tools", 0.34, -d + 0.01, BACK);
  room.put("trough", w - 0.12, -0.14, RIGHT, { size: [0.5, 0.26] });
  room.put("counter", 0.38, 0.32, 0, { size: [0.7, 0.22], n: Math.min(1, blades / 8) });
  if (points > 0) room.put("points", 0.6, 0.32, 0, { y: 0.34 * s, n: Math.min(1, points / 24) });
  if (coal > 0) room.put("coals", w - 0.19, -d + 0.15, 0, { size: [0.4, 0.34], n: Math.min(1, coal / 6) });
  room.spot(ax, az - 0.24, [ax, d], false, { for: "forges makes", piece: [ax, 0.3 * s, az] }).spot(fx + 0.05, fz + 0.5, [fx, -d], false, { for: "makes stores tends" });
  room.spot(0.2, 0.585, [0.2, 0], false, { for: "waits talks learns" }).spot(0.53, 0.585, [0.53, 0], false, { for: "waits talks" }).spot(-0.13, 0.5, [ax, 0], false, { for: "waits" });
  room.mat(-0.45, 0.55, 0);
  return room.done();
}

const BINS = 5;
/** A granary: bins along its walls that fill up one after the other, and mice where nobody comes by. */
function granary([w, d], { food, look, full, mice }) {
  const room = new Room("granary", [w, d]);
  Object.assign(room, { floor: 0.46, still: true });
  const places = [[-0.5, -d + 0.19, BACK], [0, -d + 0.19, BACK], [0.5, -d + 0.19, BACK], [-w + 0.19, 0.04, LEFT], [w - 0.19, 0.04, RIGHT]];
  places.forEach((place, k) => room.put("bin", ...place, { size: [0.68, 0.5], n: Math.min(1, Math.max(0, full * BINS - k)), tone: food > 0 ? look : 0 }));
  for (let k = 0; k < Math.ceil(4 * mice); k++) room.put("mouse", [-0.1, 0.16, 0.05, -0.2][k], [0.1, 0.24, -0.16, 0.36][k], k * 2.1);
  room.spot(-0.17, 0.02, [-0.17, -d], false, { for: "stores" }).spot(0.17, 0.02, [0.17, -d], false, { for: "stores" }).spot(0, 0.36, [0, -d]).spot(-0.34, 0.5, [0, -d]).spot(0.34, 0.5, [0, -d]);
  for (const z of [0.6, 0.34]) for (const x of [-0.49, 0, 0.49]) room.mat(x, z, HEAD);
  room.mat(0, 0.08, HEAD).mat(0, -0.18, HEAD);
  return room.done();
}

/** The platform of a watchtower: the lookouts stand at its rails and look out. */
function tower([w, d], { floor }) {
  const room = new Room("tower", [w, d]);
  Object.assign(room, { floor, still: true });
  room.put("stool", -w + 0.14, d - 0.14, 0, { size: [0.2, 0.2] });
  room.mat(0, 0, HEAD).mat(0, -0.3, HEAD).spot(w - 0.2, 0.1, [9, 2]).spot(-w + 0.2, -0.12, [-9, -2]).spot(0, d - 0.3, [0, 9]);
  return room.done();
}

/** Behind a windbreak: three sleep on leaves, out of the wind, with the fire before them. */
function screen([w, d], has) {
  const room = new Room("screen", [w, d]);
  room.still = true;
  room.hearth = { x: 0, z: 0.24, size: 0.3 };
  room.put("hearth", 0, 0.24, 0, { size: [0.34, 0.34] });
  [[0, -0.3, BACK], [-0.25, 0.03, LEFT], [0.25, 0.03, RIGHT]].slice(0, Math.max(1, Math.min(3, has.sleepers))).forEach(([x, z, turn]) => {
    room.put("leaves", x, z, turn);
    room.beds.push({ x, z, turn: turn + HEAD, looks: turn, high: LOW * 0.6 * room.scale });
  });
  goods(has).slice(0, 1).forEach(([what, n, more, tone]) => room.put(what, 0.42, -0.35, 0, { n, more, tone }));
  room.spot(-0.22, 0.38, [0, 0.24], true).spot(0.22, 0.38, [0, 0.24], true).spot(0, 0.02, [0, 0.24], true);
  return room.done();
}

/** What stands in each room of a village center, as center.js makes it, and where people are in there. Each is called with
 * the middle of the room, `s` and `b` for a spot and something in the way, both counted from there. */
const PARTS = {
  hall(room, s, b) {
    b("fire", -0.3, 0.3, -0.3, 0.3);
    for (const k of [-1, 1]) {
      b("log", 1.38 * k - 0.09, 1.38 * k + 0.09, -0.42, 0.42);
      b("log", 0.72 * k - 0.26, 0.72 * k + 0.26, 0.58, 0.74);
    }
    b("board", -0.52, 0.52, -0.85, -0.76);
    b("drum", -1.64, -1.08, -0.9, -0.56);
    b("table", 1.08, 1.7, -0.84, -0.5);
    for (const x of [-0.72, 0.72]) s(x, 0.66, [0, 0], { sits: 0.09, for: "rests talks eats" });
    for (const z of [-0.18, 0.18]) for (const x of [-1.38, 1.38]) s(x, z, [0, 0], { sits: 0.1, for: "rests talks eats" });
    s(-0.24, -0.5, [-0.24, -1], { for: "hired waits" }), s(0.24, -0.5, [0.24, -1], { for: "hired waits" }), s(-0.62, 0.02, [0, 0]), s(0.62, 0.02, [0, 0]), s(-0.9, -0.38, [-1.4, -0.7]), s(0.84, -0.5, [1.3, -0.7], { for: "makes stores eats" });
  },
  office(room, s, b) {
    b("table", -0.38, 0.38, -0.2, 0.3);
    b("shelf", -0.82, -0.28, -0.9, -0.64);
    b("chest", 0.34, 0.84, -0.86, -0.54);
    s(0.05, -0.43, [0, 0.2], { sits: 0.17, for: "runs hires guards" }), s(-0.58, 0.12, [0, 0.1], { sits: 0.17, for: "runs hires guards" }), s(0.58, 0.12, [0, 0.1], { sits: 0.17, for: "runs hires talks" }), s(0, 0.56, [0, 0], { for: "hired waits" });
  },
  storeroom(room, s, b) {
    for (const [x, z] of [[-0.74, -0.7], [-0.36, -0.74], [0.02, -0.7], [-0.74, -0.3]]) b("barrel", x - 0.14, x + 0.14, z - 0.14, z + 0.14);
    b("shelf", 0.26, 0.84, -0.9, -0.62);
    for (const [x, z] of [[0.74, -0.3], [0.74, 0.02], [0.74, 0.34], [-0.76, 0.1], [-0.76, 0.42]]) b("sack", x - 0.08, x + 0.08, z - 0.08, z + 0.08);
    for (const [x, z, to] of [[0.02, -0.28, [0, -1]], [0.4, -0.02, [1, -0.1]], [-0.38, 0.22, [-1, 0.2]], [0.1, 0.5, [0, 0]]]) s(x, z, to, { for: "stores waits" });
  },
  workshop(room, s, b) {
    b("table", -0.7, 0.34, -0.5, -0.16);
    b("block", -0.04, 0.28, 0.26, 0.58);
    b("stone", 0.49, 0.83, -0.47, -0.13);
    b("wood", 0.5, 0.9, 0.3, 0.72);
    s(-0.2, 0.05, [-0.2, -0.4], { for: "makes forges", piece: [-0.2, 0.36, -0.26] }), s(0.66, 0.08, [0.66, -0.3], { for: "makes" }), s(-0.26, 0.5, [0.12, 0.42], { for: "makes learns" }), s(-0.62, 0.12, [-0.5, -0.4], { for: "makes learns waits", piece: [-0.55, 0.36, -0.26] });
  },
  loft(room, s, b) {
    for (const x of [-0.55, 0, 0.55]) {
      b("bed", x - 0.2, x + 0.2, -0.82, -0.06);
      room.beds.push({ ...room.at(x, -0.44), turn: 0, looks: 0, high: 0.12, floor: room.now.floor, part: room.now.kind });
    }
    b("chest", -0.8, -0.36, 0.48, 0.78);
    s(-0.1, 0.3, [0, -0.5]), s(0.22, 0.55, [0, 0]);
  },
  watch(room, s) {
    s(0, 0.42, [0, 9], { for: "guards" }), s(0.42, -0.1, [9, -1], { for: "guards" }), s(-0.42, -0.1, [-9, -1], { for: "guards" });
  },
};
const NAMES = ["hall", "office", "storeroom", "workshop", "", "loft", "watch", ""]; // by the numbers of parts.js
const [GAP, WALL] = [0.34, 0.1]; // half of the width of a door between two rooms, and how thick a wall is

/** The center of a village: all its rooms as one, so that people go from one to the next through the doors. `parts`: for each that
 * stands its kind, its middle, half its width, the height of its floor, and what keeps the village core if that is there. */
function center([w, d], { parts }) {
  const room = new Room("center", [w, d]);
  room.still = true;
  const ground = parts.filter((p) => p.floor === 0);
  const there = (x, z) => ground.some((p) => Math.abs(x - p.x) < p.w && Math.abs(z - p.z) < 1);
  for (const p of parts) {
    const at = (x, z) => ({ x: p.x + x, z: p.z + z });
    Object.assign(room, { at, now: p });
    const s = (x, z, [u, v], { sits = 0, piece, ...more } = {}) => {
      if (p.core && Math.hypot(x - p.core[0], z - p.core[1]) < 0.36) return;
      room.spot(p.x + x, p.z + z, [p.x + u, p.z + v], sits > 0, { high: sits, floor: p.floor, part: p.kind, ...more, ...(piece && { piece: [p.x + piece[0], piece[1], p.z + piece[2]] }) });
    };
    const b = (what, x0, x1, z0, z1) => p.floor === 0 && room.block(what, p.x + x0, p.x + x1, p.z + z0, p.z + z1);
    PARTS[NAMES[p.kind]]?.(room, s, b);
    if (p.floor) continue;
    if (p.core) b("core", p.core[0] - 0.2, p.core[0] + 0.2, p.core[1] - 0.2, p.core[1] + 0.2);
    // Its walls, with a door wherever there is another room behind them, and the one in front of the hall.
    for (let x = -p.w; x < p.w; x += 2)
      for (const side of [-1, 1]) {
        const door = there(p.x + x + 1, p.z + side * 1.5) || (side > 0 && !p.kind && x + 1 === 0) || (side > 0 && !p.kind && p.w === 2);
        const mid = side > 0 && !p.kind && !there(p.x + x + 1, p.z + 1.5) ? 0 : x + 1;
        const [z0, z1] = side < 0 ? [-1, -1 + WALL] : [1 - WALL, 1];
        if (!door) b("wall", x, x + 2, z0, z1);
        else for (const [a, c] of [[x, Math.min(x + 2, mid - GAP)], [Math.max(x, mid + GAP), x + 2]]) if (c > a) b("wall", a, c, z0, z1);
      }
    for (const side of [-1, 1]) {
      const [x0, x1] = side < 0 ? [-p.w, -p.w + WALL] : [p.w - WALL, p.w];
      if (!there(p.x + side * (p.w + 0.5), p.z)) b("wall", x0, x1, -1, 1);
      else for (const [a, c] of [[-1, -GAP], [GAP, 1]]) b("wall", x0, x1, a, c);
    }
  }
  const hall = ground.find((p) => !p.kind);
  if (hall) {
    const more = { floor: 0, part: 0 };
    for (const k of [-1, 1]) room.mat(hall.x + 1.68 * k, hall.z + 0.02, 0, more);
    for (const k of [-1, 1]) if (!(hall.core && k > 0)) room.mat(hall.x + 1.5 * k, hall.z + 0.7, HEAD, more);
    for (const k of [-1, 1]) room.mat(hall.x + 0.98 * k, hall.z + 0.18, 0, more);
  }
  return room.done();
}

const ROOMS = { hut, house, smithy, granary, tower, screen, center };
/** The inside of a building of that kind, for what it `has`. */
export const furnish = (kind, half, has, more) => ROOMS[kind](half, has, more);

const CELLS = 46; // squares along the longer side of a room, at most, in which a way through it is looked for
const FINE = 0.045; // tiles along the smallest of them
/** A way from one point of a room to another that is clear of what stands there: a few points, the last one the goal. */
export function way(room, [x0, z0], [x1, z1], reach) {
  const [w, d] = room.half;
  const cell = Math.max(FINE, (2 * Math.max(w, d)) / CELLS);
  const [nx, nz] = [Math.ceil((2 * w) / cell), Math.ceil((2 * d) / cell)];
  const square = (x, z) => Math.min(nz - 1, Math.max(0, Math.floor((z + d) / cell))) * nx + Math.min(nx - 1, Math.max(0, Math.floor((x + w) / cell)));
  const place = (k) => [((k % nx) + 0.5) * cell - w, (((k / nx) | 0) + 0.5) * cell - d];
  // The closer to something, the longer a step there counts. So one keeps clear where there is room, and never stands before a wall without a way.
  const cost = (room.costs ??= Float32Array.from({ length: nx * nz }, (_, k) => {
    const [x, z] = place(k);
    let near = room.round ? room.round - Math.hypot(x, z) : Math.min(w - Math.abs(x), d - Math.abs(z));
    for (const b of room.blocks) near = Math.min(near, Math.hypot(Math.max(0, Math.abs(x - b.x) - b.w), Math.max(0, Math.abs(z - b.z) - b.d)));
    return near >= reach ? 1 : 1 + 24 * (1 - Math.max(0, near) / reach) + (near <= 0 ? 60 : 0);
  }));
  const [from, to] = [square(x0, z0), square(x1, z1)];
  const far = new Float32Array(nx * nz).fill(Infinity);
  const came = new Int32Array(nx * nz).fill(-1);
  // Squares by how far they are, in steps of half a square: those of the nearest step come next.
  const steps = [[to]];
  far[to] = 0;
  search: for (let n = 0; n < steps.length; n++)
    for (const k of steps[n] ?? []) {
      if (k === from) break search;
      if (Math.floor(far[k] * 2) < n) continue; // it was reached sooner
      for (let dz = -1; dz <= 1; dz++)
        for (let dx = -1; dx <= 1; dx++) {
          const [i, j] = [(k % nx) + dx, ((k / nx) | 0) + dz];
          if ((!dx && !dz) || i < 0 || j < 0 || i >= nx || j >= nz) continue;
          const m = j * nx + i;
          const long = far[k] + (dx && dz ? 1.414 : 1) * (cost[k] + cost[m]) * 0.5;
          if (long >= far[m] - 1e-4) continue;
          [far[m], came[m]] = [long, k];
          (steps[(long * 2) | 0] ??= []).push(m);
        }
    }
  const points = [];
  for (let k = came[from]; k >= 0 && k !== to; k = came[k]) points.push(place(k));
  // Only the corners of the way are kept.
  const turns = points.filter((p, n) => n > 0 && n < points.length - 1 && Math.abs((points[n + 1][0] - p[0]) * (p[1] - points[n - 1][1]) - (points[n + 1][1] - p[1]) * (p[0] - points[n - 1][0])) > 1e-6);
  return [...turns, [x1, z1]];
}
