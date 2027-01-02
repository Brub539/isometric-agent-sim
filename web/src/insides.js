// The insides of buildings. As long as a building is closed there is nothing here: a room is furnished when its roof
// begins to lift, with what the engine says is kept in it, and whoever is inside gets a place in it that nobody else has.

import { IDLE, SITS } from "./acts.js";
import { CENTER, FACTS, GRANARY, SMITHY, TOWER, core, platform } from "./cores.js";
import { FOOD } from "./food.js";
import { Model, Rows } from "./gl.js";
import { HALF, LOADS, WALLED, WATTLE, built } from "./house.js";
import { ADULT, TRADES } from "./names.js";
import { HALL, floorOf, middle, placed } from "./parts.js";
import { coreAt } from "./center.js";
import { LIKE, PIECES as MADE, ROOM_FOR, roleOf } from "./roles.js";
import { BED, GIRTH, GROWN, TIER, bodily, furnish, way } from "./rooms.js";
import { Solid, around, own, programs } from "./solids.js";
import { SWITCHES } from "./switches.js";
import { clamp, rgb } from "./theme.js";
import { bow, shield, spear } from "./weapons.js";

const BEGINS = 0.02; // how far open a roof is when its room is furnished
export const GROWS = 0.34; // how much wider a hut of one square gets while it is open, up to the edge of its square
const WALL = 0.03; // tiles from the line of a hut's wall to its inside
const HURRIES = 1.5; // and that somebody goes out at
const PACES = 1.1; // tiles a second that somebody goes about in a room
const CHANGES = 0.9; // seconds in which a room is made ready for the night, or for the day
const GLOWS_ON = 4; // seconds for which a forge glows after the last work at it
const LIES = 40; // ticks for which a piece stays on the bench after somebody worked on it
const HOLDS = 10; // ticks for which somebody stays at what it came for
const SMALL = ADULT * 0.55; // up to this age two share a bed
const LAMP = 0.85; // how bright a room is that one looks into, where 1 is a large fire
const WIDE = 16; // numbers for each thing
const CORES = { [SMITHY]: "smithy", [GRANARY]: "granary", [TOWER]: "tower", [CENTER]: "center" };
const BORDERS = { smithy: 0.25, granary: 0.26, tower: 0.42 }; // tiles from the border of its squares to where one can stand
const ease = (rate, dt) => 1 - Math.exp(-rate * dt);
const turned = (from, to) => Math.atan2(Math.sin(to - from), Math.cos(to - from));

/** How much wider a hut is drawn that is so far open. */
export const widened = (open) => (!SWITCHES.insides ? 1 : 1 + GROWS * open * open * (3 - 2 * open));

export class Insides {
  constructor(land) {
    Object.assign(this, { land, rooms: new Map() });
  }

  /** After every tick and every frame: a room for each building that is open, and none for the others. */
  step(view) {
    if (!SWITCHES.insides) return;
    const { now } = view;
    Object.assign(this, { tick: now.tick, dark: view.dark });
    for (const [t, room] of this.rooms) if (view.openness(t) < BEGINS || !view.shelter(t) || now.house[now.home[t]] !== t) this.rooms.delete(t);
    for (const [t, open] of view.open) {
      if (open < BEGINS || !view.shelter(t)) continue;
      const known = this.rooms.get(t);
      if (known) {
        known.open = open;
        // Which beds somebody lay in a moment ago: 1 for the lowest, 2 for the one over it, 4 for the third.
        known.covered = [];
        for (const [at, tick] of known.covers ?? []) if (now.tick - tick < 3) known.covered[at >> 2] = (known.covered[at >> 2] ?? 0) + (1 << (at & 3));
      }
      if (known?.now === now) continue;
      const made = this.look(view, t, now.home[t], known);
      if (made) this.rooms.set(t, Object.assign(made, { now, open }));
    }
  }

  /** What its light falls on: the tiles of each open room, and how bright. */
  lamps() {
    const all = [];
    for (const { open, x, y, half, turn } of this.rooms.values()) {
      const [w, d] = Math.abs(Math.sin(turn)) > 0.7 ? [half[1], half[0]] : half;
      for (let v = Math.floor(y - d + 0.1); v < y + d - 0.1; v++) for (let u = Math.floor(x - w + 0.1); u < x + w - 0.1; u++) all.push([this.land.tile(u, v), LAMP * open * (this.dark ? 0.7 : 1)]);
    }
    return all;
  }

  /** The room of building h as it is now. It is laid out anew only when something in it has changed. */
  look(view, t, h, known) {
    const { now, standing } = view;
    const what = core(now, h);
    const stands = standing.of(t);
    if (!stands) return null;
    const step = built(now, h);
    const kind = CORES[what] ?? (what ? null : step.screen ? "screen" : step.loads >= (WALLED + LOADS) / 2 ? "house" : "hut");
    if (!kind) return null;
    if (what && !(now.up[h] > 0)) return null; // not finished
    if (what === CENTER) return this.rooms_of(view, t, h, known);
    const ware = now.wares.get(h);
    const k = now.arms ? now.arms.tile.indexOf(t) : -1;
    // It is night in a room while many of those in it sleep, whatever the sun says.
    const inside = this.within?.get(t) ?? [];
    const asleep = inside.filter((i) => now.asleep[i] > 0).length;
    const night = !what && !step.screen ? (asleep > inside.length * (known?.has?.night ? 0.2 : 0.45) ? 1 : 0) : 0;
    const has = {
      night,
      many: !night && (kind === "house" || kind === "hut") && inside.length > (known?.has?.many ? 5 : 7) + (kind === "house" ? 2 : 0) ? 1 : 0,
      sleepers: !night && !step.screen ? 0 : this.lodgers(view, t),
      food: now.pile_look[t] >= 0 ? Math.ceil(now.pile[t]) : 0,
      look: now.pile_look[t],
      jars: now.kettle?.[h] > 0 ? 2 : now.pot?.[h] > 0 ? 1 : 0,
      herbs: now.herbs_kept?.[h] >= 1 ? 1 : 0,
      store: now.stores?.[h] >= 0 && !what ? 1 : 0,
      arms: k < 0 ? 0 : (now.arms.spear[k] > 0 ? 1 : 0) + (now.arms.bow[k] > 0 ? 2 : 0) + (now.arms.shield[k] > 0 ? 4 : 0),
      coal: Math.ceil(ware?.coal ?? 0),
      points: Math.ceil(ware?.points ?? 0),
      blades: Math.ceil(ware?.blades ?? 0),
      full: Math.round((20 * Math.max(0, now.pile[t])) / FACTS.granaryRoom) / 20,
      mice: Math.round(4 * (now.mice?.[h] ?? 0)) / 4,
      floor: what === TOWER ? platform({ wide: now.wide[h], deep: now.deep[h] }) : 0,
    };
    const sign = `${kind} ${Object.values(has).join()} ${stands.x} ${stands.y}`;
    if (known?.sign === sign) return known;
    const [x, y, half, more] =
      kind === "hut" ? [stands.x, stands.y, WATTLE.reach * stands.hut[0] * (1 + GROWS) - WALL]
      : kind === "house" ? [stands.x, stands.y, [(HALF - 0.08) * stands.house[0], (HALF - 0.08) * stands.house[2]], 0.24 * stands.house[0]]
      : kind === "screen" ? [stands.x, stands.y, [0.5, 0.5]]
      : [stands.x, stands.y, (now.way[h] % 2 ? [now.deep[h], now.wide[h]] : [now.wide[h], now.deep[h]]).map((n) => n / 2 - BORDERS[kind])];
    const room = { ...furnish(kind, half, has, more), sign, x, y, turn: this.land.outlook(t), t, h };
    room.taken = known?.kind === kind ? new Map([...known.taken].filter(([, k]) => k < room.beds.length + room.spots.length && known.beds.length === room.beds.length)) : new Map();
    Object.assign(room, { roles: known?.roles, glows: known?.glows, has, fresh: 1 });
    // What was not there a moment ago is set up, and what is no longer needed is put away.
    if (known?.kind === kind && (known.has.night !== night || known.has.many !== has.many)) {
      const same = (a, b) => a.what === b.what && Math.abs(a.x - b.x) + Math.abs(a.z - b.z) < 0.02;
      room.things.forEach((thing) => (thing.comes = !known.things.some((other) => same(thing, other))));
      Object.assign(room, { fresh: 0, leaves: known.things.filter((thing) => !room.things.some((other) => same(thing, other))), was: known.scale });
    }
    return room;
  }

