// The living island: a camera, everything that moves between two ticks, day, night and weather.

import { DEEP, Island, RISE } from "./island.js";
import * as sprites from "./sprites.js";
import { chance, clamp, css } from "./theme.js";
import { ADULT, SEA } from "./names.js";

const DX = [0, 1, 1, 0, -1, -1, -1, 0, 1], DY = [0, 0, 1, 1, 1, 0, -1, -1, -1];
const LIVE_TILES = 1300; // up to here every tile is painted afresh each frame, crisp and in the right order
const FAR = 36; // below this tile width the view is a map: plants are specks, and foragers stand out
const BASE = 34; // tile width of the picture used when more of the island is in view

/** Where on its tile plant f stands. */
const spot = (now, f) => [now.plantx[f] + 0.32 + 0.36 * chance(f, 1), now.planty[f] + 0.32 + 0.36 * chance(f, 2)];

export class WorldView {
  constructor(engine) {
    this.engine = engine;
    this.camera = { x: 0, y: 0, size: 20 }; // the world point in the middle, and the width of a tile in pixels
    this.colourOf = () => "#8b6cff";
    this.aside = 0; // how far right of the middle that point is shown, where a map covers one side
    this.selected = -1;
    this.follow = false;
    this.time = 0;
    this.floats = [];
  }

  /** Call after the engine has begun a new island. */
  begin() {
    const e = this.engine, w = e.set.width, h = e.set.height;
    const copy = (name, T) => T.from(e.get(name));
    this.island = new Island({
      width: w, height: h, level: copy("level", Int8Array), kind: copy("kind", Uint8Array), warmth: copy("warmth", Float64Array), body: copy("body", Int32Array),
      flowx: copy("flowx", Int8Array), flowy: copy("flowy", Int8Array),
    });
    this.selected = -1;
    this.uid = -1;
    this.follow = false;
    this.floats = [];
    this.picture = null;
    this.before = this.now = null;
    this.catchUp();
    this.before = this.now;
    this.camera.x = w / 2;
    this.camera.y = h / 2;
  }

  /** Takes a new look at the world. Call after every batch of ticks. */
  catchUp() {
    const e = this.engine, take = (name) => e.get(name).slice();
    const tick = e.get("tick")[0];
    this.before = this.now && tick - this.now.tick <= 3 ? this.now : null;
    const now = { tick };
    for (const n of ["px", "py", "energy", "cap", "age", "uid", "line", "last_action", "heading", "carried", "voice", "helped", "harmed", "hurt", "genes", "ax", "ay",
      "akind", "afood", "amode", "aheading", "plantx", "planty", "look", "biomass", "wet", "burning", "scorched", "moist", "hearth", "shelter", "pile_look", "weather", "acry"])
      now[n] = take(n);
    this.now = now;
    this.before ||= now;
    if (this.selected >= 0 && now.uid[this.selected] !== this.uid) this.lost?.(this.uid), (this.selected = -1), (this.follow = false);
    if (now.energy[this.selected] <= 0) this.lost?.(this.uid), (this.selected = -1), (this.follow = false);
    if (now !== this.before)
      for (let i = 0; i < now.px.length; i++) {
        if (now.energy[i] <= 0) continue;
        if (now.harmed[i] >= 0) this.float(i, "hit");
        else if (now.helped[i] >= 0) this.float(i, "gift");
        if (now.uid[i] !== this.before.uid[i] && now.age[i] < 3) this.float(i, "birth");
        if (now.voice[i] > 0 && now.last_action[i] !== this.before.last_action[i]) this.float(i, "call" + (now.voice[i] - 1));
      }
  }

  float(i, what) {
    if (this.floats.length < 60) this.floats.push({ x: this.now.px[i], y: this.now.py[i], what, born: this.time });
  }

  select(i) {
    this.selected = i;
    this.uid = i >= 0 ? this.now.uid[i] : -1;
    this.follow = i >= 0;
  }

  ground(x, y) {
    const { width: w, height: h } = this.island;
    return this.island.ground(clamp(y | 0, 0, h - 1) * w + clamp(x | 0, 0, w - 1));
  }

  /** World to screen. */
  screen(x, y, z) {
    const c = this.camera, [px, py] = this.island.place(x, y, z, c.size), [cx, cy] = this.island.place(c.x, c.y, 1.5, c.size);
    return [this.wide / 2 + this.aside + px - cx, this.high / 2 + py - cy];
  }

