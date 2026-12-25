// The colours of the foragers: the largest families have one each, and keep it while they stay large.

const COLOURS = ["#8b6cff", "#ff8a3c", "#15b8b0", "#f2588a", "#f4c430", "#4d9bff", "#7cc243"];
const PLAIN = "#f3ead9";
const EVERY = 200; // ticks between two counts

export class Families {
  constructor() {
    this.colours = new Map();
    this.counted = -Infinity;
  }

  count(now) {
    if (Math.abs(now.tick - this.counted) < EVERY) return;
    this.counted = now.tick;
    const sizes = new Map();
    now.line.forEach((line, i) => {
      if (now.energy[i] > 0) sizes.set(line, (sizes.get(line) || 0) + 1);
    });
    const order = [...sizes].sort((a, b) => b[1] - a[1] || a[0] - b[0]);
    const large = order.slice(0, COLOURS.length).map(([line]) => line);
    const kept = new Map(large.filter((l) => this.colours.has(l)).map((l) => [l, this.colours.get(l)]));
    const free = COLOURS.filter((c) => ![...kept.values()].includes(c));
    for (const line of large) if (!kept.has(line)) kept.set(line, free.shift());
    this.colours = kept;
  }

  /** The colour of a whole family. */
  colour(now, line) {
    this.count(now);
    return this.colours.get(line) || PLAIN;
  }

  /** The colour of forager i. While one is followed, only its own family has a colour. */
  of(now, i, followed) {
    this.count(now);
    if (followed < 0) return this.colours.get(now.line[i]) || PLAIN;
    if (now.line[i] !== now.line[followed]) return PLAIN;
    return this.colours.get(now.line[i]) || COLOURS[0];
  }
}
