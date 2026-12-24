// A finished run, played back from its record. It is seen through the same camera as the living island, but only what
// was written down is there: the land, the foragers, the weather. Plants and animals were not recorded one by one.

import { Island } from "./island.js";
import { WorldView } from "./world.js";
import { lifeOf, tile } from "./sums.js";

const DX = [0, 1, 1, 0, -1, -1, -1, 0, 1], DY = [0, 0, 1, 1, 1, 0, -1, -1, -1];

export class Replay extends WorldView {
  constructor(record) {
    super(null);
    this.record = record;
    const { width, height } = record.about, land = record.land, n = width * height, lives = record.lives, m = record.moments, none = [];
    this.island = record.island ||= new Island({ width, height, level: land.level, kind: land.kind, warmth: land.warmth });
    this.island.flowx = land.flowx;
    this.island.flowy = land.flowy;
    // Where each look at the island starts in the table of moments.
    this.starts = [];
    for (let k = 0; k < m.rows; k++) if (!k || m.tick[k] !== m.tick[k - 1]) this.starts.push(k);
    this.rows = lifeOf(record);
    const people = lives.rows, zeros = new Uint8Array(n);
    this.still = {
      cap: new Float32Array(people).fill(1), uid: lives.uid, line: lives.line, genes: lives.genes, carried: new Uint8Array(people), voice: new Uint8Array(people),
      helped: new Int32Array(people).fill(-1), harmed: new Int32Array(people).fill(-1), ax: none, ay: none, afood: none, akind: none, plantx: none, planty: none,
      wet: new Uint8Array(n).fill(1), burning: zeros, hearth: zeros, shelter: zeros, pile_look: new Int8Array(n).fill(-1),
    };
    this.seen = new Map();
    this.length = record.about.ended;
    this.go(this.length);
    this.camera.x = width / 2;
    this.camera.y = height / 2;
  }

  /** Everyone at the k-th look. One place in the lists for each life, so nobody changes places. */
  look(k) {
    let now = this.seen.get(k);
    if (now) return now;
    const { lives, moments: m, days } = this.record, people = lives.rows, end = this.starts[k + 1] ?? m.rows, tick = m.tick[this.starts[k]];
    now = { ...this.still, tick, px: new Float32Array(people), py: new Float32Array(people), energy: new Float32Array(people), age: new Float32Array(people), last_action: new Uint8Array(people), heading: new Uint8Array(people), at: new Int32Array(people).fill(-1) };
    for (let j = this.starts[k]; j < end; j++) {
      const i = this.rows.get(m.uid[j]);
      if (i === undefined) continue;
      now.px[i] = tile(m.x[j]);
      now.py[i] = tile(m.y[j]);
      now.energy[i] = Math.max(0.01, m.energy[j] / 255);
      now.age[i] = tick - lives.born[i] + lives.age_at_start[i];
      now.last_action[i] = m.action[j];
      now.at[i] = j;
    }
    const day = Math.min(days.rows - 1, Math.max(0, Math.round((tick - days.tick[0]) / this.record.about.rhythm.days)));
    now.weather = [days.storm[day], days.drought[day]];
    if (this.seen.size > 40) this.seen.clear();
    this.seen.set(k, now);
    return now;
  }

  /** Moves to a tick of the run. What lies between two looks is drawn as a straight walk from one to the other. */
  go(tick) {
    this.tick = Math.max(0, Math.min(this.length, tick));
    const m = this.record.moments;
    let k = 0;
    while (k + 1 < this.starts.length && m.tick[this.starts[k + 1]] < this.tick) k++;
    this.before = this.look(k);
    this.now = this.look(Math.min(k + 1, this.starts.length - 1));
    const gap = this.now.tick - this.before.tick;
    this.blend = gap ? Math.min(1, (this.tick - this.before.tick) / gap) : 1;
    if (this.selected >= 0 && this.now.energy[this.selected] <= 0) this.follow = false;
  }

  where(i) {
    const a = this.before, b = this.now, blend = this.blend;
    if (a.energy[i] <= 0) return [b.px[i], b.py[i]];
    return [a.px[i] + (b.px[i] - a.px[i]) * blend, a.py[i] + (b.py[i] - a.py[i]) * blend];
  }

  draw(g, wide, high, _, dt, light) {
    const a = this.before, b = this.now;
    if (!b.faced) {
      // Whoever got somewhere since the last look is shown walking there.
      b.faced = true;
      for (let i = 0; i < b.px.length; i++) {
        const ex = b.px[i] - a.px[i], ey = b.py[i] - a.py[i];
        if (b.energy[i] <= 0 || a.energy[i] <= 0 || Math.abs(ex) + Math.abs(ey) < 0.7) continue;
        let best = 0, most = -1;
        for (let d = 1; d <= 8; d++) {
          const v = (ex * DX[d] + ey * DY[d]) / Math.hypot(DX[d], DY[d]);
          if (v > most) (most = v), (best = d);
        }
        b.last_action[i] = b.heading[i] = best;
      }
    }
    super.draw(g, wide, high, this.blend, dt, light);
  }
}
