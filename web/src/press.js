// How crowded it is where. In the world any number may stand on one tile, each with all it owns. Where many do, a picture
// that shows everything shows nothing: there what matters least steps back, see people.js, talk.js, hay.js and bodies.js.

import { clamp } from "./theme.js";

const REACH = 2; // tiles around a place that count
const [FEW, MANY] = [8, 24]; // people and animals in there from which on it gets crowded, and with which it is
const EASES = 0.25; // how much of a change shows after one look: nobody grows or shrinks with a jerk

export class Press {
  constructor(land) {
    const { width, height } = land;
    Object.assign(this, { land, shares: new Float32Array(width * height), sums: new Float32Array((width + 1) * (height + 1)) });
  }

  /** After every look at the world. */
  read({ px, py, energy, below, ax, ay, afood, ahid }) {
    const { land, sums, shares } = this;
    const [w, h] = [land.width, land.height];
    sums.fill(0);
    const add = (x, y) => sums[(Math.min(h - 1, y | 0) + 1) * (w + 1) + Math.min(w - 1, x | 0) + 1]++;
    for (let i = 0; i < px.length; i++) if (energy[i] > 0 && !(below?.[i] >= 0)) add(px[i], py[i]);
    for (let a = 0; a < ax.length; a++) if (afood[a] > 0 && !ahid?.[a]) add(ax[a], ay[a]);
    // All that stand above and to the left of each corner: any square is then the sum of four of them.
    for (let y = 1; y <= h; y++) for (let x = 1, row = 0; x <= w; x++) sums[y * (w + 1) + x] = (row += sums[y * (w + 1) + x]) + sums[(y - 1) * (w + 1) + x];
    const ease = this.known ? EASES : 1;
    this.known = true;
    for (let y = 0; y < h; y++)
      for (let x = 0; x < w; x++) {
        const [l, r, u, d] = [Math.max(0, x - REACH), Math.min(w, x + REACH + 1), Math.max(0, y - REACH) * (w + 1), Math.min(h, y + REACH + 1) * (w + 1)];
        const goal = clamp((sums[d + r] - sums[d + l] - sums[u + r] + sums[u + l] - FEW) / (MANY - FEW));
        shares[y * w + x] += (goal - shares[y * w + x]) * ease;
      }
  }

  /** From 0, room enough, to 1, a crowd. Changes evenly between the middles of tiles. */
  at(x, y) {
    const { shares } = this;
    const { width: w, height: h } = this.land;
    const [u, v] = [clamp(x - 0.5, 0, w - 1.001), clamp(y - 0.5, 0, h - 1.001)];
    const [i, j] = [u | 0, v | 0];
    const [a, b, t] = [u - i, v - j, j * w + i];
    return (shares[t] * (1 - a) + shares[t + 1] * a) * (1 - b) + (shares[t + w] * (1 - a) + shares[t + w + 1] * a) * b;
  }
}
