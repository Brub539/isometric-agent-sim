// What everybody's body is doing between two looks at the world: where it is, which way it faces, and
// how its pose passes from one act into the next.

import { CLINGS, IDLE, POSES, REELS, TAKES, between } from "./acts.js";
import { ADULT, EVENTS } from "./names.js";
import { chance, clamp } from "./theme.js";

const PACE = 1.6; // acts done in a second
const HELD = 0.55; // seconds that a body stays in an act, however fast the clock runs
const REEL = 0.6; // seconds that a blow is felt
const STRIDE = 5.5; // steps to a tile
const SEAT = 0.4; // tiles from the hearth to those who sit around it
const BACK = 0.3; // tiles from the middle of a parent to the child on its back
const ease = (rate, dt) => 1 - Math.exp(-rate * dt);

export class Moves {
  constructor(land) {
    this.land = land;
    this.bodies = [];
    this.gifts = [];
    this.time = 0;
  }

  /** The body of whoever is in row i now. Someone new in the row gets a new one. */
  body(now, i) {
    const known = this.bodies[i];
    if (known?.uid === now.uid[i]) return known;
    const heading = chance(now.uid[i], 5) * 2 * Math.PI;
    const place = { x: now.px[i], y: now.py[i], aside: [0, 0] };
    const pose = { act: 0, since: -9, reels: -9, pose: IDLE, lies: 0, steps: chance(i, 2), walks: 0 };
    return (this.bodies[i] = { uid: now.uid[i], heading, ...place, ...pose });
  }

  /** Notes what happened between people, by their uids, so that they turn to each other. */
  mark(events, now) {
    const dealings = events.filter(([kind]) => ["gave", "struck", "robbed"].includes(EVENTS[kind]));
    if (!dealings.length) return;
    const rows = new Map(Array.from(now.uid, (uid, i) => [uid, i]));
    for (const [kind, who, whom] of dealings) {
      const [i, j] = [rows.get(who), rows.get(whom)];
      if (i === undefined || j === undefined) continue;
      const [a, b] = [this.body(now, i), this.body(now, j)];
      const way = Math.atan2(b.x - a.x, b.y - a.y);
      Object.assign(a, { faces: way, act: EVENTS[kind] === "gave" ? 12 : 13, since: this.time });
      if (EVENTS[kind] === "gave") {
        Object.assign(b, { faces: way + Math.PI, act: -1, since: this.time });
        this.gifts.push({ from: a, to: b, since: this.time, look: a.holds ?? 0 });
      } else Object.assign(b, { faces: way + Math.PI, reels: this.time });
    }
  }

  /** One frame on. `where(i)` is where i is at this moment. */
  step(view, dt) {
    const { now } = view;
    this.time += dt;
    this.gifts = this.gifts.filter((gift) => this.time - gift.since < HELD);
    this.guests = view.guests();
    for (let i = 0; i < now.px.length; i++) {
      if (now.energy[i] > 0) this.go(view, i, this.body(now, i), dt);
      else this.bodies[i] = null;
    }
    for (let i = 0; i < now.px.length; i++) if (now.carried[i]) this.ride(now, this.bodies[i], i);
  }

  go(view, i, body, dt) {
    const { now } = view;
    const [x, y] = view.where(i);
    const [dx, dy] = [x - body.x, y - body.y];
    const far = Math.hypot(dx, dy);
    [body.x, body.y] = [x, y];
    const act = now.last_action[i];
    if (now.held_look[i] >= 0) body.holds = now.held_look[i];
    if (act > 8 && (act !== body.act || this.time - body.since > HELD)) {
      if (act !== body.act) body.faces = undefined;
      [body.act, body.since] = [act, this.time];
    }
    const walking = dt > 0 && far > 0.004 && far < 2;
    body.walks += ((walking ? 1 : 0) - body.walks) * ease(10, dt);
    body.steps = (body.steps + Math.min(far * STRIDE, dt * 3)) % 1;
    const busy = this.time - body.since < HELD;
    const way = busy && body.faces !== undefined ? body.faces : walking ? Math.atan2(dx, dy) : null;
    if (way !== null) body.heading += turned(body.heading, way) * ease(9, dt);
    const sleeps = act === 0 && !walking && !busy && view.dark;
    body.lies += ((sleeps ? 1 : 0) - body.lies) * ease(3, dt);
    body.pose = between(body.pose, this.wanted(body, busy), ease(14, dt));
    this.sit(now, i, body, dt);
  }

  wanted(body, busy) {
    if (this.time - body.reels < REEL) return REELS;
    if (!busy) return IDLE;
    return body.act < 0 ? TAKES : (POSES[body.act]?.((this.time * PACE + body.uid * 0.37) % 1) ?? IDLE);
  }

  /** Inside a home everyone finds a place of their own around the hearth, clear of the door. */
  sit(now, i, body, dt) {
    const [cx, cy] = [Math.floor(body.x) + 0.5, Math.floor(body.y) + 0.5];
    const inside = this.guests.get(this.land.tile(body.x, body.y));
    let to = [0, 0];
    if (inside) {
      const share = (inside.indexOf(i) + 0.5) / inside.length;
      const turn = this.land.outlook(this.land.tile(cx, cy)) + Math.PI * (0.35 + 1.3 * share);
      to = [cx + SEAT * Math.sin(turn) - body.x, cy + SEAT * Math.cos(turn) - body.y];
      if (body.walks < 0.2) body.heading += turned(body.heading, turn + Math.PI) * ease(2, dt);
    }
    const k = ease(5, dt);
    body.aside = body.aside.map((v, n) => v + (to[n] - v) * k);
  }

  /** A child on its parent's back. */
  ride(now, body, i) {
    const parent = this.bodies[now.mother_row[i]];
    if (!body || !parent || Math.hypot(parent.x - body.x, parent.y - body.y) > 1) return;
    const { heading, aside } = parent;
    [body.x, body.y] = [parent.x - BACK * Math.sin(heading), parent.y - BACK * Math.cos(heading)];
    Object.assign(body, { heading, aside, pose: CLINGS, rides: true, lies: parent.lies });
  }

  /** Where forager i is drawn. */
  place(i) {
    const { x, y, aside } = this.bodies[i];
    return [x + aside[0], y + aside[1]];
  }

  /** Food on its way from one pair of hands to the other: `part`, 0 to 1, of the way is done. */
  handovers() {
    return this.gifts.map((gift) => ({ ...gift, part: (this.time - gift.since) / HELD }));
  }

  /** How hard a body was just struck, from 1 to 0. */
  shock(body) {
    return clamp(1 - (this.time - body.reels) / REEL);
  }
}

/** From one heading to another, the short way round. */
const turned = (from, to) => Math.atan2(Math.sin(to - from), Math.cos(to - from));

/** Children are small, and genes make a difference. */
export const stature = (age, size) => 0.62 * (0.42 + 0.58 * clamp(age / ADULT)) * (0.78 + 0.35 * size);