  /** The same of a village center, whose rooms are one large one with walls in it. */
  rooms_of({ now }, t, h, known) {
    const center = now.centers?.get(t);
    if (!center) return null;
    const parts = center.parts.filter((p) => p.done >= 1 && p.floor >= 0).map((p) => {
      const [x, z] = middle(p);
      return { kind: p.kind, x, z, w: p.wide, floor: floorOf(p), core: p === center.core ? coreAt(p.kind) : null };
    });
    const sign = JSON.stringify(parts);
    if (known?.sign === sign) return known;
    const [x, y] = placed(center, this.land, 0, 0);
    // What of its ground is built on.
    const [x0, x1, z0, z1] = [Math.min(...parts.map((p) => p.x - p.w)), Math.max(...parts.map((p) => p.x + p.w)), Math.min(...parts.map((p) => p.z - 1)), Math.max(...parts.map((p) => p.z + 1))];
    const built = parts.length ? { middle: placed(center, this.land, (x0 + x1) / 2, (z0 + z1) / 2), wide: [(x1 - x0) / 2, (z1 - z0) / 2] } : {};
    return { ...furnish("center", [3, 2], { parts }), sign, x, y, turn: (center.way * Math.PI) / 2, t, h, center, ...built, taken: new Map(), roles: known?.roles };
  }

  /** How many beds a home needs: for those who live there and for those who sleep there now. Small children share. */
  lodgers({ now, guests }, t) {
    let [grown, small] = [0, 0];
    const inside = new Set((this.within?.get(t) ?? []).filter((i) => now.asleep[i] > 0));
    for (let i = 0; i < now.px.length; i++) if (now.energy[i] > 0 && !now.carried[i] && (now.dwells[i] === t || inside.has(i))) now.age[i] < SMALL ? small++ : grown++;
    return grown + Math.ceil(small / 2);
  }

  /** From a point of a room to one on the island. */
  out({ x, y, turn }, u, v) {
    const [s, c] = [Math.sin(turn), Math.cos(turn)];
    return [x + u * c + v * s, y + v * c - u * s];
  }

  /** And back. */
  into({ x, y, turn }, u, v) {
    const [s, c] = [Math.sin(turn), Math.cos(turn)];
    return [(u - x) * c - (v - y) * s, (u - x) * s + (v - y) * c];
  }

  /** Where the fire of the building on tile t burns, and how large it may be, or null. */
  hearth(t) {
    const room = this.rooms.get(t);
    return room?.hearth ? { at: this.out(room, room.hearth.x, room.hearth.z), size: room.hearth.size, high: room.hearth.high } : null;
  }

  /** What everybody in a room is there for, once after every look at the world. Nobody changes their mind in less than a moment. */
  ask(room, now, inside) {
    if (room.asked === now) return;
    const uids = new Map(inside.map((i) => [now.uid[i], i]));
    const before = room.roles;
    room.asked = now;
    room.roles = new Map(inside.map((i) => {
      const was = before?.get(now.uid[i]);
      const is = roleOf(now, i, room.kind, uids, now.centers?.get(room.t));
      const same = was?.role === is.role && was.whom === now.uid[is.to];
      const waits = was && !same && is.role !== "sleeps" && was.role !== "sleeps" && now.tick - was.since < HOLDS;
      return [now.uid[i], waits ? { ...was, to: uids.get(was.whom) } : { ...is, whom: now.uid[is.to], since: same ? was.since : now.tick }];
    }));
    room.pieces = [];
  }

  /** The place of i in a room: a bed for whoever sleeps, else one by the fire, and then whatever is free. */
  place(room, now, i, inside, body) {
    const uid = now.uid[i];
    const beds = room.beds.length;
    const [asleep, small] = [now.asleep[i] > 0, now.age[i] < SMALL];
    const mine = room.taken.get(uid);
    // Who left gives back its place.
    for (const other of room.taken.keys()) if (!inside.some((j) => now.uid[j] === other)) room.taken.delete(other);
    const used = (k) => inside.filter((j) => j !== i && room.taken.get(now.uid[j]) === k);
    const free = (k) => {
      const there = used(k);
      if (inside.some((j) => j !== i && room.clashes[k].has(room.taken.get(now.uid[j])))) return false;
      return !there.length || (k < beds && asleep && small && there.length < 2 && there.every((j) => now.age[j] < SMALL));
    };
    if (mine !== undefined && free(mine) && mine < beds === asleep && (asleep || body.chose === room.roles)) return mine;
    body.chose = room.roles;
    const all = Array.from({ length: beds + room.spots.length }, (_, k) => k);
    // Everybody goes where there is something for them to do: a place for just that, then one that will do, then any other.
    const { role, to } = room.roles.get(uid) ?? { role: "rests" };
    const at = (k) => room.beds[k] ?? room.spots[k - beds];
    const partner = to === undefined ? undefined : at(room.taken.get(now.uid[to]));
    const fits = (k) => {
      const spot = at(k);
      const goes = spot.for ?? "";
      const like = LIKE[role];
      let rank = goes.includes(role) ? 0 : goes.includes(like) ? 2 : goes ? 5 : 3;
      if (room.center) rank += spot.part === (ROOM_FOR[role] ?? HALL) ? 0 : spot.part === HALL ? 6 : 12;
      return rank + (partner && partner !== spot ? Math.min(1.9, Math.hypot(partner.x - spot.x, partner.z - spot.z)) + ((partner.floor ?? 0) === (spot.floor ?? 0) ? 0 : 9) : 0);
    };
    const ranks = all.map(fits);
    all.sort((a, b) => ranks[a] - ranks[b] || a - b);
    const order = [...all.filter((k) => k < beds === asleep), ...all.filter((k) => k < beds !== asleep && !((room.beds[k]?.mat || room.beds[k]?.tier) && !asleep))];
    // Whoever has a good place keeps it.
    if (mine !== undefined && free(mine) && mine < beds === asleep) {
      const best = order.find(free);
      if (best === undefined || ranks[mine] < ranks[best] + 1) return mine;
    }
    // A child looks for one of the others to lie beside first.
    const shared = asleep && small ? order.find((k) => k < beds && used(k).length === 1 && free(k)) : undefined;
    const k = shared ?? order.find(free) ?? order.find((n) => !used(n).length) ?? order[i % order.length];
    room.taken.set(uid, k);
    return k;
  }

