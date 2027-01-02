// What the grown people of each trade are at, hour by hour, over the last day.

import { AT, at } from "./lens.js";
import { DAY, TRADES } from "./names.js";

export const PARTS = 48; // of a day
const EACH = AT.length;
const ROWS = TRADES.length + 1; // the last is for whoever has no trade

const partOf = (tick) => Math.floor(((tick % DAY) / DAY) * PARTS);

export class Hours {
  /** `counts`: what was counted up to `tick`, on an island that had lived before. */
  constructor(counts, tick) {
    this.counts = counts ? Uint32Array.from(counts) : new Uint32Array(PARTS * ROWS * EACH);
    this.part = counts ? partOf(tick) : -1; // so that it goes on counting there
  }

  /** Takes in a look at the island. What was seen at this time of the day before makes room for it. */
  hear(now) {
    const part = partOf(now.tick);
    if (part !== this.part) this.counts.fill(0, part * ROWS * EACH, (part + 1) * ROWS * EACH);
    this.part = part;
    for (let i = 0; i < now.energy.length; i++) {
      const is = at(now, i);
      if (is >= 0) this.counts[(part * ROWS + this.row(now.trade?.[i] ?? -1)) * EACH + is]++;
    }
  }

  row(trade) {
    return trade >= 0 ? trade : ROWS - 1;
  }

  /** The shares of people of a trade who were at each thing in one part of the day, or null where nobody knows. */
  shares(trade, part) {
    const from = (part * ROWS + this.row(trade)) * EACH;
    const all = this.counts.subarray(from, from + EACH);
    const sum = all.reduce((a, b) => a + b, 0);
    return sum ? Array.from(all, (n) => n / sum) : null;
  }
}
