// The living island on screen: the land, and everything that moves between two ticks.

import { Camera } from "./camera.js";
import { Families } from "./families.js";
import { DEEP, Island, RISE } from "./island.js";
import { ADULT, DAY, FRESH, SEA } from "./names.js";
import { night, rain } from "./sky.js";
import * as sprites from "./sprites.js";
import { chance, clamp } from "./theme.js";

const MAP = 30; // below this tile width there is only the land, its water and its people
const CLOSE = 60; // from this one on every plant is drawn; before that it makes the ground greener
const NEARBY = 7; // tiles around whoever is followed: what grows and moves here is always drawn
const BASE = 34; // tile width of the picture used when much of the island is in view
const LIVE_TILES = 1300; // up to here every tile is painted afresh each frame
const REPAINT = 40; // ticks after which the ground is coloured anew
const DAWN_TO_DUSK = 0.6; // of a day

/** What is read from the engine after every batch of ticks. */
const FOLLOWED = [
  ...["px", "py", "energy", "cap", "age", "uid", "line", "last_action", "heading", "carried", "genes"],
  ...["ax", "ay", "akind", "afood", "aheading", "plantx", "planty", "look", "biomass", "wet", "moist"],
  ...["burning", "hearth", "pile_look", "weather"],
];
const LAND = ["level", "kind", "warmth", "flowx", "flowy"];
const MEAT = 8;
const BODY_GENES = 11;
const SIZE_GENE = 4;

export class WorldView {
  constructor(engine) {
    this.engine = engine;
    this.selected = -1;
    this.time = 0;
  }

  /** Call after the engine has begun a new island. */
  begin() {
    const e = this.engine;
    const land = { width: e.width, height: e.height };
    for (const name of LAND) land[name] = e.get(name).slice();
    this.island = new Island(land);
    this.camera = new Camera(this.island);
    this.families = new Families();
    this.picture = this.painting = this.tinted = null;
    this.before = this.now = null;
    this.select(-1);
    this.look();
  }

  /** Takes a new look at the world. Call after every batch of ticks. */
  look() {
    const now = { tick: this.engine.get("tick")[0] };
    for (const name of FOLLOWED) now[name] = this.engine.get(name).slice();
    this.before = this.now && now.tick - this.now.tick <= 3 ? this.now : now;
    this.now = now;
    const s = this.selected;
    if (s >= 0 && (now.uid[s] !== this.uid || now.energy[s] <= 0)) this.select(-1);
  }

  select(i) {
    this.selected = i;
    this.uid = i >= 0 ? this.now.uid[i] : -1;
    this.follow = i >= 0;
  }

  /** From 0 in the night to 1 at noon. */
  daylight() {
    const at = (this.now.tick % DAY) / DAY / DAWN_TO_DUSK;
    return at > 1 ? 0 : Math.sin(at * Math.PI) ** 0.6;
  }

  tileAt(x, y) {
    const { width: w, height: h } = this.island;
    return clamp(y | 0, 0, h - 1) * w + clamp(x | 0, 0, w - 1);
  }

  /** A point of the ground, on screen. */
  spot(x, y) {
    return this.camera.screen(x, y, this.island.ground(this.tileAt(x, y)));
  }

  /** The forager drawn closest to a point of the screen, or -1. */
  at(sx, sy, reach = 26) {
    let best = -1;
    let near = reach * reach;
    for (let i = 0; i < this.now.px.length; i++) {
      if (this.now.energy[i] <= 0) continue;
      const [x, y] = this.spot(...this.where(i, 1));
      const d = (x - sx) ** 2 + (y - this.stature(i) / 2 - sy) ** 2;
      if (d < near) [near, best] = [d, i];
    }
    return best;
  }

  /** Where forager i is between two looks. */
  where(i, blend) {
    const [a, b] = [this.before, this.now];
    const far = Math.abs(a.px[i] - b.px[i]) + Math.abs(a.py[i] - b.py[i]) > 4;
    if (a.uid[i] !== b.uid[i] || far) return [b.px[i], b.py[i]];
    return [a.px[i] + (b.px[i] - a.px[i]) * blend, a.py[i] + (b.py[i] - a.py[i]) * blend];
  }

  /** Height of a forager on screen. Children are small, and genes make a difference. */
  stature(i) {
    const grown = clamp(this.now.age[i] / ADULT);
    const size = this.now.genes[i * BODY_GENES + SIZE_GENE];
    return Math.max(8, this.camera.size * (0.42 + 0.58 * grown) * (0.78 + 0.35 * size));
  }

  /** Colours the ground by what it is, how moist it is and how much grows on it. */
  tint() {
    const { now, island } = this;
    const growth = new Float32Array(island.kind.length);
    now.plantx.forEach((x, f) => {
      if (x >= 0) growth[now.planty[f] * island.width + x] = Math.max(0, now.biomass[f] - 0.12);
    });
    island.tint({ wet: now.wet, moist: now.moist, growth });
    this.tinted = now.tick;
  }