  /** The point of the world, on level ground, under a point of the screen. */
  under(sx, sy) {
    const c = this.camera, a = ((sx - this.wide / 2 - this.aside) * 2) / c.size, b = ((sy - this.high / 2) * 4) / c.size;
    return [c.x + (a + b) / 2, c.y + (b - a) / 2];
  }

  fit(wide, high) {
    this.wide = wide;
    this.high = high;
    const [left, top, right, bottom] = this.island.shores(1), size = Math.min((wide * 0.94) / (right - left), (high * 0.9) / (bottom - top));
    const a = left + right, b = (top + bottom) * 2 + 1.5 * RISE * 4; // the middle of the land, as a point on level ground
    this.camera = { x: (a + b) / 2, y: (b - a) / 2, size };
    this.least = this.camera.size * 0.8;
  }

  /** Looks at where most foragers are. */
  crowd(size) {
    const now = this.now, here = [];
    for (let i = 0; i < now.px.length; i++) if (now.energy[i] > 0) here.push([now.px[i], now.py[i]]);
    if (!here.length) return;
    const near = ([x, y]) => here.reduce((n, [a, b]) => n + ((a - x) ** 2 + (b - y) ** 2 < 36), 0);
    const best = here.filter((_, k) => k % 3 === 0).reduce((a, b) => (near(b) > near(a) ? b : a));
    this.camera.size = size;
    this.aim(...best);
  }

  zoom(factor, sx = this.wide / 2 + this.aside, sy = this.high / 2) {
    const [x, y] = this.under(sx, sy), c = this.camera;
    c.size = clamp(c.size * factor, this.least || 6, 120);
    const [x2, y2] = this.under(sx, sy);
    this.aim(c.x + x - x2, c.y + y - y2);
  }

  pan(dx, dy) {
    const [x, y] = this.under(this.wide / 2 + this.aside - dx, this.high / 2 - dy);
    this.follow = false;
    this.aim(x, y);
  }

  aim(x, y) {
    this.camera.x = clamp(x, 0, this.island.width);
    this.camera.y = clamp(y, 0, this.island.height);
  }

  /** The forager drawn closest to a point of the screen, or -1. */
  at(sx, sy, reach = 26) {
    const now = this.now;
    let best = -1, near = reach * reach;
    for (let i = 0; i < now.px.length; i++) {
      if (now.energy[i] <= 0) continue;
      const [x, y] = this.where(i, 1), s = this.stature(i);
      const [px, py] = this.screen(x, y, this.ground(x, y)), d = (px - sx) ** 2 + (py - s / 2 - sy) ** 2;
      if (d < near) (near = d), (best = i);
    }
    return best;
  }

  where(i, blend) {
    const a = this.before, b = this.now;
    if (a.uid[i] !== b.uid[i] || Math.abs(a.px[i] - b.px[i]) + Math.abs(a.py[i] - b.py[i]) > 4) return [b.px[i], b.py[i]];
    return [a.px[i] + (b.px[i] - a.px[i]) * blend, a.py[i] + (b.py[i] - a.py[i]) * blend];
  }

  /** Height of a forager on screen. Children are small, and genes make a difference. */
  stature(i) {
    const grown = clamp(this.now.age[i] / ADULT), size = this.now.genes[i * 11 + 4];
    return Math.max(9, this.camera.size * (0.42 + 0.58 * grown) * (0.78 + 0.35 * size));
  }

  /** Paints the whole island, with its plants as specks, a few tiles at a time. */
  repaint(budget) {
    const b = this.island.box(BASE), p = (this.painting ||= { tiles: [], next: 0, state: this.now, canvas: sprites.maker.canvas(b[2], b[3]) });
    if (!p.tiles.length) {
      this.island.backToFront((t) => p.tiles.push(t));
      p.plants = new Map();
      p.state.plantx.forEach((x, f) => x >= 0 && p.plants.set(p.state.planty[f] * this.island.width + x, f));
    }
    const g = p.canvas.getContext("2d");
    g.setTransform(1, 0, 0, 1, -b[0], -b[1]);
    const end = Math.min(p.tiles.length, p.next + budget);
    for (; p.next < end; p.next++) {
      const t = p.tiles[p.next], f = p.plants.get(t);
      this.island.tile(g, t, BASE, p.state);
      const full = f === undefined ? 0 : (p.state.biomass[f] - 0.12) / 0.88;
      if (full > 0.05) sprites.speck(g, p.state.look[f], ...this.island.place(...spot(p.state, f), this.island.ground(t), BASE), BASE * (0.07 + 0.06 * full));
    }
    if (p.next === p.tiles.length) (this.picture = { canvas: p.canvas, tick: p.state.tick }), (this.painting = null);
  }

