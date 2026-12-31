// The whole island in a corner, from straight above and turned like the large picture: a dot for each
// settlement, in the colour of its largest group, their land in a breath of it, a ring where a home is attacked, and a frame around what is in view there.

import { BLOCK } from "./groups.js";
import { light } from "./light.js";
import { RAID_SHOWS } from "./past.js";
import { Settlements } from "./settlements.js";

const CLAIMS = 0.75; // how much the land shows whose it is
const EDGE = 7; // pixels around the land
const ALARM = "#d9342b"; // the ring around a raid
const CLOSE = 5.5; // tiles across the screen around a raid, close enough for its roof to open
const FINGER = 18; // pixels from a settlement within which a tap means it

export class MiniMap {
  /** `ground`: the Ground whose colours it shows. `wide`: pixels along each side. */
  constructor(view, ground, wide) {
    const { land } = view;
    Object.assign(this, { view, ground, wide });
    const { x, y } = land.middle();
    const reach = Math.max(...land.rim().map(([a, b]) => Math.hypot(a - x, b - y)));
    this.middle = [x, y];
    Object.assign(this, { settlements: new Settlements(), attacked: [] });
    this.size = (wide / 2 - EDGE) / reach; // pixels for a tile
    const picture = document.createElement("canvas");
    this.picture = Object.assign(picture, { width: land.width, height: land.height });
    const claims = document.createElement("canvas");
    this.claims = Object.assign(claims, { width: Math.ceil(land.width / BLOCK), height: Math.ceil(land.height / BLOCK) });
  }

  /** Paints the land, a pixel for each tile. */
  paint() {
    this.painted = this.ground.painted;
    const { land } = this.view;
    const g = this.picture.getContext("2d");
    const image = g.createImageData(land.width, land.height);
    const { pixels } = this.ground; // its fourth channel is snow
    for (let t = 0; t < land.kind.length; t++) {
      const snow = pixels[t * 4 + 3] / 255;
      for (let k = 0; k < 3; k++) image.data[t * 4 + k] = pixels[t * 4 + k] + (250 - pixels[t * 4 + k]) * snow;
      image.data[t * 4 + 3] = land.offshore[t] ? 0 : 255;
    }
    g.putImageData(image, 0, 0);
  }

  /** Paints who holds which land, a pixel for each block. */
  claim() {
    this.claimed = this.view.groups.seen;
    if (!this.view.groups.land) return;
    const g = this.claims.getContext("2d");
    const image = g.createImageData(this.claims.width, this.claims.height);
    const [first, second] = this.view.groups.claims(-1, true);
    // Land in dispute has the colour of both, by turns.
    for (let b = 0; b < first.length; b += 4) {
      const both = second[b + 3] && ((b / 4) % this.claims.width) + Math.floor(b / 4 / this.claims.width);
      const from = both % 2 ? second : first;
      image.data.set(from.subarray(b, b + 3), b);
      image.data[b + 3] = Math.min(255, 1.4 * from[b + 3]);
    }
    g.putImageData(image, 0, 0);
  }

  place(x, y) {
    const [sin, cos] = this.angle;
    const [dx, dy] = [x - this.middle[0], y - this.middle[1]];
    const half = this.wide / 2;
    return [half + (dx * cos - dy * sin) * this.size, half + (dx * sin + dy * cos) * this.size];
  }

  draw(g) {
    const { view, wide, size } = this;
    const { camera, land } = view;
    if (this.painted !== this.ground.painted) this.paint();
    this.angle = [Math.sin(camera.now.turn), Math.cos(camera.now.turn)];
    g.clearRect(0, 0, wide, wide);
    g.save();
    g.translate(wide / 2, wide / 2);
    g.rotate(camera.now.turn);
    g.scale(size, size);
    g.drawImage(this.picture, -this.middle[0], -this.middle[1], land.width, land.height);
    if (this.claimed !== view.groups.seen) this.claim();
    g.globalCompositeOperation = "source-atop"; // not on the sea
    g.globalAlpha = CLAIMS;
    g.drawImage(this.claims, -this.middle[0], -this.middle[1], this.claims.width * BLOCK, this.claims.height * BLOCK);
    g.restore();
    const { dark } = light(view.now.tick, view.season(), view.storm);
    g.globalCompositeOperation = "source-atop";
    g.fillStyle = `rgb(8 22 48 / ${0.55 * dark})`;
    g.fillRect(0, 0, wide, wide);
    g.globalCompositeOperation = "source-over";
    g.strokeStyle = "#ffffff";
    g.lineWidth = 1.5;
    g.beginPath();
    for (const [x, y] of [[0, 0], [1, 0], [1, 1], [0, 1]])
      g.lineTo(...this.place(...camera.under(x * camera.wide, y * camera.high)));
    g.closePath();
    g.stroke();
    for (const { x, y, count, group } of this.settlements.of(view.now))
      this.dot(g, x, y, 2 + Math.sqrt(count) / 2, view.groups.colour(group));
    this.pulse(g);
    const i = view.selected;
    if (i >= 0) this.dot(g, ...view.moves.place(i), 4, view.groups.of(view.now, i, i));
  }

  /** Where a home is under attack a slow ring goes out. */
  pulse(g) {
    const { moves, past, land } = this.view;
    this.attacked = [];
    for (const [t, since] of past.raids) {
      const age = (moves.time - since) / RAID_SHOWS;
      const [x, y] = land.centre(t);
      this.attacked.push({ x, y, far: this.view.camera.span(CLOSE) });
      g.globalAlpha = Math.max(0, 1 - age);
      for (const [colour, wide] of [["#ffffff", 4], [ALARM, 2]]) {
        Object.assign(g, { strokeStyle: colour, lineWidth: wide });
        g.beginPath();
        g.arc(...this.place(x, y), 5 + 11 * age, 0, 7);
        g.stroke();
      }
    }
    Object.assign(g, { globalAlpha: 1, strokeStyle: "#ffffff", lineWidth: 1.5 });
  }

  dot(g, x, y, radius, colour) {
    g.fillStyle = colour;
    g.beginPath();
    g.arc(...this.place(x, y), radius, 0, 7);
    g.fill();
    g.stroke();
  }

  /** Whether the large picture leaves out enough of the island for this map to be of use. */
  get needed() {
    const { camera } = this.view;
    return camera.now.far < camera.farthest * 0.6;
  }

  /** Where a tap on this map leads: to a raid or the settlement under it, or else to that point of the island. */
  under(px, py) {
    const far = ({ x, y }) => Math.hypot(...this.place(x, y).map((p, k) => p - [px, py][k]));
    for (const places of [this.attacked, this.settlements.all]) {
      const [nearest] = places.toSorted((a, b) => far(a) - far(b));
      if (nearest && far(nearest) < FINGER) return nearest.far ? nearest : { x: nearest.x, y: nearest.y };
    }
    const [sin, cos] = this.angle;
    const [a, b] = [px, py].map((p) => (p - this.wide / 2) / this.size);
    return { x: this.middle[0] + a * cos + b * sin, y: this.middle[1] + b * cos - a * sin };
  }
}