  /**
   * One frame of somebody in an open room. Sets where the body is drawn, how high, how large and which way it faces.
   * Returns false where there is no room, so that the body does what it did before there were any.
   */
  sit(now, i, body, inside, t, dt) {
    const room = this.rooms.get(t);
    if (!room || now.carried[i]) return false;
    this.ask(room, now, inside);
    const k = this.place(room, now, i, inside, body);
    const bed = room.beds[k];
    const reach = GIRTH * GROWN * room.scale;
    const asleep = now.asleep[i] > 0;
    let to = room.spots[k - room.beds.length];
    if (bed) {
      const pair = inside.filter((j) => room.taken.get(now.uid[j]) === k).sort((a, b) => a - b);
      const aside = pair.length > 1 ? (pair.indexOf(i) ? 0.24 : -0.24) * BED[0] * room.scale : 0;
      const before = asleep || bed.mat ? aside : BED[0] * room.scale * 0.3; // whoever is awake sits on its edge
      to = { x: bed.x + before * Math.sin(bed.looks), z: bed.z + before * Math.cos(bed.looks), high: bed.high, looks: asleep ? bed.turn : bed.looks, sits: !asleep, floor: bed.floor };
    }
    let here = body.room === room.t && body.in ? body.in : null;
    if (!here) {
      // Through the door, if it is open enough to be seen.
      const [x, z] = this.into(room, body.x + body.aside[0], body.y + body.aside[1]);
      const outside = Math.abs(x) > room.half[0] || Math.abs(z) > room.half[1];
      here = { at: room.open < 0.3 ? [to.x, to.z] : outside ? [0, room.half[1] + 0.3] : [x, z], k: -1, way: [] };
    }
    if (here.k !== k || here.sign !== room.sign || here.asleep !== asleep) {
      const stand = bed && !bed.mat ? [bed.x + (BED[0] * room.scale * 0.5 + reach) * Math.sin(bed.looks), bed.z + (BED[0] * room.scale * 0.5 + reach) * Math.cos(bed.looks)] : [to.x, to.z];
      const far = Math.hypot(to.x - here.at[0], to.z - here.at[1]);
      Object.assign(here, { k, sign: room.sign, asleep, way: room.open < 0.3 ? [] : far < 0.12 ? [[to.x, to.z]] : [...(here.at[1] > room.half[1] ? [[0, room.half[1] - reach]] : []), ...way(room, here.at, stand, reach), [to.x, to.z]] });
      if (room.open < 0.3) here.at = [to.x, to.z];
    }
    // On to the next corner of its way.
    let left = PACES * dt;
    while (here.way.length && left > 0) {
      const [x, z] = here.way[0];
      const far = Math.hypot(x - here.at[0], z - here.at[1]);
      if (far > 0.01) here.looks = Math.atan2(x - here.at[0], z - here.at[1]);
      const k = far > left ? left / far : 1;
      here.at = [here.at[0] + (x - here.at[0]) * k, here.at[1] + (z - here.at[1]) * k];
      left -= far;
      if (k === 1) here.way.shift();
    }
    // Somebody lies down beside them, or gets up: they move a little.
    if (!here.way.length) here.at = [here.at[0] + (to.x - here.at[0]) * ease(4, dt), here.at[1] + (to.z - here.at[1]) * ease(4, dt)];
    const goes = here.way.length > (bed || to.high ? 1 : 0); // the last step is the one into bed
    const arrived = !here.way.length;
    Object.assign(body, { in: here, room: room.t });
    const [x, y] = this.out(room, ...here.at);
    body.aside = body.apart = [x - body.x, y - body.y];
    body.small = (body.small ?? 1) + (bodily(room.scale) - (body.small ?? 1)) * (room.open < 0.3 ? 1 : ease(6, dt));
    body.tight = room.scale < 0.7;
    body.rests = (room.kind === "granary" ? room.floor : 0) + (goes ? 0 : (to.high ?? 0)); // on a tower one stands that high already
    body.walks += ((goes ? 1 : 0) - body.walks) * ease(12, dt);
    if (goes) Object.assign(body, { reach: 0.16, stands: 0.55, steps: (body.steps + 1.9 * dt) % 1 });
    const does = room.roles.get(now.uid[i]);
    const other = does?.to !== undefined && !goes && !asleep ? room.stand?.get(does.whom) : null;
    (room.stand ??= new Map()).set(now.uid[i], here.at);
    const near = other && Math.hypot(other[0] - here.at[0], other[1] - here.at[1]) > 0.03;
    body.heading += turned(body.heading, room.turn + (goes ? here.looks : near ? Math.atan2(other[0] - here.at[0], other[1] - here.at[1]) : to.looks)) * ease(goes ? 12 : 5, dt);
    body.says = near && ["talks", "hires", "hired", "learns"].includes(does.role) ? 1 : 0;
    if (arrived && to.piece && MADE.has(now.aim[i]) && ["makes", "forges"].includes(does?.role)) room.working = (room.working ?? new Map()).set(k, { piece: to.piece, which: MADE.get(now.aim[i]), tick: now.tick, looks: to.looks });
    body.floor = to.floor ?? 0;
    body.naps = asleep && !bed; // no bed is left: they nod off where they sit
    body.waits = !arrived || body.naps; // nobody lies down on the way
    body.sits = arrived && (to.sits || body.naps);
    if (bed && asleep && arrived && bed.thing !== undefined) (room.covers ??= new Map()).set(bed.thing * 4 + bed.tier, now.tick);
    return true;
  }
}

