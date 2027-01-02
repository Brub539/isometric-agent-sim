// What everybody's body is doing between two looks at the world: where it is, which way it faces, and
// how its pose passes from one act into the next.

import { BEARS, BLOWS, CLIMBS, CLINGS, DIPS, DRAWS, DRUMS, IDLE, MILKS, POSES, POURS, REELS, SITS, SLEEPS, STALKS, TAKES, between } from "./acts.js";
import { makeRoom } from "./apart.js";
import { core, sounds } from "./cores.js";
import { HALF, HUT, WALLED, WATTLE, built } from "./house.js";
import { ADULT, CATTLE, EVENTS, FRESH, PASS_BUCKET, SET_BUCKET, act } from "./names.js";
import { chance, clamp } from "./theme.js";
import { LEANS, PIECE, SIDES } from "./ladders.js";
import { GROWN } from "./measures.js";
import { RISE } from "./land.js";
import { seatIn } from "./parts.js";
import { aimed } from "./weapons.js";
import { SEATED, napping, outdoors, seated, talking } from "./insides.js";

const UNSEEN = 5; // frames, in one of which somebody out of sight does all that a body does
const PACE = 1.6; // acts done in a second
const HELD = 0.55; // seconds that a body stays in an act, however fast the clock runs
const WOOS = act("Child");
const LAYS = act("Put down"); // a load, on a tile near by
const CUTS = act("Cut");
const POUR = 0.9; // seconds that it takes to empty a bucket
const REEL = 0.6; // seconds that a blow is felt
// Steps for how fast somebody goes, in body sizes a second: so many pairs of steps a second, more and longer ones the
// faster it goes, and the part of each during which a foot is on the ground. It gets there without sliding.
const STEPS = { slow: 1.6, more: 0.36, most: 3.9 };
const STANDS = { slow: 0.6, less: 0.09, least: 0.28 };
const LONGEST = 0.32; // body sizes that a foot goes forward and back, at most
const RUNS = { from: 2.9, to: 6 }; // where a walk becomes a run
const WARDS = 1.5; // seconds that a shield is held up after a blow or a shot
const BREATHS = 0.28; // of somebody asleep, in a second
const SHIVER = 0.05; // radians, of somebody soaked
const WAIST = 0.31; // of its height: how wide a body is with its elbows, from the middle
const ASIDE = 1.1; // tiles from where someone is to where they are drawn, at most
const [FITS, AGAINST] = [0.78, 0.04]; // tiles from wall to wall for each tile that somebody is tall who finds room inside, and how near a wall they come
const [BACK, ASTRIDE, HIP] = [0.34, 0.4, 0.2]; // of a parent's height: how far behind it and how high the child on its back is, and where the parent bends
const THROWN = 0.55; // seconds that somebody flies who is beaten out of a home
const LEAP = 0.4; // tiles, and how high
const [GIVES, HITS, HUNTS, BREAKS] = ["Give", "Hit", "Hunt", "Break in"].map((name) => act(name));
const ROWS = act("Row");
const [LEAN, RUNGS] = [LEANS / PIECE, 0.17]; // of a ladder, and tiles from the face at its top to whoever climbs it
const HOLDS = { up: 0.17, down: 0.13 }; // tiles from the face of a step to whoever climbs it
const CLEAR = 0.24; // tiles from the middle of a tile within which somebody comes down on it
const FALLS = 0.3; // seconds that a fall over one level takes; over four twice as long
const LIES_THERE = 1.3; // seconds that somebody stays down after a fall that hurt
const NOCK = 3; // ticks between two arrows, as in the engine
const FIGHTS = [HITS, HUNTS, BREAKS]; // acts with a weapon up
export const STOOPS = 0.45; // how far somebody bends in a hut, next to outdoors: its wall is near
const ease = (rate, dt) => 1 - Math.exp(-rate * dt);

export class Moves {
  constructor(land) {
    this.land = land;
    this.bodies = [];
    this.gifts = [];
    [this.time, this.frame] = [0, 0];
  }

