// The whole island in a corner, from straight above and turned like the large picture: a dot for each
// settlement, in the colour of its largest group, their land in a breath of it, a ring where a home is attacked, and a frame around what is in view there.

import { family } from "./calling.js";
import { finish, pauses } from "./chores.js";
import { BLOCK } from "./groups.js";
import { light } from "./light.js";
import { FRESH } from "./names.js";
import { RAID_SHOWS } from "./past.js";
import { Settlements } from "./settlements.js";
import { sights } from "./sights.js";

const CLAIMS = 0.75; // how much the land shows whose it is
const EDGE = 7; // pixels around the land
const ALARM = "#d9342b"; // the ring around a raid
const CLOSE = 5.5; // tiles across the screen around a raid, close enough for its roof to open
const GREAT = 160; // tiles along the side of a map from which on it opens large before one goes anywhere
const CLOSE_BY = 26; // tiles across the screen around a settlement that one goes to on it
const WATER = [86, 160, 200]; // rivers and lakes
const HERD = "#5a3414"; // the animals of the great herds
const FINGER = 18; // pixels from a settlement within which a tap means it

export class MiniMap {
  /** `ground`: the Ground whose colours it shows. `wide`: pixels along each side. */
  constructor(view, ground, wide) {
    const { land } = view;
    Object.assign(this, { view, ground, wide });
    const { x, y } = land.middle();
    const reach = Math.max(...land.rim().map(([a, b]) => Math.hypot(a - x, b - y)));
    this.middle = [x, y];
    Object.assign(this, { settlements: new Settlements(), attacked: [], sights: [] });
    Object.assign(this, { reach, open: false });
    this.fit(wide);
    const picture = document.createElement("canvas");
    this.picture = Object.assign(picture, { width: land.width, height: land.height });
    const claims = document.createElement("canvas");
    this.claims = Object.assign(claims, { width: Math.ceil(land.width / BLOCK), height: Math.ceil(land.height / BLOCK) });
  }

  /** Whether a tap opens it first. */
  get opens() {
    return this.view.land.width >= GREAT && !this.open;
  }

  /** So many pixels along each side now. */
  fit(wide) {
    this.wide = wide;
    this.size = (wide / 2 - EDGE) / this.reach; // pixels for a tile
  }