/** Somebody who is in no open room: as large as ever, and on its own feet. */
export function outdoors(body, dt, insides) {
  // Whoever goes takes the door, and only then is where they really are.
  const room = body.in && insides.rooms.get(body.room);
  if (room && room.open > 0.5 && !body.in.gone) {
    const { at } = body.in;
    const door = [0, room.half[1] + 0.25];
    body.in.leaves ??= [...way(room, at, [0, room.half[1] - 0.1], GIRTH * GROWN * room.scale), door];
    let left = HURRIES * dt;
    while (body.in.leaves.length && left > 0) {
      const [x, z] = body.in.leaves[0];
      const far = Math.hypot(x - at[0], z - at[1]);
      const k = far > left ? left / far : 1;
      if (far > 0.01) body.heading += turned(body.heading, room.turn + Math.atan2(x - at[0], z - at[1])) * ease(14, dt);
      [at[0], at[1]] = [at[0] + (x - at[0]) * k, at[1] + (z - at[1]) * k];
      left -= far;
      if (k === 1) body.in.leaves.shift();
    }
    const [x, y] = insides.out(room, ...at);
    body.aside = body.apart = [x - body.x, y - body.y];
    Object.assign(body, { rests: room.kind === "granary" ? room.floor : 0, sits: false, naps: false, waits: true, says: 0, steps: (body.steps + 2.4 * dt) % 1, reach: 0.18, stands: 0.5, walks: 1 });
    // Nobody is held back who is far away already.
    if (body.in.leaves.length && Math.hypot(...body.aside) < room.half[1] + 2.2) return true;
    body.in.gone = true;
  }
  Object.assign(body, { rests: 0, in: null, room: -1, waits: false, naps: false, sits: false, says: 0 });
}

const NODS = { ...SITS, left: [0.22, 0.26], right: [0.22, 0.26] };
/** The pose of whoever sits by the fire or on a bed and has nothing else to do. */
export const SEATED = SITS;
export const napping = (time, uid) => ({ ...NODS, lean: 0.5 + 0.05 * Math.sin(time * 1.3 + uid) });
/** The same with something to do. */
export const seated = (pose) => ({ ...pose, crouch: SITS.crouch, lean: Math.min(pose.lean, 0.3) });
/** Two who talk: now one of them moves a hand with the words and the other nods, now the other. */
export function talking(time, { uid, sits }) {
  const turn = Math.sin(time * 0.9 + (uid % 2) * Math.PI) > 0 ? 1 : 0;
  const beat = Math.sin(time * 5.2 + uid) * turn;
  return { ...(sits ? SITS : IDLE), lean: 0.05 + 0.04 * Math.abs(Math.sin(time * 2.3 + uid)) * (1 - turn), right: [0.26 + 0.1 * turn, 0.38 + 0.1 * turn + 0.07 * beat], left: [0.12 + 0.12 * turn, 0.36 - 0.03 * beat] };
}

// How all those things look. Each is made for somebody at full size and stands around its middle on the floor, with what
// is in front of it towards z. Some parts show one by one how much there is of something, and some move.
const [WOOD, PALE, DARK, BLACK, LOG] = ["#a97c4f", "#c49a68", "#6f5038", "#3a302a", "#9a7350"];
const WOOL = "#e4d8c0";
const TINT = own("#e2d3b6", 0.55); // the colour of the village, as quiet as on their clothes
const [STRAW, LINEN, HIDE, CLAY, IRON] = ["#dcc580", "#efe6d2", "#d9c4a4", "#b0643f", "#7d858d"];
const ROCKS = ["#b9b5ad", "#a9a59e", "#c4c0b7", "#9f9b95"];
const [PUMPS, SWINGS, GLOWS, FLIES, RUNS, FILLS, COUNT] = [1, 2, 3, 4, 5, 6, 10];
const [EMPTY, FILLED] = [30, 33]; // a blanket, on the lowest bed and on those over it
const PIECES = 8;
const [SPEAR, BOW, SHIELD] = [20, 21, 22];
const WHICH = 40; // the first of the pieces on a bench
const SHAPE = `layout(location = 6) in vec4 state; // how far open the room is, how much there is of it, whether it is at work, and a number of its own
layout(location = 7) in vec4 plan; // how much wider, higher and deeper it is than its model
void main() {
  vec3 p = point, n = facing;
  if (part == ${PUMPS}.0) p.y *= 0.72 + 0.28 * (state.z > 0.0 ? sin(time * 3.2) : 0.6);
  if (part == ${SWINGS}.0) p.xz += (1.0 - min(1.0, p.y)) * 0.06 * vec2(sin(time * 1.1 + state.w), cos(time * 0.9 + state.w));
  if (part == ${FLIES}.0) {
    // Sparks from the iron, with every blow.
    float seed = floor(p.x * 50.0 + 0.5) + 9.0 * floor(p.z * 50.0 + 0.5), age = fract(time * 1.6 + 0.02 * seed);
    vec2 way = vec2(sin(seed * 2.4), cos(seed * 2.4));
    p = (p - vec3(floor(p.x * 50.0 + 0.5), 0.0, floor(p.z * 50.0 + 0.5)) / 50.0) * (1.0 - age) * (state.z > 0.0 && age < 0.55 ? 1.0 : 0.0);
    p += vec3(way.x * 0.5 * age, 0.3 + 0.55 * age - 1.3 * age * age, way.y * 0.5 * age);
  }
  if (part == ${RUNS}.0) {
    // A mouse runs, stops and runs on.
    float go = time * 0.5 + state.w * 1.7, a = 1.9 * (floor(go) + smoothstep(0.55, 1.0, fract(go)));
    p.xz = spin(p.xz, a) + 0.09 * vec2(sin(a + 1.57), cos(a + 1.57));
    n.xz = spin(n.xz, a);
  }
  if (part == ${FILLS}.0) p.y = state.y > 0.02 ? 0.03 + (p.y - 0.03) * (0.25 + 0.75 * state.y) : -0.01;
  // Everything is there a moment after the one before it, and a little too large at first.
  float k = plan.w > 0.0 ? 1.0 : clamp(state.x * 2.4 - 0.5 - 0.7 * fract(state.w * 0.618), 0.0, 1.0);
  p *= plan.xyz * (k + 0.35 * sin(k * 3.1416) * (1.0 - k));
  settle(p, n, spot.w);
  if (part == ${GLOWS}.0) tone = state.z > 0.0 ? tone * (1.35 + 0.25 * sin(time * 3.0 + state.w)) : vec3(0.17, 0.15, 0.14);
  if (part == ${FLIES}.0) tone = vec3(2.2, 1.5, 0.6);
  if (part >= ${WHICH}.0) gl_Position = abs(part - ${WHICH}.0 - state.y) < 0.5 ? gl_Position : vec4(2, 2, 2, 1);
  else if (part >= ${EMPTY}.0) {
    bool taken = mod(floor(state.y / exp2(mod(part, 3.0))), 2.0) > 0.5;
    if (taken != (part >= ${FILLED}.0)) gl_Position = vec4(2, 2, 2, 1);
  } else if (part >= ${SPEAR}.0) gl_Position = mod(floor(state.z / exp2(part - ${SPEAR}.0)), 2.0) > 0.5 ? gl_Position : vec4(2, 2, 2, 1);
  else if (part >= ${COUNT}.0 && state.y * ${PIECES}.0 < part - ${COUNT}.0 + 0.3) gl_Position = vec4(2, 2, 2, 1);
}`;