  /** The body of whoever is in row i now. Someone new in the row gets a new one. */
  body(now, i) {
    const known = this.bodies[i];
    if (known?.uid === now.uid[i]) return known;
    const heading = chance(now.uid[i], 5) * 2 * Math.PI;
    const place = { x: now.px[i], y: now.py[i], aside: [0, 0] };
    const pose = { act: 0, since: -9, reels: -9, thrown: -9, fell: -99, harms: false, hangs: 0, grip: [0, 0], part: 0, wards: -9, pours: -9, did: -9, shivers: 0, aims: 0, pose: IDLE, lies: 0, steps: chance(i, 2), walks: 0, goes: 0, runs: 0, reach: 0, stands: 0.5 };
    return (this.bodies[i] = { uid: now.uid[i], heading, ...place, ...pose });
  }

  /**
   * Notes what happened, by uids, so that people turn to each other and to the doors they strike.
   * `rows` finds the row of a uid.
   */
  mark(events, now, rows) {
    for (const [kind, who, whom, t] of events) {
      const name = EVENTS[kind];
      const [i, j] = [rows.get(who), rows.get(whom)];
      const a = i === undefined ? null : this.body(now, i);
      const b = j === undefined ? null : this.body(now, j);
      if (name === "raided" && a) this.turn(a, this.land.centre(t), BREAKS);
      if (name === "stole" && a) this.pass(this.heap(t), a, now.held_look[i]);
      if (name === "fell" && a) this.fall(a, whom / 2, t);
      if (name === "drivenOut" && b) Object.assign(b, { thrown: this.time, reels: this.time });
      if (a && (name === "missed" || name === "pierced")) this.turn(a, aimed(now, b, whom, this.land.centre(t)), now.last_action[i]);
      if (b && (name === "missed" || name === "pierced")) b.wards = this.time;
      if (name === "blocked" && b) {
        const from = a ?? aimed(now, null, who, this.land.centre(t));
        this.turn(b, a ? [a.x, a.y] : from, b.act);
        b.wards = this.time;
        if (a) this.turn(a, [b.x, b.y], now.last_action[i]);
      }
      if (name === "setDown" && a) this.turn(a, this.land.centre(t), SET_BUCKET);
      if (!a || !b) continue;
      if (name === "handedOn") {
        this.turn(a, [b.x, b.y], PASS_BUCKET);
        this.turn(b, [a.x, a.y], PASS_BUCKET);
      }
      if (name === "gave") {
        this.turn(a, [b.x, b.y], GIVES);
        this.turn(b, [a.x, a.y], -1);
        this.pass(a, b, a.holds ?? 0);
      }
      if (name === "struck") {
        this.turn(a, [b.x, b.y], HITS);
        this.turn(b, [a.x, a.y], b.act);
        b.reels = this.time;
      }
      if (name === "robbed") this.pass(b, a, now.held_look[i]);
    }
  }

  /** Somebody empties a bucket at a point. */
  pour(now, i, at) {
    const body = this.body(now, i);
    this.turn(body, at, body.act);
    body.pours = this.time;
  }

  /** Turns a body to a point, to do something there. */
  turn(body, [x, y], act) {
    Object.assign(body, { faces: Math.atan2(x - body.x, y - body.y), act, since: this.time });
  }

  /** Down over so many levels at once, from wherever it was last drawn to tile t. */
  fall(body, levels, t) {
    const { land } = this;
    const [x, y] = land.centre(t);
    const ground = land.at(x, y);
    const inside = (v, c) => c + clamp(v - c, -CLEAR, CLEAR);
    const drop = { from: body.feet?.high ?? ground + levels * RISE, to: ground };
    Object.assign(body, { fell: this.time, drop, harms: levels > 1, takes: FALLS * Math.sqrt(levels), over: undefined });
    body.grip = [inside(body.x, x), inside(body.y, y)]; // clear of the face
  }

  /** How high somebody is who falls at this moment, or undefined. */
  falling(body) {
    const part = (this.time - body.fell) / (body.takes ?? 1);
    return part < 1 ? body.drop.from + (body.drop.to - body.drop.from) * part * part : undefined;
  }