  /** Draws everything. `blend` from 0 to 1 is how far the clock has moved from the last look towards this one. */
  draw(g, wide, high, blend, dt, light) {
    this.wide = wide;
    this.high = high;
    this.time += dt;
    const now = this.now, isl = this.island, c = this.camera, size = c.size, w = isl.width;
    if (this.follow && this.selected >= 0) {
      const [x, y] = this.where(this.selected, blend), k = 1 - Math.exp(-dt * 5);
      this.aim(c.x + (x - c.x) * k, c.y + (y - c.y) * k);
    }
    g.fillStyle = DEEP;
    g.fillRect(0, 0, wide, high);

    const far = size < FAR, inView = (wide / size) * ((high + size * 3) / size) * 4, crisp = inView < LIVE_TILES;
    // Sort what stands on each tile, so that hills hide what is behind them.
    const on = new Map(), put = (t, thing) => (on.has(t) ? on.get(t).push(thing) : on.set(t, [thing]));
    const margin = size * 2, seen = (sx, sy) => sx > -margin && sy > -margin && sx < wide + margin && sy < high + margin * 1.5;
    if (!far)
      for (let f = 0; f < now.plantx.length; f++) {
        if (now.plantx[f] < 0) continue;
        const [x, y] = spot(now, f), t = now.planty[f] * w + now.plantx[f];
        const [sx, sy] = this.screen(x, y, isl.ground(t));
        const full = (now.biomass[f] - 0.12) / 0.88;
        if (!seen(sx, sy)) continue;
        put(t, { d: x + y, draw: () => sprites.plant(g, now.look[f], sx, sy, size, full) });
      }
    for (let t = 0; t < now.pile_look.length; t++) {
      if (now.pile_look[t] < 0 && !now.burning[t] && !now.hearth[t] && !now.shelter[t]) continue;
      const x = (t % w) + 0.5, y = ((t / w) | 0) + 0.5, [sx, sy] = this.screen(x, y, isl.ground(t));
      if (!seen(sx, sy)) continue;
      put(t, { d: x + y - 0.3, draw: () => {
        if (now.shelter[t] > (far ? 0.4 : 0.02)) sprites.hut(g, sx, sy, size, now.shelter[t]);
        if (now.pile_look[t] === 8) sprites.meat(g, sx, sy, size);
        else if (now.pile_look[t] >= 0 && !far) sprites.plant(g, now.pile_look[t], sx, sy, size * 0.6, 0.5);
        if (now.burning[t] || now.hearth[t]) sprites.flame(g, sx, sy, size * (now.burning[t] ? 1.3 : 0.8), this.time);
      } });
    }
    for (let a = 0; a < now.ax.length; a++) {
      if (now.afood[a] <= 0) continue;
      const b = this.before, jump = b.afood[a] <= 0 || Math.abs(b.ax[a] - now.ax[a]) + Math.abs(b.ay[a] - now.ay[a]) > 5;
      const x = jump ? now.ax[a] : b.ax[a] + (now.ax[a] - b.ax[a]) * blend, y = jump ? now.ay[a] : b.ay[a] + (now.ay[a] - b.ay[a]) * blend;
      const [sx, sy] = this.screen(x, y, this.ground(x, y));
      if (!seen(sx, sy)) continue;
      const h = now.aheading[a], moving = !jump && (b.ax[a] !== now.ax[a] || b.ay[a] !== now.ay[a]);
      put((y | 0) * w + (x | 0), { d: x + y, draw: () => sprites.animal(g, now.akind[a], sx, sy, size, { left: DX[h] - DY[h] < 0, lying: !moving, stride: (this.time * 3 + a * 0.37) % 1 }) });
    }
    const heads = [];
    for (let i = 0; i < now.px.length; i++) {
      if (now.energy[i] <= 0) continue;
      const [x, y] = this.where(i, blend), t = (y | 0) * w + (x | 0), z = this.ground(x, y), [sx, sy] = this.screen(x, y, z);
      if (!seen(sx, sy)) continue;
      const s = this.stature(i), a = now.last_action[i], walks = a >= 1 && a <= 8, swims = isl.kind[t] === SEA || (isl.kind[t] === 1 && now.wet[t] > 0);
      const up = now.carried[i] ? size * 0.55 : 0;
      heads.push([i, sx, sy - up - s, s]);
      put(t, { d: x + y + (now.carried[i] ? 0.01 : 0), draw: () => {
        if (i === this.selected) this.ring(g, sx, sy, s);
        else if (far && !swims) sprites.halo(g, sx, sy - up, s);
        sprites.forager(g, sx, sy - up, s, this.colourOf(i), { facing: walks ? a : now.heading[i], stride: walks ? (this.time * 2.2 + i * 0.13) % 1 : -1, swims: swims && !up, asleep: a === 0 && light < 0.15 });
      } });
    }
    const stand = (t) => {
      const things = on.get(t);
      if (things) things.sort((a, b) => a.d - b.d).forEach((o) => o.draw());
    };

    if (crisp) {
      const [ox, oy] = this.screen(0, 0, 0);
      g.save();
      g.translate(ox, oy);
      const h = isl.height;
      // Only the diagonals that can be seen, and room for hills that reach up into view.
      const first = Math.max(0, Math.floor((-oy * 4) / size) - 3), last = Math.min(w + h - 2, Math.ceil(((high - oy) * 4) / size + isl.top * RISE * 4) + 2);
      const from = Math.floor((-ox * 2) / size) - 2, to = Math.ceil(((wide - ox) * 2) / size) + 2;
      for (let d = first; d <= last; d++)
        for (let x = Math.max(0, d - h + 1, Math.ceil((d + from) / 2)); x < Math.min(w, d + 1, (d + to) / 2); x++) {
          const t = (d - x) * w + x;
          isl.tile(g, t, size, now);
          this.water(g, t, x, d - x, size);
          if (on.has(t)) {
            g.translate(-ox, -oy);
            stand(t);
            g.translate(ox, oy);
          }
        }
      g.restore();
    } else {
      if (!this.picture) this.repaint(Infinity);
      else if (this.painting || now.tick - this.picture.tick > 40 || now.tick < this.picture.tick) this.repaint(500);
      const [ox, oy] = this.screen(0, 0, 0), k = size / BASE, b = isl.box(BASE);
      g.imageSmoothingQuality = "high";
      g.drawImage(this.picture.canvas, ox + b[0] * k, oy + b[1] * k, b[2] * k, b[3] * k);
      [...on.keys()].sort((a, b) => (a % w) + ((a / w) | 0) - (b % w) - ((b / w) | 0)).forEach(stand);
    }
    this.sky(g, wide, high, light);
    this.signs(g, heads, size);
  }

