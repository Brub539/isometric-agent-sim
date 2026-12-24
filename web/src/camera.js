// Where the picture looks: a point of the world in the middle, and the width of a tile in pixels.

import { clamp } from "./theme.js";
import { RISE } from "./island.js";

const LARGEST = 120;

export class Camera {
  constructor(island) {
    this.island = island;
    this.x = island.width / 2;
    this.y = island.height / 2;
    this.size = 20;
    this.wide = this.high = 0;
  }

  /** Shows the whole island, or on a tall screen as much of it as fills the height well. */
  fit(wide, high) {
    this.wide = wide;
    this.high = high;
    const [left, top, right, bottom] = this.island.shores(1);
    const whole = Math.min((wide * 0.94) / (right - left), (high * 0.9) / (bottom - top));
    this.size = Math.min(whole * 2, Math.max(whole, (high * 0.6) / (bottom - top)));
    this.least = whole * 0.8;
    // The middle of the land, as a point on level ground.
    const across = left + right;
    const down = (top + bottom) * 2 + 1.5 * RISE * 4;
    this.x = (across + down) / 2;
    this.y = (down - across) / 2;
  }

  /** World to screen. */
  screen(x, y, z) {
    const [px, py] = this.island.place(x, y, z, this.size);
    const [cx, cy] = this.island.place(this.x, this.y, 1.5, this.size);
    return [this.wide / 2 + px - cx, this.high / 2 + py - cy];
  }

  /** The point of the world, on level ground, under a point of the screen. */
  under(sx, sy) {
    const a = ((sx - this.wide / 2) * 2) / this.size;
    const b = ((sy - this.high / 2) * 4) / this.size;
    return [this.x + (a + b) / 2, this.y + (b - a) / 2];
  }

  zoom(factor, sx = this.wide / 2, sy = this.high / 2) {
    const [x, y] = this.under(sx, sy);
    this.size = clamp(this.size * factor, this.least, LARGEST);
    const [x2, y2] = this.under(sx, sy);
    this.aim(this.x + x - x2, this.y + y - y2);
  }

  pan(dx, dy) {
    this.aim(...this.under(this.wide / 2 - dx, this.high / 2 - dy));
  }

  aim(x, y) {
    this.x = clamp(x, 0, this.island.width);
    this.y = clamp(y, 0, this.island.height);
  }

  /** Whether a point of the screen is in the picture, or near enough for something tall to reach in. */
  sees(sx, sy) {
    const m = this.size * 2;
    return sx > -m && sy > -m && sx < this.wide + m && sy < this.high + m * 1.5;
  }
}