function bedding(solid, y, [w, l] = BED) {
  solid.box([-l / 2, y, -w / 2], [l / 2, y + 0.05, w / 2], STRAW);
  // A woollen blanket with two stripes in the colour of the village, flat or over whoever lies there.
  const tier = Math.round((y - 0.03) / TIER);
  solid.part(EMPTY + tier).box([-l / 2 + 0.2, y + 0.045, -w / 2 - 0.008], [l / 2 + 0.006, y + 0.066, w / 2 + 0.01], WOOL);
  for (const x of [-l / 2 + 0.25, l / 2 - 0.1]) solid.box([x, y + 0.05, -w / 2 - 0.01], [x + 0.05, y + 0.069, w / 2 + 0.012], TINT);
  solid.part(FILLED + tier);
  const along = [-0.06, 0.02, 0.07, 0.24, 0.29, l / 2 + 0.01];
  const high = [0.2, 0.36, 0.37, 0.34, 0.32, 0.12];
  for (let k = 0; k < 5; k++) {
    const arch = (n, j) => { const a = (Math.PI * j) / 8; return [along[n], y + 0.03 + high[n] * Math.sin(a), (w / 2 + 0.012) * Math.cos(a)]; };
    for (let j = 0; j < 8; j++) solid.face([arch(k, j), arch(k + 1, j), arch(k + 1, j + 1), arch(k, j + 1)], k === 1 || k === 3 ? TINT : WOOL);
  }
  solid.part(0);
  return solid.ball([-l / 2 + 0.1, y + 0.06, 0], [0.075, 0.035, 0.14], LINEN, { sides: 7, rows: 4 });
}
/** Beds one over the other, with a ladder. */
function bunks(solid, n) {
  const top = (n - 1) * TIER;
  const [x, z] = [BED[1] / 2 - 0.02, BED[0] / 2 - 0.02];
  for (const y of [0, TIER, 2 * TIER].slice(0, n)) bedding(solid.box([-BED[1] / 2, y + 0.015, -BED[0] / 2], [BED[1] / 2, y + 0.045, BED[0] / 2], WOOD), y + 0.03);
  legs(solid, x, z, top + 0.22, 0.024);
  for (const v of [-z, z]) solid.rod([-x, top + 0.14, v], [-x, top + 0.14, v * 0.2], [0.018, 0.018], PALE, { sides: 5 });
  solid.rod([-x, top + 0.14, z], [x, top + 0.14, z], [0.014, 0.014], PALE, { sides: 5 });
  for (const u of [x - 0.16, x]) solid.rod([u, 0, z + 0.035], [u, top + 0.08, z + 0.035], [0.014, 0.014], PALE, { sides: 5 });
  for (let k = 1; 0.12 * k < top; k++) solid.rod([x - 0.16, 0.12 * k, z + 0.035], [x, 0.12 * k, z + 0.035], [0.011, 0.011], PALE, { sides: 4 });
  return solid;
}
const legs = (solid, x, z, tall, thick = 0.028) => {
  for (const u of [-x, x]) for (const v of [-z, z]) solid.rod([u, 0, v], [u, tall, v], [thick, thick], DARK, { sides: 5 });
  return solid;
};
/** A shelf of things on two boards: `put` adds thing k of PIECES at a place. */
const jar = (solid, x, y, z, colour, size = 1) => solid.rod([x, y, z], [x, y + 0.07 * size, z], [0.05 * size, 0.066 * size], colour, { sides: 7 }).rod([x, y + 0.07 * size, z], [x, y + 0.13 * size, z], [0.066 * size, 0.036 * size], colour, { sides: 7 });

