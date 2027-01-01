// Where people live close together: for the small map, and to get from one place to the next.

import { FOREST, SEA } from "./names.js";

const TOGETHER = 9; // tiles between two people of one settlement, at most
const FEWEST = 4; // people that count as one
const INLAND = 2.5; // tiles by which the first look turns away from the sea, at most
const EVERY = 40; // ticks between two looks
const RESTS = 1; // and seconds, however fast the clock runs

export class Settlements {
  constructor() {
    Object.assign(this, { all: [], seen: -Infinity, time: -Infinity });
  }

  /** After every look. `time`: the seconds on the page. The settlements, each with its middle, how many live there and the largest group and family. */
  of(now, time) {
    if (Math.abs(now.tick - this.seen) < EVERY || time - this.time < RESTS) return this.all;
    Object.assign(this, { seen: now.tick, time });
    const left = new Set([...now.energy.keys()].filter((i) => now.energy[i] > 0));
    this.all = [];
    for (const first of left) {
      const members = [first];
      left.delete(first);
      for (const i of members)
        for (const j of left)
          if (Math.hypot(now.px[i] - now.px[j], now.py[i] - now.py[j]) < TOGETHER) {
            members.push(j);
            left.delete(j);
          }
      if (members.length >= FEWEST) this.all.push(settlement(now, members));
    }
    return this.all;
  }
}

function settlement(now, members) {
  const middle = (at) => members.reduce((sum, i) => sum + at[i], 0) / members.length;
  const groups = new Map();
  for (const i of members) groups.set(now.group[i], (groups.get(now.group[i]) || 0) + 1);
  const most = (all) => all.reduce((a, b) => (b[1] > a[1] ? b : a))[0];
  const houses = new Map();
  for (const i of members) houses.set(now.kin?.[i], (houses.get(now.kin?.[i]) || 0) + 1);
  return { x: middle(now.px), y: middle(now.py), count: members.length, group: most([...groups]), house: most([...houses]) };
}

/** A place to look at first: where most people can be seen, not under trees, and more of the land than of the sea. */
export function outdoors(now, land) {
  const alive = [...now.energy.keys()].filter((i) => now.energy[i] > 0);
  /** How much of a kind of ground lies around someone, and on which side. */
  const around = (i, reach, kind) => {
    const found = { count: 0, x: 0, y: 0 };
    for (let y = -reach; y <= reach; y++)
      for (let x = -reach; x <= reach; x++) {
        if (land.kind[land.tile(now.px[i] + x, now.py[i] + y)] !== kind) continue;
        found.count++;
        found.x += x;
        found.y += y;
      }
    return found;
  };
  const open = alive.filter((i) => around(i, 1, FOREST).count < 3);
  const company = (i) => open.filter((o) => Math.hypot(now.px[o] - now.px[i], now.py[o] - now.py[i]) < 5).length;
  let [best, most] = [null, -Infinity];
  for (const i of open.length ? open : alive) {
    const sea = around(i, 10, SEA);
    const score = company(i) - sea.count / 8;
    if (score <= most) continue;
    most = score;
    const pull = Math.min(INLAND, sea.count / 12) / (Math.hypot(sea.x, sea.y) || 1);
    best = { x: now.px[i] - sea.x * pull, y: now.py[i] - sea.y * pull };
  }
  return best;
}