  /** Paints the whole island, a few tiles at a time. */
  repaint(budget) {
    const box = this.island.box(BASE);
    if (!this.painting) {
      const tiles = [];
      this.island.backToFront((t) => tiles.push(t));
      const canvas = sprites.maker.canvas(box[2], box[3]);
      this.painting = { tiles, next: 0, tick: this.now.tick, canvas };
    }
    const p = this.painting;
    const g = p.canvas.getContext("2d");
    g.setTransform(1, 0, 0, 1, -box[0], -box[1]);
    const end = Math.min(p.tiles.length, p.next + budget);
    for (; p.next < end; p.next++) this.island.tile(g, p.tiles[p.next], BASE);
    if (p.next === p.tiles.length) [this.picture, this.painting] = [p, null];
  }

  /** Draws everything. `blend`, 0 to 1, is how far the clock is from the last look towards this one. */
  draw(g, wide, high, blend, dt) {
    const { camera, island, now } = this;
    [camera.wide, camera.high] = [wide, high];
    this.time += dt;
    if (this.follow && this.selected >= 0) {
      const [x, y] = this.where(this.selected, blend);
      const k = 1 - Math.exp(-dt * 5);
      camera.aim(camera.x + (x - camera.x) * k, camera.y + (y - camera.y) * k);
    }
    if (this.tinted === null || Math.abs(now.tick - this.tinted) > REPAINT) this.tint();
    g.fillStyle = DEEP;
    g.fillRect(0, 0, wide, high);
    island.sea(g, camera.screen(0, 0, 0), camera.size);

    const things = new Map(); // what stands on each tile, so that hills hide what is behind them
    this.put = (x, y, draw) => {
      const t = this.tileAt(x, y);
      if (!things.has(t)) things.set(t, []);
      things.get(t).push({ depth: x + y, draw });
    };
    const map = camera.size < MAP;
    if (!map) this.putNature(g, blend);
    this.putPeople(g, blend);
    const inView = (wide / camera.size) * ((high + camera.size * 3) / camera.size) * 4;
    if (inView < LIVE_TILES) {
      this.drawTiles(g, things);
      this.shade(g);
    } else {
      this.drawPicture(g);
      if (map) this.shade(g);
      const row = (t) => (t % island.width) + ((t / island.width) | 0);
      for (const t of [...things.keys()].sort((a, b) => row(a) - row(b))) stand(things.get(t));
      if (!map) this.shade(g);
    }
  }

  /** Whether a point is near whoever is followed; with nobody followed, whether it is `otherwise` drawn. */
  nearby(blend) {
    if (this.selected < 0) return (x, y, otherwise) => otherwise;
    const [u, v] = this.where(this.selected, blend);
    return (x, y) => Math.hypot(x - u, y - v) < NEARBY;
  }

  /** Plants, meat, fires and animals. */
  putNature(g, blend) {
    const { camera, now, before: b } = this;
    const { size } = camera;
    const w = this.island.width;
    const near = this.nearby(blend);
    for (let f = 0; f < now.plantx.length; f++) {
      if (now.plantx[f] < 0 || !near(now.plantx[f], now.planty[f], size >= CLOSE)) continue;
      const x = now.plantx[f] + 0.32 + 0.36 * chance(f, 1);
      const y = now.planty[f] + 0.32 + 0.36 * chance(f, 2);
      const at = this.spot(x, y);
      const full = (now.biomass[f] - 0.12) / 0.88;
      if (camera.sees(...at)) this.put(x, y, () => sprites.plant(g, now.look[f], ...at, size, full));
    }
    for (let t = 0; t < now.pile_look.length; t++) {
      const fire = now.burning[t] || now.hearth[t];
      if (now.pile_look[t] !== MEAT && !fire) continue;
      const x = (t % w) + 0.5;
      const y = ((t / w) | 0) + 0.5;
      const at = this.spot(x, y);
      if (!camera.sees(...at)) continue;
      if (fire) this.put(x, y, () => sprites.flame(g, ...at, size * 0.9, this.time));
      else this.put(x, y, () => sprites.meat(g, ...at, size));
    }
    for (let a = 0; a < now.ax.length; a++) {
      if (now.afood[a] <= 0) continue;
      const step = Math.abs(b.ax[a] - now.ax[a]) + Math.abs(b.ay[a] - now.ay[a]);
      const k = b.afood[a] <= 0 || step > 5 ? 1 : blend;
      const x = b.ax[a] + (now.ax[a] - b.ax[a]) * k;
      const y = b.ay[a] + (now.ay[a] - b.ay[a]) * k;
      const at = this.spot(x, y);
      if (!camera.sees(...at) || !near(x, y, true)) continue;
      const heading = now.aheading[a];
      const pose = { left: heading > 3 && heading < 8, lying: !step, stride: (this.time * 3 + a * 0.37) % 1 };
      this.put(x, y, () => sprites.animal(g, now.akind[a], ...at, size, pose));
    }
  }

