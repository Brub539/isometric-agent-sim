// What people have put up, as it stands on the island: which piece on which tile, and what it joins.

import { DECK, KEEP, TOWER } from "./works.js";

export class Layout {
  /** `all`: pieces as works.js draws them. `width`: tiles along a row of the island. */
  constructor(all, width) {
    this.all = all;
    this.high = new Map();
    for (const { x, y, what } of all)
      if (what === TOWER || what === KEEP) this.high.set(Math.floor(y) * width + Math.floor(x), DECK);
  }

  /** How high above the ground somebody on tile t stands. */
  deck(t) {
    return this.high.get(t) ?? 0;
  }
}