  /** Glints on the sea and strokes that run with the rivers. */
  water(g, t, x, y, size) {
    const isl = this.island, kind = isl.kind[t];
    if (kind > 1 || (kind === 1 && !this.now.wet[t])) return;
    const z = isl.ground(t), seed = chance(t, 7);
    g.strokeStyle = "rgba(230,250,253,0.65)";
    g.lineWidth = Math.max(1, size / 45);
    if (kind === 1 && (isl.flowx[t] || isl.flowy[t])) {
      for (const k of [0, 0.5]) {
        const p = (this.time * 0.8 + seed + k) % 1, side = 0.3 + 0.4 * ((seed * 7 + k * 1.3) % 1), fx = isl.flowx[t], fy = isl.flowy[t];
        const a = [x + (fx ? (fx > 0 ? p : 1 - p) : side), y + (fy ? (fy > 0 ? p : 1 - p) : side)];
        const [ax, ay] = isl.place(a[0], a[1], z, size), [bx, by] = isl.place(a[0] - fx * 0.2, a[1] - fy * 0.2, z, size);
        g.beginPath();
        g.moveTo(ax, ay);
        g.lineTo(bx, by);
        g.stroke();
      }
    } else if (seed < 0.3) {
      const p = Math.sin(this.time * 0.9 + seed * 60);
      if (p < 0.2) return;
      const [cx, cy] = isl.place(x + 0.5, y + 0.5, z, size);
      g.beginPath();
      g.moveTo(cx - size * 0.15 * p, cy);
      g.lineTo(cx + size * 0.15 * p, cy);
      g.stroke();
    }
  }

  ring(g, x, y, s) {
    g.strokeStyle = "#fff";
    g.lineWidth = 2.5;
    g.beginPath();
    g.ellipse(x, y - 1, s * 0.46, s * 0.22, 0, 0, 7);
    g.stroke();
  }