  putPeople(g, blend) {
    const { camera, now, island } = this;
    const dark = this.daylight() < 0.15;
    for (let i = 0; i < now.px.length; i++) {
      if (now.energy[i] <= 0) continue;
      const [x, y] = this.where(i, blend);
      const [sx, sy] = this.spot(x, y);
      if (!camera.sees(sx, sy)) continue;
      const act = now.last_action[i];
      const walks = act >= 1 && act <= 8;
      const t = this.tileAt(x, y);
      const lift = now.carried[i] ? camera.size * 0.55 : 0;
      const pose = {
        facing: walks ? act : now.heading[i],
        stride: walks ? (this.time * 2.2 + i * 0.13) % 1 : -1,
        swims: !lift && (island.kind[t] === SEA || (island.kind[t] === FRESH && now.wet[t] > 0)),
        asleep: act === 0 && dark,
      };
      const tall = this.stature(i);
      const colour = this.families.of(now, i, this.selected);
      this.put(x, y + (lift ? 0.01 : 0), () => {
        if (i === this.selected) ring(g, sx, sy, tall);
        sprites.forager(g, sx, sy - lift, tall, colour, pose);
      });
    }
  }

  /** The tiles in view, painted afresh, crisp and in the right order. */
  drawTiles(g, things) {
    const { camera, island } = this;
    const { size, wide, high } = camera;
    const { width: w, height: h } = island;
    const [ox, oy] = camera.screen(0, 0, 0);
    g.save();
    g.translate(ox, oy);
    // Only the diagonals that can be seen, with room for hills that reach up into view.
    const first = Math.max(0, Math.floor((-oy * 4) / size) - 3);
    const last = Math.min(w + h - 2, Math.ceil(((high - oy) * 4) / size + island.top * RISE * 4) + 2);
    const from = Math.floor((-ox * 2) / size) - 2;
    const to = Math.ceil(((wide - ox) * 2) / size) + 2;
    for (let d = first; d <= last; d++) {
      const start = Math.max(0, d - h + 1, Math.ceil((d + from) / 2));
      const end = Math.min(w, d + 1, (d + to) / 2);
      for (let x = start; x < end; x++) {
        const t = (d - x) * w + x;
        island.tile(g, t, size);
        if (island.kind[t] === FRESH && this.now.wet[t]) this.stream(g, t, x, d - x);
        if (!things.has(t)) continue;
        g.translate(-ox, -oy);
        stand(things.get(t));
        g.translate(ox, oy);
      }
    }
    g.restore();
  }

  drawPicture(g) {
    const { camera, now } = this;
    if (!this.picture) this.repaint(Infinity);
    else if (this.painting || Math.abs(now.tick - this.picture.tick) > REPAINT) this.repaint(500);
    const [ox, oy] = camera.screen(0, 0, 0);
    const k = camera.size / BASE;
    const box = this.island.box(BASE);
    g.imageSmoothingQuality = "high";
    g.drawImage(this.picture.canvas, ox + box[0] * k, oy + box[1] * k, box[2] * k, box[3] * k);
  }

  /** Strokes that run with a river. */
  stream(g, t, x, y) {
    const { island, camera, time } = this;
    const fx = island.flowx[t];
    const fy = island.flowy[t];
    if (!fx && !fy) return;
    g.strokeStyle = "rgba(230,250,253,0.65)";
    g.lineWidth = Math.max(1, camera.size / 45);
    const seed = chance(t, 7);
    const along = (flow, p, side) => (flow > 0 ? p : flow < 0 ? 1 - p : side);
    for (const k of [0, 0.5]) {
      const p = (time * 0.8 + seed + k) % 1;
      const side = 0.3 + 0.4 * ((seed * 7 + k * 1.3) % 1);
      const [u, v] = [x + along(fx, p, side), y + along(fy, p, side)];
      g.beginPath();
      g.moveTo(...island.place(u, v, island.ground(t), camera.size));
      g.lineTo(...island.place(u - fx * 0.2, v - fy * 0.2, island.ground(t), camera.size));
      g.stroke();
    }
  }

  /** Night and weather over what has been drawn so far. */
  shade(g) {
    const { camera, now, island } = this;
    const { wide, high, size } = camera;
    const fires = [];
    now.hearth.forEach((lit, t) => {
      if (!lit && !now.burning[t]) return;
      const at = this.spot((t % island.width) + 0.5, ((t / island.width) | 0) + 0.5);
      if (camera.sees(...at)) fires.push([...at, size * 2.6]);
    });
    night(g, wide, high, this.daylight(), fires);
    if (now.weather[0] > 0) rain(g, wide, high, this.time);
  }
}

const stand = (list) => list.sort((a, b) => a.depth - b.depth).forEach((thing) => thing.draw());

function ring(g, x, y, tall) {
  g.fillStyle = "rgba(255,255,255,0.35)";
  g.strokeStyle = "#ffffff";
  g.lineWidth = 2.5;
  g.beginPath();
  g.ellipse(x, y - 1, Math.max(13, tall * 0.6), Math.max(6.5, tall * 0.3), 0, 0, 7);
  g.fill();
  g.stroke();
}