  /** Whoever climbs clings to the face of the step, turned to it, as far up as it has come. */
  climb({ now, layout }, i, body, dt) {
    const { climbed, climbs_to: to, climbs_for: whole } = now;
    const climbs = climbed?.[i] > 0 && to?.[i] >= 0;
    if (climbs) {
      const land = this.land;
      const [x, y] = land.centre(land.tile(body.x, body.y));
      const [u, v] = land.centre(to[i]);
      const here = land.tile(x, y);
      body.ends = [land.at(x, y) + layout.deck(here), land.at(u, v) + layout.top(to[i])];
      const up = body.ends[1] >= body.ends[0];
      const far = Math.max(Math.abs(u - x), Math.abs(v - y)) || 1;
      const [dx, dy] = [(u - x) / far, (v - y) / far];
      body.part = clamp(climbed[i] / Math.max(1, whole[i]));
      // A ladder leans away from the face, further down more so.
      const side = SIDES.findIndex(([a, b]) => a === dx && b === dy);
      const ladder = side >= 0 && land.rungs?.[here] & (1 << side);
      const foot = Math.abs(body.ends[1] - body.ends[0]) * (up ? 1 - body.part : body.part);
      const off = 0.5 + (up ? -1 : 1) * (ladder ? RUNGS + LEAN * foot : up ? HOLDS.up : HOLDS.down);
      // Where along the edge somebody came to it, there it climbs.
      const along = clamp((body.x - x) * -dy + (body.y - y) * dx, -0.3, 0.3);
      body.grip = [x + off * dx - along * dy, y + off * dy + along * dx];
      body.over = to[i];
      body.faces = up ? Math.atan2(dx, dy) : Math.atan2(-dx, -dy);
      body.since = this.time;
    } else if (body.over !== undefined && this.land.tile(body.x, body.y) === body.over) body.part = 1;
    const falls = this.falling(body) !== undefined;
    body.hangs += ((climbs || falls ? 1 : 0) - body.hangs) * ease(falls ? 25 : climbs ? 7 : 5, dt);
    if (!climbs && body.hangs < 0.02) [body.hangs, body.over] = [0, undefined];
  }

  /** Food goes from one place to another through the air. */
  pass(from, to, look) {
    if (look >= 0) this.gifts.push({ from: { x: from.x, y: from.y }, to, since: this.time, look });
  }

  /** Where the food of a home lies: in a corner at the back. */
  heap(t) {
    const [x, y] = this.land.place(t);
    const way = this.land.outlook(t) + (3 * Math.PI) / 4;
    return { x: x + 0.4 * Math.sin(way), y: y + 0.4 * Math.cos(way) };
  }

  /** One frame on. `where(i)` is where i is at this moment. */
  step(view, dt) {
    const { now } = view;
    this.time += dt;
    this.frame++;
    this.gifts = this.gifts.filter((gift) => this.time - gift.since < HELD);
    this.guests = view.guests();
    for (let i = 0; i < now.px.length; i++) {
      if (now.energy[i] <= 0) {
        this.bodies[i] = null;
        continue;
      }
      const body = this.body(now, i);
      const seen = i === view.selected || view.camera.sees(body.x, body.y);
      // Whoever is out of sight only goes on, and does all the rest once in a while, in larger steps.
      if (seen || (this.frame + i) % UNSEEN === 0) this.go(view, i, body, seen ? dt : dt * UNSEEN);
      else [body.x, body.y] = view.where(i);
    }
  }

  /** Those on a back go where it goes. Call after everybody has found their place. */
  rides({ now }) {
    for (let i = 0; i < now.px.length; i++) if (now.carried[i]) this.ride(now, this.bodies[i], i);
  }

  /** Nobody is drawn in anybody else, nor in a beast, a trunk or a wall: see apart.js. `beasts`: those that can be seen. */
  crowd(view, dt, beasts) {
    const { now, camera, land, room, solid } = view;
    const all = [...beasts];
    for (let i = 0; i < now.px.length; i++) {
      const body = this.bodies[i];
      if (!body || now.energy[i] <= 0 || now.boat?.[i] >= 0 || now.carried[i] || now.below?.[i] >= 0 || body.hangs > 0.02 || !camera.sees(body.x, body.y)) continue;
      if (view.shelter(land.tile(body.x, body.y))) continue;
      const wide = stature(now.age[i], now.size[i]);
      const perched = view.layout.by.has(land.tile(body.x, body.y)) && view.layout.deck(land.tile(body.x, body.y)) > 0; // on top of a wall
      Object.assign(body, { r: (i === view.selected ? 1.5 : 1) * WAIST * wide, most: perched ? 0.1 : ASIDE, perched, goes: body.walks > 0.4, high: land.at(body.x, body.y) });
      // Whoever lies on the ground takes as much of it as it is long.
      const flat = body.lies > 0.5;
      if (!body.long || flat !== body.flat) Object.assign(body, { flat, long: flat ? [-0.28, 0, 0.28].map((k) => k * wide) : [0], discs: undefined });
      all.push(body);
    }
    const wet = (t) => land.kind[t] <= FRESH;
    // Nor in the water for who stands beside it, nor on another terrace.
    const bars = (body, x, y) => {
      const [t, own] = [land.tile(x, y), land.tile(body.x, body.y)];
      return t !== own && (wet(t) !== wet(own) || land.level[t] !== land.level[own] || (view.shelter(t) && !body.bound));
    };
    makeRoom(all, dt, { land, room, solid, bars });
    for (const body of all) body.aside = body.apart;
  }