  /** Night, storm and drought. Fires light up the dark around them. */
  sky(g, wide, high, light) {
    const now = this.now, dark = clamp(0.62 * (1 - light / 0.45)), storm = now.weather[0] > 0;
    if (dark > 0.01) {
      const shade = (this.night ||= sprites.maker.canvas(1, 1)), k = 0.25;
      if (shade.width !== Math.ceil(wide * k) || shade.height !== Math.ceil(high * k)) (shade.width = Math.ceil(wide * k)), (shade.height = Math.ceil(high * k));
      const n = shade.getContext("2d");
      n.globalCompositeOperation = "copy";
      n.fillStyle = css([10, 22, 58], dark);
      n.fillRect(0, 0, shade.width, shade.height);
      n.globalCompositeOperation = "destination-out";
      for (let t = 0; t < now.hearth.length; t++) {
        if (!now.hearth[t] && !now.burning[t]) continue;
        const [x, y] = this.screen((t % this.island.width) + 0.5, ((t / this.island.width) | 0) + 0.5, this.island.ground(t)), r = this.camera.size * 2.6 * k;
        const glow = n.createRadialGradient(x * k, y * k, 0, x * k, y * k, r);
        glow.addColorStop(0, "rgba(0,0,0,0.95)");
        glow.addColorStop(1, "rgba(0,0,0,0)");
        n.fillStyle = glow;
        n.fillRect(x * k - r, y * k - r, 2 * r, 2 * r);
      }
      g.drawImage(shade, 0, 0, wide, high);
    }
    if (storm) {
      g.fillStyle = "rgba(38,54,72,0.28)";
      g.fillRect(0, 0, wide, high);
      g.strokeStyle = "rgba(214,232,244,0.42)";
      g.lineWidth = 1;
      g.beginPath();
      for (let k = 0; k < (wide * high) / 5200; k++) {
        const x = (chance(k, 1) * wide * 1.2 - this.time * 160 * (0.8 + chance(k, 3) * 0.4)) % (wide * 1.1), y = (chance(k, 2) * high + this.time * 900 * (0.8 + chance(k, 3) * 0.4)) % high;
        const px = x < 0 ? x + wide * 1.1 : x;
        g.moveTo(px, y);
        g.lineTo(px - 3, y + 15);
      }
      g.stroke();
    } else if (now.weather[1] > 0) {
      g.fillStyle = "rgba(255,186,84,0.10)";
      g.fillRect(0, 0, wide, high);
    }
  }

  /** Small signs over heads: births, blows, gifts, calls. They stay bright at night. */
  signs(g, heads, size) {
    this.floats = this.floats.filter((f) => this.time - f.born < 1.4);
    if (size > 11)
      for (const f of this.floats) {
        const p = (this.time - f.born) / 1.4, [x, y0] = this.screen(f.x, f.y, this.ground(f.x, f.y)), y = y0 - size * (1.15 + 0.5 * p), r = Math.max(4, size * 0.14);
        g.globalAlpha = 1 - p * p;
        if (f.what === "hit") {
          g.strokeStyle = "#ff5a4a";
          g.lineWidth = r * 0.45;
          g.beginPath();
          for (const a of [0.4, 1.45, 2.5]) g.moveTo(x - Math.cos(a) * r, y - Math.sin(a) * r), g.lineTo(x + Math.cos(a) * r, y + Math.sin(a) * r);
          g.stroke();
        } else if (f.what === "gift" || f.what === "birth") {
          g.fillStyle = f.what === "gift" ? "#ffd84a" : "#ff7fa8";
          g.beginPath();
          g.moveTo(x, y + r);
          g.bezierCurveTo(x - r * 2, y - r * 0.4, x - r * 0.8, y - r * 1.5, x, y - r * 0.4);
          g.bezierCurveTo(x + r * 0.8, y - r * 1.5, x + r * 2, y - r * 0.4, x, y + r);
          g.fill();
        } else {
          g.strokeStyle = ["#8fe3ff", "#ffe07a", "#ffb3d1"][+f.what[4]];
          g.lineWidth = Math.max(1.2, r * 0.25);
          for (const k of [0.5, 1]) {
            g.beginPath();
            g.arc(x, y + r, r * 1.6 * (k + p), -2.4, -0.74);
            g.stroke();
          }
        }
        g.globalAlpha = 1;
      }
    const chosen = heads.find((h) => h[0] === this.selected);
    if (chosen) {
      const [i, x, y, s] = chosen, full = clamp(this.now.energy[i] / this.now.cap[i]), w = Math.max(30, s * 0.8);
      g.fillStyle = "rgba(10,20,28,0.75)";
      g.beginPath();
      g.roundRect(x - w / 2 - 2, y - 13, w + 4, 8, 4);
      g.fill();
      g.fillStyle = full > 0.35 ? "#7fdc7a" : "#ff8a5c";
      g.beginPath();
      g.roundRect(x - w / 2, y - 11, Math.max(4, w * full), 4, 2);
      g.fill();
    }
  }
}
