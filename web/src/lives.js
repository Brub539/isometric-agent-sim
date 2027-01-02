// What everybody's life has held so far, as far as somebody looked on: where they come from, what they became, their
// children, and how it ended. It is read off the looks at the island and costs the engine nothing.

import { ADULT, EVENTS } from "./names.js";

/** What a life can hold. A line is [tick, kind, a, b]: who or what it was about, by uid or by the numbers of the engine. */
export const [ASHORE, BORN, TRADE, VILLAGE, CHILD, HOME, LEARNT, ILL, BOAT, LOST, WIDOWED, DIED] = Array(12).keys();
const TOLD = { built: HOME, learnt: LEARNT, fellIll: ILL, launched: BOAT };
const SETTLES = 60; // ticks that a trade or a village has to last before it counts
const WIDE = 5; // numbers of a line when it is kept: whose it is, and the line

export class Lives {
  /** `kept`: what `numbers` gave, on an island that had lived before. */
  constructor(kept) {
    this.of = new Map();
    this.now = new Map(); // of those who live: what was last known of them
    for (let k = 0; k < (kept?.length ?? 0); k += WIDE) this.note(kept[k], ...kept.slice(k + 1, k + WIDE));
    for (const [uid, lines] of this.of) {
      if (lines.at(-1)[1] === DIED) continue;
      const last = (kind) => lines.findLast((line) => line[1] === kind);
      const [, , mother = -1, father = -1] = last(BORN) ?? [];
      this.now.set(uid, { mother, father, mate: -1, trade: last(TRADE)?.[2] ?? -1, village: last(VILLAGE)?.[2] ?? -1, next: {} });
    }
  }

  get numbers() {
    return Int32Array.from([...this.of].flatMap(([uid, lines]) => lines.flatMap((line) => [uid, ...line])));
  }

  note(uid, tick, kind, a = -1, b = -1) {
    if (!(uid >= 0)) return;
    if (!this.of.has(uid)) this.of.set(uid, []);
    this.of.get(uid).push([tick, kind, a, b]);
  }

  /** Something about somebody that changes back and forth counts once it has lasted. */
  settles(one, uid, tick, kind, name, value) {
    if (value < 0 || value === one[name]) return void delete one.next[name];
    if (one.next[name]?.value !== value) one.next[name] = { value, tick };
    if (tick - one.next[name].tick < SETTLES) return;
    one[name] = value;
    this.note(uid, one.next[name].tick, kind, value);
    delete one.next[name];
  }

  /** Takes in a look: see FOLLOWED in world.js for its lists. `events`: what happened since the last one. */
  hear(now, events) {
    const first = !this.of.size;
    const here = new Set();
    for (let i = 0; i < now.uid.length; i++) {
      if (now.energy[i] <= 0) continue;
      const uid = now.uid[i];
      here.add(uid);
      let one = this.now.get(uid);
      if (!one) {
        const [mother, father] = first ? [-1, -1] : [now.mother[i], now.father[i]];
        this.now.set(uid, (one = { mother, father, mate: -1, trade: -1, village: -1, next: {} }));
        this.note(uid, now.tick, first ? ASHORE : BORN, mother, father);
        for (const parent of new Set([mother, father])) if (this.now.has(parent)) this.note(parent, now.tick, CHILD, uid);
      }
      one.mate = now.mate?.[i] >= 0 && now.energy[now.mate[i]] > 0 ? now.uid[now.mate[i]] : one.mate;
      if (now.age[i] < ADULT) continue;
      this.settles(one, uid, now.tick, TRADE, "trade", now.trade?.[i] ?? -1);
      this.settles(one, uid, now.tick, VILLAGE, "village", now.village?.[i] ?? -1);
    }
    const causes = new Map(); // the lists know it for one tick only
    for (const [kind, who, whom] of events) {
      if (EVENTS[kind] === "died") causes.set(who, whom);
      const what = TOLD[EVENTS[kind]];
      if (what !== undefined && this.now.has(who)) this.note(who, now.tick, what, whom);
    }
    for (const [uid, { mother, father, mate }] of this.now) {
      if (here.has(uid)) continue;
      const i = now.uid.indexOf(uid);
      this.now.delete(uid);
      this.note(uid, now.tick, DIED, causes.get(uid) ?? (now.died[i] || -1));
      for (const parent of new Set([mother, father])) if (here.has(parent)) this.note(parent, now.tick, LOST, uid);
      if (here.has(mate) && this.now.get(mate).mate === uid) this.note(mate, now.tick, WIDOWED, uid);
    }
  }

  /** The uids of somebody's children, and of those who live. */
  children(uid) {
    const all = (this.of.get(uid) ?? []).filter(([, kind]) => kind === CHILD).map(([, , child]) => child);
    return { all, alive: all.filter((child) => this.now.has(child)) };
  }
}