  go(view, i, body, dt) {
    const { now, before } = view;
    const [x, y] = view.where(i);
    const [dx, dy] = [x - body.x, y - body.y];
    const far = Math.hypot(dx, dy);
    [body.x, body.y] = [x, y];
    const does = now.last_action[i];
    if (now.held_look[i] >= 0) body.holds = now.held_look[i];
    if (does > 8 && (does !== body.act || this.time - body.since > HELD)) {
      if (does !== body.act) body.faces = undefined;
      [body.act, body.since] = [does, this.time];
      if (does === WOOS && now.mate[i] >= 0) this.turn(body, view.where(now.mate[i]), does);
      if (does === CUTS && now.face?.[i] >= 0 && view.stack.exists) this.turn(body, this.land.centre(view.stack.place(now.face[i])[0]), does);
      if (does === LAYS && now.aims?.[i] >= 0) this.turn(body, this.land.centre(now.aims[i]), does);
    }
    // Taking and drinking are one act each, whatever is taken or drunk. What came of it says which it was.
    if (now.pail?.[i] > before.pail?.[i]) Object.assign(body, { does: DIPS, did: this.time });
    if (now.milked?.[i] > before.milked?.[i]) {
      Object.assign(body, { does: MILKS, did: this.time });
      const a = nearest(now, body);
      if (a >= 0) this.turn(body, [now.ax[a], now.ay[a]], body.act);
    }
    const walking = dt > 0 && far > 0.004 && far < 2;
    body.walks += ((walking ? 1 : 0) - body.walks) * ease(10, dt);
    this.pace(body, walking ? far / dt / stature(now.age[i], now.size[i]) : 0, dt);
    this.climb(view, i, body, dt);
    const busy = this.time - body.since < HELD;
    const way = busy && body.faces !== undefined ? body.faces : walking ? Math.atan2(dx, dy) : null;
    if (way !== null) body.heading += turned(body.heading, way) * ease(9, dt);
    const down = this.time - body.fell - (body.takes ?? 0) < LIES_THERE && body.harms;
    const sleeps = (now.asleep[i] > 0 && !body.waits) || down;
    body.lies += ((sleeps ? 1 : 0) - body.lies) * ease(3, dt);
    const draws = now.drawn?.[i] > 0;
    const wards = this.time - body.wards < WARDS;
    const armed = !sleeps && ((busy && FIGHTS.includes(body.act)) || draws || wards);
    // Whoever has a shield up or a bow drawn looks where it helps.
    if (way === null && !sleeps && (draws || now.shield?.[i] > 0)) body.heading += turned(body.heading, faced(now.facing[i])) * ease(9, dt);
    const stalks = view.stalks(i);
    body.calls = sleeps ? 0 : sounds(now, i);
    body.up = (body.up ?? 0) + (view.perch(this.land.tile(body.x, body.y)) + (body.floor ?? 0) + (body.rests ?? 0) - (body.up ?? 0)) * ease(5, dt);
    body.aims += ((armed || stalks ? 1 : 0) - body.aims) * ease(8, dt);
    const climbs = now.climbed?.[i] > 0;
    const goal = climbs ? CLIMBS(this.time * PACE) : draws ? DRAWS(1 - now.nocks[i] / NOCK) : this.wanted(body, busy, stalks);
    const wet = now.soaked[i];
    body.pose = between(body.pose, sleeps ? SLEEPS(this.time * BREATHS + body.uid * 0.37, wet) : now.bears?.[i] >= 0 && !climbs ? BEARS : goal, ease(14, dt));
    body.shivers = wet > 0.3 ? SHIVER * wet * Math.sin(this.time * 38 + body.uid) : 0;
    if (!this.floats(view, i, body, dt)) this.sit(view, i, body, dt);
  }

