// What can be worked out from a record. Every number on the analysis screens comes from here.

import { FINE } from "./record.js";
import { ANIMALS, DAY, LIFE_YEAR } from "./names.js";

export function mean(v) {
  let s = 0;
  for (const x of v) s += x;
  return v.length ? s / v.length : NaN;
}

/** Mean with the range that holds it 95 times in 100, from the spread of the values. */
export function around(v) {
  const m = mean(v);
  if (v.length < 2) return { mean: m, low: NaN, high: NaN, n: v.length };
  let s = 0;
  for (const x of v) s += (x - m) ** 2;
  const e = (1.96 * Math.sqrt(s / (v.length - 1))) / Math.sqrt(v.length);
  return { mean: m, low: m - e, high: m + e, n: v.length };
}

export function correlation(a, b) {
  const ma = mean(a), mb = mean(b);
  let ab = 0, aa = 0, bb = 0;
  for (let k = 0; k < a.length; k++) (ab += (a[k] - ma) * (b[k] - mb)), (aa += (a[k] - ma) ** 2), (bb += (b[k] - mb) ** 2);
  return aa && bb ? ab / Math.sqrt(aa * bb) : 0;
}

/** A correlation with its 95% range (Fisher's z). */
export function linked(a, b) {
  const r = correlation(a, b), z = Math.atanh(Math.max(-0.999999, Math.min(0.999999, r))), e = 1.96 / Math.sqrt(Math.max(1, a.length - 3));
  return { value: r, low: Math.tanh(z - e), high: Math.tanh(z + e) };
}

/** Which row of the lives table belongs to a uid. */
export function lifeOf(record) {
  if (!record.byUid) (record.byUid = new Map()), record.lives.uid.forEach((u, k) => record.byUid.set(u, k));
  return record.byUid;
}

/** The hidden facts as they stood at a tick. */
export function truthAt(record, tick) {
  const t = record.truths;
  let k = 0;
  while (k + 1 < t.rows && t.tick[k + 1] <= tick) k++;
  const kindOf = [];
  for (let kind = 0; kind < 4; kind++) kindOf[t.animal_look[k * 4 + kind]] = kind;
  return { nature: t.nature.subarray(k * 8, k * 8 + 8), kindOf, rhythm: t.rhythm.subarray(k * 8, k * 8 + 8) };
}

const FEEDS = [0, 1, 2, 3], HARMS = [5, 6];

/** How well twelve opinions fit the facts: the same sums as `judge` in engine/src/learning/nursery.rs. */
export function judge(opinion, at, truth) {
  let good = 0, bad = 0, hunters = 0;
  for (let k = 0; k < 8; k++) {
    if (FEEDS.includes(truth.nature[k])) good += opinion[at + k] / 4;
    else if (HARMS.includes(truth.nature[k])) bad += opinion[at + k] / 2;
  }
  for (let k = 0; k < 4; k++) hunters += truth.kindOf[k] < 2 ? opinion[at + 8 + k] / 2 : truth.kindOf[k] === 2 ? -opinion[at + 8 + k] : 0;
  return [good - bad, hunters];
}

/** What each forager alive knew at each look: { tick, uid, plants, animals, instinct, age }. */
export function knowledge(record) {
  if (record.known) return record.known;
  const { beliefs: b, lives: l } = record, by = lifeOf(record), out = [];
  let truth, when = -1;
  for (let k = 0; k < b.rows; k++) {
    const row = by.get(b.uid[k]);
    if (row === undefined) continue;
    if (b.tick[k] !== when) truth = truthAt(record, (when = b.tick[k]));
    const [plants, animals] = judge(b.opinion, k * 12, truth), [born, bornAnimals] = judge(l.instinct, row * 12, truth);
    out.push({ tick: when, uid: b.uid[k], row, at: k, plants, animals, born, bornAnimals, age: when - l.born[row] + l.age_at_start[row] });
  }
  return (record.known = out);
}

