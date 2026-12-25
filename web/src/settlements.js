// Where people live close together: for the small map, and to get from one place to the next.

const TOGETHER = 9; // tiles between two people of one settlement, at most
const FEWEST = 4; // people that count as one
const EVERY = 40; // ticks between two looks

export class Settlements {
  constructor() {
    Object.assign(this, { all: [], seen: -Infinity });
  }

  /** The settlements, each with its middle, how many live there and the largest family. */
  of(now) {
    if (Math.abs(now.tick - this.seen) < EVERY) return this.all;
    this.seen = now.tick;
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
  const families = new Map();
  for (const i of members) families.set(now.line[i], (families.get(now.line[i]) || 0) + 1);
  const [line] = [...families].reduce((a, b) => (b[1] > a[1] ? b : a));
  return { x: middle(now.px), y: middle(now.py), count: members.length, line };
}