  /** Paints the land, a pixel for each tile. */
  *paint() {
    this.painted = this.ground.painted;
    const { land, now: { wet } } = this.view;
    const g = this.picture.getContext("2d");
    const image = g.createImageData(land.width, land.height);
    const { pixels } = this.ground; // its fourth channel is snow
    for (let t = 0; t < land.kind.length; t++) {
      if (pauses(t)) yield;
      const water = land.kind[t] === FRESH || (wet[t] && land.kind[t] > FRESH);
      const snow = water ? 0 : pixels[t * 4 + 3] / 255;
      for (let k = 0; k < 3; k++) image.data[t * 4 + k] = water ? WATER[k] : pixels[t * 4 + k] + (250 - pixels[t * 4 + k]) * snow;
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
    if (this.painted === undefined) finish(this.paint());
    else if (this.painted !== this.ground.painted) view.chores.begin("map", 0, () => this.paint());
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
    this.herds(g);
    const places = this.settlements.of(view.now, view.chores.time);
    for (const { x, y, count, group } of places)
      this.dot(g, x, y, (this.open ? 5 : 2) + Math.sqrt(count) / 2, view.groups.colour(group));
    this.sights = this.open ? sights(view) : [];
    if (this.open) this.write(g, places);
    for (const boat of view.fleet.rows) if (boat?.built) this.dot(g, boat.x, boat.y, this.open ? 3 : 1.6, "#ffffff");
    this.pulse(g);
    const i = view.selected;
    if (i >= 0) this.dot(g, ...view.moves.place(i), 4, view.groups.of(view.now, i, i));
  }

  /** A brown speck for each animal of the great herds, so that one sees them cross the land. */
  herds(g) {
    const { adrove, ax, ay, afood } = this.view.now;
    if (!adrove) return; // an island that has just begun
    const wide = this.open ? 2.4 : 1.4;
    g.fillStyle = HERD;
    for (let a = 0; a < adrove.length; a++) {
      if (adrove[a] < 0 || afood[a] <= 0) continue;
      const [x, y] = this.place(ax[a], ay[a]);
      g.fillRect(x - wide / 2, y - wide / 2, wide, wide);
    }
  }

  /** Beside each settlement whose it mostly is and how many live there, the largest first, where there is room. */
  write(g, places) {
    const taken = [...places, ...this.sights].map(({ x, y }) => {
      const [a, b] = this.place(x, y);
      return [a - 9, b - 9, a + 9, b + 9];
    });
    const free = (box) => !taken.some((other) => box[0] < other[2] && other[0] < box[2] && box[1] < other[3] && other[1] < box[3]);
    Object.assign(g, { font: "600 12px Inter, system-ui, sans-serif", textBaseline: "middle", lineJoin: "round", strokeStyle: "rgb(8 30 42 / 0.75)", lineWidth: 3 });
    // Wonders come first, because there are few, and are set apart by a slant and a diamond.
    const people = places.toSorted((a, b) => b.count - a.count).map(({ x, y, count, house }) => ({ x, y, text: `${family(house)}, ${count}` }));
    for (const { x, y, name, text = name } of [...this.sights, ...people]) {
      g.font = `${name ? "italic " : ""}600 12px Inter, system-ui, sans-serif`;
      if (name) this.diamond(g, ...this.place(x, y));
      const [a, b] = this.place(x, y);
      const long = g.measureText(text).width;
      const spots = [[a + 12, b], [a - 12 - long, b], [a - long / 2, b + 18], [a - long / 2, b - 18]];
      const spot = spots.find(([u, v]) => u > 2 && u + long < this.wide - 2 && free([u, v - 7, u + long, v + 7]));
      if (!spot) continue;
      taken.push([spot[0], spot[1] - 7, spot[0] + long, spot[1] + 7]);
      g.strokeText(text, ...spot);
      Object.assign(g, { fillStyle: "#ffffff" });
      g.fillText(text, ...spot);
    }
    Object.assign(g, { strokeStyle: "#ffffff", lineWidth: 1.5 });
  }

  diamond(g, x, y) {
    g.beginPath();
    for (const [a, b] of [[0, -4.5], [4.5, 0], [0, 4.5], [-4.5, 0]]) g.lineTo(x + a, y + b);
    g.closePath();
    g.stroke();
    g.fillStyle = "#ffffff";
    g.fill();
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
    return this.open || camera.now.far < camera.farthest * 0.6;
  }

  /** Where a tap on this map leads: to a raid, a boat or the settlement under it, or else to that point of the island. */
  under(px, py) {
    const far = ({ x, y }) => Math.hypot(...this.place(x, y).map((p, k) => p - [px, py][k]));
    const boats = this.view.fleet.rows.filter((boat) => boat?.built);
    for (const places of [this.attacked, boats, [...this.settlements.all, ...this.sights]]) {
      const [nearest] = places.toSorted((a, b) => far(a) - far(b));
      if (nearest && far(nearest) < FINGER) {
        const { camera, land } = this.view;
        const { x, y, about, wide, turn } = nearest;
        if (about) {
          const round = turn === undefined ? 0 : Math.round((camera.goal.turn - turn) / (2 * Math.PI)); // the short way
          return { x, y, about, far: camera.span(wide), ...(turn === undefined ? {} : { turn: turn + 2 * Math.PI * round }) };
        }
        const close = land.width >= GREAT ? { far: Math.min(camera.goal.far, camera.span(CLOSE_BY)) } : {};
        return nearest.far ? nearest : { x: nearest.x, y: nearest.y, ...close };
      }
    }
    const [sin, cos] = this.angle;
    const [a, b] = [px, py].map((p) => (p - this.wide / 2) / this.size);
    return { x: this.middle[0] + a * cos + b * sin, y: this.middle[1] + b * cos - a * sin };
  }
}