  /** How somebody steps who goes `fast`, in body sizes a second: how often, how far, and whether it runs. */
  pace(body, fast, dt) {
    if (fast > 0) body.goes += (fast - body.goes) * (body.walks < 0.2 ? 1 : ease(8, dt));
    const often = Math.min(STEPS.slow + STEPS.more * body.goes, STEPS.most);
    body.stands = clamp(STANDS.slow - STANDS.less * body.goes, STANDS.least, 1);
    body.reach = Math.min((body.stands * body.goes) / often / 2, LONGEST) * body.walks;
    body.runs = clamp((body.goes - RUNS.from) / (RUNS.to - RUNS.from)) * body.walks;
    body.steps = (body.steps + often * dt) % 1;
  }

  /** Aboard everybody has a seat, looks ahead and goes up and down with the boat. */
  floats({ now, fleet }, i, body, dt) {
    const boat = now.boat?.[i] >= 0 ? fleet.rows[now.boat[i]] : null;
    body.deck = undefined;
    if (!boat || now.carried[i]) return false;
    boat.sits ??= [];
    if (boat.asked !== now) Object.assign(boat, { asked: now, sits: aboard(now, now.boat[i]) });
    const { aside, height } = fleet.seat(boat, Math.max(0, boat.sits.indexOf(i)), boat.sits.length);
    const k = ease(6, dt);
    body.aside = body.apart = body.aside.map((v, n) => v + (aside[n] - v) * k);
    body.heading += turned(body.heading, boat.heading) * ease(9, dt);
    if (now.last_action[i] <= 8 && !(now.asleep[i] > 0)) body.pose = between(body.pose, SITS, ease(14, dt));
    [body.walks, body.reach, body.runs, body.deck] = [0, 0, 0, height];
    return true;
  }

  wanted(body, busy, stalks) {
    if (this.time - body.reels < REEL) return REELS;
    if (this.time - body.pours < POUR) return POURS((this.time - body.pours) / POUR);
    if (body.calls) return (body.calls === 2 ? BLOWS : DRUMS)((this.time * PACE) % 1);
    if (this.time - body.did < HELD) return body.does((this.time * PACE) % 1);
    if (body.naps && body.sits) return napping(this.time, body.uid);
    if (!busy) return stalks ? STALKS : body.says ? talking(this.time, body) : body.sits ? SEATED : IDLE;
    const does = body.act < 0 ? TAKES : (POSES[body.act]?.((this.time * PACE + body.uid * 0.37) % 1) ?? IDLE);
    return body.sits ? seated(does) : does;
  }

  /** Inside a home everyone finds a place of their own around the hearth, clear of the door. */
  sit(view, i, body, dt) {
    const { now } = view;
    const here = this.land.tile(body.x, body.y);
    if (now.below?.[i] >= 0) return void (body.aside = [0, 0]);
    const home = now.home[here] >= 0 ? now.house[now.home[here]] : here;
    const [cx, cy] = this.land.place(home);
    const inside = this.guests.get(home);
    let to = [0, 0];
    body.floor = 0;
    if (inside && view.insides.sit(now, i, body, inside, home, dt)) return;
    if (outdoors(body, dt, view.insides)) return;
    const half = inside ? this.within(now, home) : 9; // tiles from its middle to its walls
    body.tight = half < 9;
    body.small = (body.small ?? 1) + (Math.min(1, half / FITS / GROWN) - (body.small ?? 1)) * ease(5, dt);
    if (inside) {
      const share = (inside.indexOf(i) + 0.5) / inside.length;
      const turn = this.land.outlook(home) + Math.PI * (0.35 + 1.3 * share);
      const room = now.centers?.get(home);
      // In a center everybody is in the room where they have something to do.
      const seat = room ? seatIn(room, this.land, now, i, inside) : null;
      // Asleep they lie with their feet to the hearth, and their heads inside of the wall.
      const tall = stature(now.age[i], now.size[i]) * body.small;
      const off = Math.max(0, half - AGAINST - tall * (0.36 + 0.14 * body.lies));
      body.floor = seat?.high ?? 0;
      to = seat ? [seat.x - body.x, seat.y - body.y] : [cx + off * Math.sin(turn) - body.x, cy + off * Math.cos(turn) - body.y];
      if (body.walks < 0.2) body.heading += turned(body.heading, seat ? seat.looks : turn + Math.PI) * ease(2, dt);
    }
    const k = ease(5, dt);
    body.aside = body.aside.map((v, n) => v + (to[n] - v) * k);
    if (inside) body.apart = body.aside; // to go on from there on the way out
  }