const THINGS = {
  /** What one stands on: trodden earth, and a seam around it. */
  disc: (solid) => solid.rod([0, -0.05, 0], [0, 0.008, 0], [1, 1], "#a98a66", { sides: 20 }).rod([0, 0.008, 0], [0, 0.011, 0], [0.72, 0.7], "#b3946e", { sides: 20 }),
  boards(solid) {
    for (let k = 0; k < 9; k++) solid.box([-1 + (2 * k) / 9 + 0.006, -0.05, -1], [-1 + (2 * (k + 1)) / 9 - 0.006, 0.008 + 0.002 * (k % 2), 1], ["#b28d61", "#a98357", "#ba9468"][(k * 2) % 3]);
    return solid.box([-1, -0.06, -1], [1, 0.002, 1], "#6b4f37");
  },
  /** In the colour of the village. */
  rug(solid) {
    solid.rod([0, 0.008, 0], [0, 0.02, 0], [0.34, 0.34], own("#e9dcc4"), { sides: 18 }).rod([0, 0.02, 0], [0, 0.024, 0], [0.26, 0.26], own("#ffffff"), { sides: 18 });
    return solid.rod([0, 0.024, 0], [0, 0.028, 0], [0.12, 0.12], own("#e0cfae"), { sides: 14 });
  },
  bed: (solid) => bedding(legs(solid.box([-BED[1] / 2, 0.015, -BED[0] / 2], [BED[1] / 2, 0.045, BED[0] / 2], WOOD), BED[1] / 2 - 0.02, BED[0] / 2 - 0.02, 0.09), 0.03),
  bunk: (solid) => bunks(solid, 2),
  tower: (solid) => bunks(solid, 3),
  mat(solid) {
    solid.box([-0.34, 0, -0.17], [0.34, 0.025, 0.17], "#cdb37c");
    for (let k = 0; k < 6; k++) solid.box([-0.33 + 0.115 * k, 0.025, -0.172], [-0.33 + 0.115 * k + 0.045, 0.029, 0.172], k % 3 ? "#b99d66" : TINT);
    return solid.ball([-0.25, 0.045, 0], [0.06, 0.028, 0.11], LINEN, { sides: 7, rows: 4 });
  },
  /** Leaves and brushwood to lie on, with a hide over them. */
  leaves(solid) {
    for (let k = 0; k < 14; k++) solid.ball([-0.28 + 0.095 * (k % 7), 0.015, k < 7 ? -0.1 : 0.1], [0.085, 0.035, 0.1], ["#8d8a4a", "#9c8653", "#77703f"][k % 3], { sides: 5, rows: 3 });
    return solid.box([-0.3, 0.035, -0.15], [0.3, 0.05, 0.15], HIDE);
  },
  /** Weapons that hang on a wall. */
  arms(solid) {
    solid.box([-0.3, 0.3, 0], [0.3, 0.33, 0.025], DARK);
    const at = (part, from, [x, y, z], turn) => {
      const made = from(new Solid());
      const [s, c] = [Math.sin(turn), Math.cos(turn)];
      for (let k = 0; k < made.points.length; k += 11) {
        const [a, b] = [made.points[k], made.points[k + 1]];
        const [n, m] = [made.points[k + 3], made.points[k + 4]];
        solid.points.push(x + (a * c - b * s) * 0.5, y + (a * s + b * c) * 0.5, z + made.points[k + 2] * 0.5, n * c - m * s, n * s + m * c, made.points[k + 5], ...made.points.slice(k + 6, k + 10), part);
      }
    };
    at(SPEAR, spear, [-0.02, 0.36, 0.045], 1.42);
    at(BOW, bow, [0.2, 0.28, 0.05], 0.3);
    at(SHIELD, shield, [-0.14, 0.26, 0.05], 0);
    return solid;
  },
  hearth(solid) {
    solid.rod([0, 0, 0], [0, 0.015, 0], [0.16, 0.16], "#4b423b", { sides: 12 });
    for (const [k, [x, z]] of around(9, 0.165).entries()) solid.ball([x, 0.035, z], [0.055, 0.045, 0.045], ROCKS[k % 4], { sides: 6, rows: 4 });
    return solid;
  },
  fireplace(solid) {
    for (let row = 0; row < 4; row++)
      for (const s of [-1, 1]) solid.box([s < 0 ? -0.23 : 0.13, row * 0.085, -0.17 + 0.008 * (row % 2)], [s < 0 ? -0.13 : 0.23, row * 0.085 + 0.08, 0.17 - 0.008 * (row % 2)], ROCKS[(row * 2 + (s > 0 ? 1 : 0)) % 4]);
    solid.box([-0.13, 0, -0.17], [0.13, 0.34, -0.12], "#574c45").box([-0.13, 0, -0.12], [0.13, 0.02, 0.17], "#6d6259");
    solid.box([-0.26, 0.34, -0.17], [0.26, 0.4, 0.19], ROCKS[2]);
    for (let row = 0; row < 3; row++) solid.box([-0.17 + 0.02 * row, 0.4 + row * 0.11, -0.17], [0.17 - 0.02 * row, 0.505 + row * 0.11, 0.06 - 0.03 * row], ROCKS[(row * 3 + 1) % 4]);
    return jar(solid, -0.19, 0.4, 0.1, CLAY, 0.7);
  },
  table(solid) {
    legs(solid.box([-0.31, 0.26, -0.2], [0.31, 0.3, 0.2], PALE), 0.27, 0.16, 0.26);
    solid.rod([-0.12, 0.3, 0.02], [-0.12, 0.33, 0.02], [0.05, 0.085], WOOD, { sides: 9 }).rod([0.14, 0.3, 0.07], [0.14, 0.31, 0.07], [0.07, 0.07], "#8a6742", { sides: 9 });
    return jar(solid, 0.1, 0.3, -0.1, CLAY, 0.8);
  },
  trestle(solid) {
    solid.box([-0.21, 0.26, -0.15], [0.21, 0.3, 0.15], PALE);
    for (const x of [-0.15, 0.15]) solid.box([x - 0.02, 0, -0.1], [x + 0.02, 0.26, 0.1], DARK);
    for (const [x, z] of [[-0.13, 0.08], [0.12, 0.09], [0.13, -0.08]]) solid.rod([x, 0.3, z], [x, 0.32, z], [0.03, 0.05], "#8a6742", { sides: 8 });
    return jar(solid, 0, 0.3, 0, CLAY, 0.8);
  },
  stool: (solid) => solid.rod([0, 0.1, 0], [0, 0.14, 0], [0.1, 0.1], WOOD, { sides: 8 }).rod([0, 0, 0], [0, 0.1, 0], [0.05, 0.05], DARK, { sides: 5 }),
  /** Food, in its colour. */
  basket(solid) {
    solid.rod([0, 0, 0], [0, 0.13, 0], [0.12, 0.16], "#b98f55", { sides: 10, caps: false }).rod([0, 0.11, 0], [0, 0.145, 0], [0.165, 0.165], "#94703f", { sides: 10, caps: false }).rod([0, 0.1, 0], [0, 0.11, 0], [0.15, 0.15], "#7a5b35", { sides: 10 });
    const all = [...around(5, 0.085), ...around(3, 0.045, 0.5)];
    all.forEach(([x, z], k) => solid.part(COUNT + k).ball([x, k < 5 ? 0.13 : 0.18, z], [0.056, 0.052, 0.056], own(k % 2 ? "#fff6ee" : "#eadfd8"), { sides: 6, rows: 4 }));
    return solid.part(0);
  },
  pot: (solid) => jar(jar(solid, 0, 0, 0, CLAY, 1.7), 0.02, 0.22, 0.01, "#8d4d30", 0.35),
  kettle(solid) {
    solid.ball([0, 0.1, 0], [0.12, 0.1, 0.12], "#c57a3e", { sides: 10, rows: 6, from: 0.3 }).rod([0, 0.13, 0], [0, 0.145, 0], [0.125, 0.125], "#dd9654", { sides: 10, caps: false }).rod([0, 0.12, 0], [0, 0.125, 0], [0.11, 0.11], "#5d4a35", { sides: 10 });
    for (const s of [-1, 1]) solid.rod([s * 0.12, 0.14, 0], [s * 0.05, 0.25, 0], [0.01, 0.01], IRON, { sides: 4 });
    return solid.rod([-0.05, 0.25, 0], [0.05, 0.25, 0], [0.01, 0.01], IRON, { sides: 4 });
  },
  herbs(solid) {
    for (const s of [-1, 1]) solid.rod([s * 0.13, 0, 0], [s * 0.13, 0.42, 0], [0.014, 0.014], DARK, { sides: 4 });
    solid.rod([-0.15, 0.41, 0], [0.15, 0.41, 0], [0.012, 0.012], WOOD, { sides: 4 });
    [-0.08, 0, 0.08].forEach((x, k) => solid.part(SWINGS).ball([x, 0.3, 0], [0.035, 0.085, 0.035], ["#7d9d4e", "#a8648c", "#5f8d57"][k], { sides: 6, rows: 4 }).rod([x, 0.38, 0], [x, 0.41, 0], [0.008, 0.008], DARK, { sides: 3 }));
    return solid.part(0);
  },
  forge(solid) {
    for (let row = 0; row < 3; row++) for (let k = 0; k < 4; k++) solid.box([-0.31 + 0.155 * k + 0.004, row * 0.105, -0.4], [-0.31 + 0.155 * (k + 1) - 0.004, row * 0.105 + 0.1, 0.4 - 0.01 * ((k + row) % 2)], ROCKS[(row + k * 3) % 4]);
    solid.box([-0.31, 0.31, -0.4], [0.31, 0.37, -0.12], ROCKS[1]).box([-0.31, 0.31, -0.12], [-0.23, 0.37, 0.4], ROCKS[2]).box([0.23, 0.31, -0.12], [0.31, 0.37, 0.4], ROCKS[0]).box([-0.23, 0.31, 0.33], [0.23, 0.35, 0.4], ROCKS[3]);
    solid.part(GLOWS).box([-0.23, 0.31, -0.12], [0.23, 0.33, 0.33], "#f0702a");
    for (const [x, z] of [...around(6, 0.14), [0, 0]]) solid.ball([x, 0.335, 0.1 + z], [0.065, 0.045, 0.06], "#ff9a3c", { sides: 6, rows: 3 });
    return solid.part(0);
  },
  bellows(solid) {
    for (const z of [-0.14, 0.14]) solid.rod([0, 0, z], [0, 0.2, z], [0.022, 0.022], DARK, { sides: 5 });
    solid.box([-0.1, 0.18, -0.2], [0.1, 0.21, 0.17], WOOD).rod([0, 0.215, 0.17], [0, 0.215, 0.32], [0.035, 0.018], IRON, { sides: 6 });
    return solid.part(PUMPS).box([-0.085, 0.2, -0.19], [0.085, 0.33, 0.15], "#8a5a3c").box([-0.1, 0.33, -0.21], [0.1, 0.36, 0.17], WOOD).rod([0, 0.36, -0.2], [0, 0.42, -0.34], [0.016, 0.016], DARK, { sides: 5 }).part(0);
  },
  anvil(solid) {
    solid.rod([0, 0, 0], [0, 0.17, 0], [0.13, 0.12], LOG, { sides: 9 }).box([-0.07, 0.17, -0.05], [0.07, 0.2, 0.05], "#4a4f55").box([-0.045, 0.2, -0.035], [0.045, 0.235, 0.035], "#4a4f55");
    solid.box([-0.13, 0.235, -0.055], [0.11, 0.29, 0.055], "#5b6168").rod([0.11, 0.268, 0], [0.22, 0.275, 0], [0.045, 0.006], "#5b6168", { sides: 7 }).part(GLOWS).box([-0.09, 0.29, -0.015], [0.08, 0.302, 0.015], "#ff8a35").part(0);
    for (let k = 0; k < 10; k++) solid.part(FLIES).ball([0.02 * (k % 5), 0, 0.02 * (k >> 2)], [0.009, 0.009, 0.009], "#ffffff", { sides: 4, rows: 2 });
    return solid.part(0);
  },
  tools(solid) {
    solid.box([-0.34, 0.5, 0], [0.34, 0.54, 0.03], DARK);
    for (let k = 0; k < 5; k++) {
      const x = -0.27 + 0.135 * k;
      solid.rod([x, 0.51, 0.045], [x, 0.29 - 0.03 * (k % 2), 0.045], [0.012, 0.012], k % 2 ? IRON : WOOD, { sides: 5 });
      if (k % 2) solid.rod([x + 0.025, 0.51, 0.045], [x - 0.02, 0.28, 0.045], [0.01, 0.01], IRON, { sides: 4 });
      else solid.box([x - 0.045, 0.25, 0.02], [x + 0.045, 0.31, 0.07], IRON);
    }
    return solid;
  },
  /** Where whoever comes for a blade gets it: those that are ready lie on it. */
  counter(solid) {
    solid.box([-0.35, 0.3, -0.11], [0.35, 0.34, 0.11], PALE).box([-0.33, 0, 0.05], [0.33, 0.3, 0.09], WOOD);
    for (const x of [-0.31, 0, 0.31]) solid.box([x - 0.025, 0, -0.07], [x + 0.025, 0.3, 0.1], DARK);
    solid.box([-0.33, 0.03, 0.09], [0.33, 0.07, 0.1], own()).box([-0.33, 0.22, 0.09], [0.33, 0.26, 0.1], own());
    for (let k = 0; k < PIECES; k++) {
      const x = -0.3 + 0.062 * k;
      solid.part(COUNT + k).rod([x, 0.35, 0.085], [x, 0.35, 0.02], [0.012, 0.012], DARK, { sides: 5 }).box([x - 0.017, 0.342, -0.08], [x + 0.017, 0.352, 0.025], "#aab4bd");
    }
    return solid.part(0);
  },
  /** Arrow points in a bowl. */
  points(solid) {
    solid.rod([0, 0, 0], [0, 0.05, 0], [0.05, 0.085], "#8a6742", { sides: 9 }).rod([0, 0.045, 0], [0, 0.05, 0], [0.075, 0.075], DARK, { sides: 9 });
    for (const [k, [x, z]] of [...around(5, 0.045), [0, 0], ...around(2, 0.02, 0.6)].entries()) solid.part(COUNT + k).rod([x, 0.05, z], [x * 1.5, 0.1 + 0.01 * (k % 3), z * 1.5], [0.018, 0.001], "#aab4bd", { sides: 4 });
    return solid.part(0);
  },
  /** What is being worked on, one of them: a blade, a stone, a spear, a bow, a barrel, or something carved. */
  piece(solid) {
    solid.part(WHICH).box([-0.13, 0, -0.016], [0.1, 0.014, 0.016], "#ff8a35");
    solid.part(WHICH + 1).ball([0, 0.035, 0], [0.07, 0.04, 0.045], ROCKS[1], { sides: 6, rows: 4 });
    solid.part(WHICH + 2).rod([-0.34, 0.016, 0], [0.26, 0.016, 0], [0.012, 0.012], PALE, { sides: 5 }).rod([0.26, 0.016, 0], [0.35, 0.016, 0], [0.026, 0.002], IRON, { sides: 5 });
    solid.part(WHICH + 3);
    for (let k = 0; k < 6; k++) { const at = (n) => [-0.27 + 0.09 * n, 0.012, 0.08 - 0.13 * Math.sin((n / 6) * Math.PI)]; solid.rod(at(k), at(k + 1), [0.011, 0.011], LOG, { sides: 5 }); }
    solid.part(WHICH + 4).rod([0, 0, 0], [0, 0.07, 0], [0.065, 0.08], WOOD, { sides: 8 }).rod([0, 0.07, 0], [0, 0.14, 0], [0.08, 0.065], PALE, { sides: 8 }).rod([0, 0.05, 0], [0, 0.065, 0], [0.083, 0.083], BLACK, { sides: 8 });
    solid.part(WHICH + 5).rod([-0.1, 0.022, 0], [0.1, 0.022, 0], [0.022, 0.016], PALE, { sides: 6 });
    return solid.part(WHICH + 6).rod([-0.14, 0.05, 0], [0.14, 0.05, 0], [0.05, 0.05], LOG, { sides: 8 }).part(0);
  },
  trough: (solid) => solid.box([-0.25, 0, -0.13], [0.25, 0.17, 0.13], WOOD).box([-0.22, 0.17, -0.1], [0.22, 0.172, 0.1], "#4f8fb0").box([-0.26, 0.13, -0.14], [0.26, 0.15, 0.14], BLACK),
  coals(solid) {
    const all = [...around(5, 0.1), [0, 0], ...around(2, 0.045, 0.8)];
    all.forEach(([x, z], k) => solid.part(COUNT + k).ball([x, k < 6 ? 0.05 : 0.12, z], [0.075, 0.06, 0.07], k % 2 ? "#25211f" : "#363030", { sides: 5, rows: 3 }));
    return solid.part(0);
  },
  /** Grain or whatever else the store has, in its colour, as high as there is of it. */
  bin(solid) {
    for (const [a, b] of [[[-0.33, -0.24], [0.33, -0.21]], [[-0.33, 0.21], [0.33, 0.24]], [[-0.33, -0.21], [-0.3, 0.21]], [[0.3, -0.21], [0.33, 0.21]]]) for (let k = 0; k < 3; k++) solid.box([a[0], 0.01 + 0.1 * k, a[1]], [b[0], 0.1 + 0.1 * k, b[1]], k % 2 ? PALE : WOOD);
    for (const x of [-0.33, 0.33]) for (const z of [-0.24, 0.24]) solid.rod([x, 0, z], [x, 0.34, z], [0.025, 0.025], DARK, { sides: 5 });
    solid.part(FILLS).box([-0.3, 0.02, -0.21], [0.3, 0.23, 0.21], own("#e6d6c0"));
    for (let k = 0; k < 11; k++) solid.ball([-0.24 + 0.12 * (k % 5) + 0.03 * ((k * 7) % 3), 0.235, -0.13 + 0.13 * ((k * 2) % 3)], [0.085, 0.05, 0.075], own(k % 2 ? "#fff4e6" : "#eadbc6"), { sides: 6, rows: 3, to: 0.6 });
    return solid.part(0);
  },
  mouse: (solid) => solid.part(RUNS).ball([0, 0.03, 0], [0.028, 0.026, 0.048], "#8a7f78", { sides: 7, rows: 4 }).ball([-0.018, 0.055, 0.025], [0.014, 0.014, 0.006], "#c79a94", { sides: 5, rows: 3 }).ball([0.018, 0.055, 0.025], [0.014, 0.014, 0.006], "#c79a94", { sides: 5, rows: 3 }).rod([0, 0.02, -0.04], [0.02, 0.02, -0.12], [0.006, 0.002], "#c79a94", { sides: 4 }).part(0),
  crate(solid) {
    solid.box([-0.16, 0, -0.13], [0.16, 0.02, 0.13], DARK);
    for (const s of [-1, 1]) solid.box([-0.16, 0, s > 0 ? 0.11 : -0.13], [0.16, 0.14, s > 0 ? 0.13 : -0.11], WOOD).box([s > 0 ? 0.14 : -0.16, 0, -0.11], [s > 0 ? 0.16 : -0.14, 0.14, 0.11], PALE);
    for (let k = 0; k < PIECES; k++) solid.part(COUNT + k).rod([-0.1 + 0.066 * (k % 4), 0.1, -0.05 + 0.1 * (k >> 2)], [-0.1 + 0.066 * (k % 4), 0.2, -0.04 + 0.1 * (k >> 2)], [0.022, 0.004], "#c9d3dc", { sides: 4 });
    return solid.part(0);
  },
};