/** Groups by a whole number and returns [[number, members]] in order. */
export function groups(items, f) {
  const m = new Map();
  for (const it of items) {
    const k = f(it);
    if (k === null || k === undefined) continue;
    m.has(k) ? m.get(k).push(it) : m.set(k, [it]);
  }
  return [...m].sort((a, b) => a[0] - b[0]);
}

/** The biggest family lines in a stretch of time, by how many lives they had there. */
export function families(record, from, to, most) {
  const count = new Map(), l = record.lives;
  for (let k = 0; k < l.rows; k++) if (l.born[k] <= to && (l.died[k] < 0 || l.died[k] >= from)) count.set(l.line[k], (count.get(l.line[k]) || 0) + 1);
  return [...count].sort((a, b) => b[1] - a[1] || a[0] - b[0]).slice(0, most).map((f) => f[0]);
}

/** Survival by age (Kaplan and Meier): lives still going, or older than the record, count for as long as they were seen. */
export function survival(record, rows) {
  const l = record.lives, seen = rows.map((k) => ({ from: l.age_at_start[k], to: l.age_at_start[k] + (l.died[k] < 0 ? record.about.ended : l.died[k]) - l.born[k], dead: l.died[k] >= 0 }));
  const ages = seen.filter((s) => s.dead).map((s) => s.to).sort((a, b) => a - b), x = [0], y = [1];
  let alive = 1;
  for (let k = 0; k < ages.length; k++) {
    if (k && ages[k] === ages[k - 1]) continue;
    const risk = seen.filter((s) => s.from < ages[k] && s.to >= ages[k]).length, gone = ages.filter((a) => a === ages[k]).length;
    if (!risk) continue;
    alive *= 1 - gone / risk;
    x.push(ages[k]);
    y.push(alive);
  }
  return { x, y };
}

/** Three directions along which rows of numbers differ most, after each column is scaled alike. */
export function directions(rows, names) {
  const m = names.length, mu = [], sd = [];
  for (let c = 0; c < m; c++) {
    const col = rows.map((r) => r[c]);
    mu[c] = mean(col);
    sd[c] = Math.sqrt(mean(col.map((v) => (v - mu[c]) ** 2))) || 1;
  }
  const z = rows.map((r) => r.map((v, c) => (sd[c] > 1e-6 ? (v - mu[c]) / sd[c] : 0)));
  const cov = Array.from({ length: m }, (_, a) => Array.from({ length: m }, (_, b) => mean(z.map((r) => r[a] * r[b]))));
  const total = cov.reduce((s, r, k) => s + r[k], 0), axes = [];
  for (let k = 0; k < 3; k++) {
    let v = Array.from({ length: m }, (_, c) => Math.cos(c * 1.7 + k + 0.3));
    let size = 0;
    for (let pass = 0; pass < 200; pass++) {
      for (const a of axes) {
        const d = v.reduce((s, x, c) => s + x * a.v[c], 0);
        v = v.map((x, c) => x - d * a.v[c]);
      }
      const next = cov.map((r) => r.reduce((s, x, c) => s + x * v[c], 0));
      size = Math.hypot(...next) || 1e-9;
      v = next.map((x) => x / size);
    }
    const strongest = v.map((x, c) => [Math.abs(x), c]).sort((a, b) => b[0] - a[0]).slice(0, 2);
    axes.push({ v, share: size / total, name: strongest.map(([, c]) => names[c]).join(" + ") });
  }
  const at = z.map((r) => axes.map((a) => r.reduce((s, x, c) => s + x * a.v[c], 0)));
  const reach = [0, 1, 2].map((k) => Math.max(1e-9, ...at.map((p) => Math.abs(p[k]))));
  return { axes, at: at.map((p) => p.map((v, k) => v / reach[k])) };
}

export const tile = (v) => v / FINE;
export const days = (tick) => `day ${Math.floor(tick / DAY) + 1}`;
export const years = (ticks) => Math.round(ticks / LIFE_YEAR);
export const animalName = (kind) => ANIMALS[kind];