  /** How far it is from the middle of the home on tile t to its walls. */
  within(now, t) {
    const stands = this.land.stands.get(t);
    const h = now.home[t];
    if (!stands || core(now, h) || now.strength[h] < HUT) return 9;
    return built(now, h).loads > WALLED / 2 ? Math.min(stands.goal[0], stands.goal[2]) * (HALF - 0.1) : Math.min(stands.hut[0], stands.hut[2]) * (WATTLE.reach - 0.03);
  }

  /** A child on its parent's back, and beside it while it lies. */
  ride(now, body, i) {
    const parent = this.bodies[now.mother_row[i]];
    if (!body || !parent || Math.hypot(parent.x - body.x, parent.y - body.y) > 1) return;
    const { heading, aside, lies } = parent;
    const [s, c] = [Math.sin(heading), Math.cos(heading)];
    const tall = stature(now.age[now.mother_row[i]], now.size[now.mother_row[i]]) * (parent.small ?? 1);
    // It bends with the parent, and lies beside it.
    const lean = parent.pose.lean * (parent.tight ? STOOPS : 1);
    const behind = tall * (BACK * Math.cos(lean) - (ASTRIDE - HIP) * Math.sin(lean)) * (1 - lies);
    const beside = 0.24 * (tall + stature(now.age[i], now.size[i])) * lies;
    [body.x, body.y] = [parent.x - behind * s + beside * c, parent.y - behind * c - beside * s];
    const rides = tall * (HIP + (ASTRIDE - HIP) * Math.cos(lean) + BACK * Math.sin(lean)) * (1 - lies);
    const clings = { ...CLINGS, lean: CLINGS.lean + lean };
    if (parent.in) body.up = parent.up; // on a bed, or on an upper floor
    Object.assign(body, { heading, aside, deck: parent.deck === undefined ? undefined : parent.deck + rides, rides, small: parent.small, pose: between(clings, SLEEPS(0, 0), lies), lies });
  }

  /** Where forager i is drawn. */
  place(i) {
    const { x, y, aside, hangs, grip } = this.bodies[i];
    const at = [x + aside[0], y + aside[1]];
    return hangs ? at.map((v, k) => v + (grip[k] - v) * hangs) : at;
  }

  /** Food on its way from one pair of hands to the other: `part`, 0 to 1, of the way is done. */
  handovers() {
    return this.gifts.map((gift) => ({ ...gift, part: (this.time - gift.since) / HELD }));
  }

  /** How high a body is above its footing: thrown out of a home. In tiles. */
  flight(body) {
    const part = clamp((this.time - body.thrown) / THROWN);
    return LEAP * Math.sin(part * Math.PI);
  }

  /** The height of the feet of a body that stands at `ground`, or hangs on the face of a step. `tall`: its own. */
  footing(body, ground) {
    if (!body.hangs || body.over === undefined) return ground;
    const [low, high] = body.ends;
    return ground + (low + (high - low) * body.part - ground) * body.hangs;
  }

  /** How hard a body was just struck, from 1 to 0. */
  shock(body) {
    return clamp(1 - (this.time - body.reels) / REEL);
  }
}

/** The rows of those who sit in boat b, those who row first. */
function aboard(now, b) {
  const all = [];
  for (let i = 0; i < now.boat.length; i++) if (now.boat[i] === b && now.energy[i] > 0 && !now.carried[i]) all.push(i);
  const rows = (i) => (now.last_action[i] === ROWS ? 0 : 1);
  return all.sort((i, j) => rows(i) - rows(j) || now.uid[i] - now.uid[j]);
}

/** The cow closest to a body, or -1. */
function nearest(now, { x, y }) {
  let [best, far] = [-1, 2];
  now.ax.forEach((ax, a) => {
    const off = Math.hypot(ax - x, now.ay[a] - y);
    if (now.afood[a] > 0 && now.akind[a] === CATTLE && off < far) [best, far] = [a, off];
  });
  return best;
}

/** The heading of a step of the engine, 1 to 8. */
const faced = (way) => Math.PI / 2 - ((way - 1) * Math.PI) / 4;

/** From one heading to another, the short way round. */
const turned = (from, to) => Math.atan2(Math.sin(to - from), Math.cos(to - from));

/** Children are small, and genes make a difference. */
export const stature = (age, size) => GROWN * (0.42 + 0.58 * clamp(age / ADULT)) * (0.78 + 0.35 * size);