export class Furniture {
  constructor(gl) {
    Object.assign(this, { gl, all: new Map() });
  }

  /** The model of a kind of thing, made when it is first needed. */
  kind(what) {
    if (!this.all.has(what)) this.all.set(what, { model: new Model(this.gl, THINGS[what](new Solid()), WIDE), rows: new Rows(WIDE) });
    return this.all.get(what).rows;
  }

  gather({ land, insides, camera, groups, cores }, dt) {
    if (!insides.rooms.size && !this.some) return;
    for (const { rows } of this.all.values()) rows.clear();
    this.some = false;
    for (const room of insides.rooms.values()) {
      if (!camera.shows(room.x, land.at(room.x, room.y), room.y, 2)) continue;
      this.some = true;
      const high = land.at(room.x, room.y) + room.floor;
      const colour = rgb(groups.colour(groups.homes.get(room.t) ?? -1)).map((c) => c / 255);
      // Coals don't go cold between two blows.
      room.glows = cores.some((site) => site.t === room.t && site.lit) ? GLOWS_ON : Math.max(0, (room.glows ?? 0) - dt);
      const works = room.glows > 0 ? 1 : 0;
      const ground = room.round ? [room.round + 0.01, 1, room.round + 0.01] : [room.half[0], 1, room.half[1]];
      if (!room.still) this.kind(room.round ? "disc" : "boards").add(room.x, high, room.y, 1, 1, 1, 1, room.turn, 9, 1, 0, 0, ...ground, 0);
      room.beds.forEach((bed, k) => {
        if (!bed.mat || ![...room.taken.values()].includes(k)) return;
        const [u, v] = insides.out(room, bed.x, bed.z);
        this.kind("mat").add(u, high + (bed.floor ?? 0), v, room.scale, ...colour, room.turn + bed.turn - Math.PI / 2, room.open, 1, 0, k, 1, 1, 1, 1);
      });
      for (const [k, { piece: [x, y, z], which, tick, looks }] of room.working ?? []) {
        if (insides.tick - tick > LIES) { room.working.delete(k); continue; }
        const [u, v] = insides.out(room, x, z);
        this.kind("piece").add(u, high + y, v, room.scale, ...colour, room.turn + looks, room.open, which, 0, k, 1, 1, 1, 1);
      }
      room.fresh = Math.min(1, room.fresh + dt / CHANGES);
      if (room.fresh === 1) room.leaves = [];
      const under = room.covered ?? [];
      for (const { what, x, z, y, turn, tone } of room.leaves ?? []) {
        const [[u, v], left] = [insides.out(room, x, z), clamp(1 - 2 * room.fresh)];
        if (left > 0.02) this.kind(what).add(u, high + y, v, room.was, ...(tone !== undefined ? FOOD[tone] : colour), room.turn + turn, room.open, 0, 0, 0, left, left, left, 1);
      }
      room.things.forEach(({ what, x, z, y, turn, n, tone, more, comes }, k) => {
        const [u, v] = insides.out(room, x, z);
        const late = clamp(2 * room.fresh - 1), here = comes ? late * (1.7 - 0.7 * late) : 1;
        if (here < 0.02) return;
        this.kind(what).add(u, high + y, v, room.scale, ...(tone !== undefined ? FOOD[tone] : colour), room.turn + turn, room.open, ["bed", "bunk", "tower"].includes(what) ? (under[k] ?? 0) : n, what === "arms" ? more : works, k + room.t, here, here, here, room.kind === "smithy" ? 1 : 0);
      });
    }
    for (const { model, rows } of this.all.values()) model.load(rows, null);
  }

  draw(scene) {
    if (!this.some || scene.shading) return;
    this.programs ??= programs(this.gl, SHAPE);
    this.programs.lit.use({ ...scene, snowy: 0 });
    for (const { model } of this.all.values()) if (model.copies) model.draw(scene);
  }
}
