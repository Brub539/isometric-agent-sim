// The recurrent network itself, tick by tick: its layers with what runs through them, its memory over time, its
// connections, and checks that show the drawing is the brain and not only a picture of one.
//
// A "tick" here is what Engine.thought returns, or a row of the table `thoughts` of a record: every layer as it was.

import * as chart from "./charts.js";
import { ACTIONS as ACTS, AGAIN, DRIVES, HIDDEN, MEMORY, OUT, PLACE, PLACES, PULL, SELF, THOUGHT, VALUE_HIDDEN } from "./engine.js";
import { ACTIONS, PLANTS } from "./names.js";
import { along, clamp, css, diverge, mix, number, rgb } from "./theme.js";

const ROWS = PLACE + SELF + MEMORY, VALUE_ROWS = 2 * PLACE + SELF + MEMORY, LEAK = 0.01;

// --- the network, worked out again ----------------------------------------------------------------------------------

/** Where each table of connections lies in the one long row the engine hands over: start, rows, columns. */
export const TABLES = (() => {
  const out = {};
  let at = 0;
  for (const [name, rows, columns] of [["actor", ROWS, HIDDEN], ["act", HIDDEN, OUT], ["actBias", 1, OUT], ["stride", 1, HIDDEN], ["strideBias", 1, 1], ["habit", PLACE + DRIVES, OUT],
    ["lure", DRIVES, PULL], ["critic", VALUE_ROWS, VALUE_HIDDEN], ["worth", 1, VALUE_HIDDEN], ["worthBias", 1, 1], ["recall", HIDDEN, MEMORY]]) (out[name] = [at, rows, columns]), (at += rows * columns);
  return out;
})();

const drives = (me) => [1, 1 - me[0], 1 - me[2], me[3], me[5], me[6], 1 - me[28], me[8]];

/** Layer norm, then a leaky ReLU, over the first n units. */
function fire(raw, n) {
  let mean = 0, square = 0;
  for (let k = 0; k < n; k++) mean += raw[k] / n;
  for (let k = 0; k < n; k++) square += (raw[k] - mean) ** 2;
  const scale = 1 / Math.sqrt(square / n + 1e-4), out = new Float32Array(raw.length);
  for (let k = 0; k < n; k++) {
    const v = (raw[k] - mean) * scale;
    out[k] = v > 0 ? v : v * LEAK;
  }
  return out;
}

function times(x, from, count, W, start, columns, out) {
  for (let r = 0; r < count; r++) {
    const v = x[from + r];
    if (v) for (let k = 0; k < columns; k++) out[k] += v * W[start + r * columns + k];
  }
}

/** The hidden units for one place. */
function hiddenAt(net, tick, memory, q) {
  const raw = new Float64Array(HIDDEN), W = net.weights;
  times(tick.places, q * PLACE, PLACE, W, 0, HIDDEN, raw);
  times(tick.me, 0, SELF, W, PLACE * HIDDEN, HIDDEN, raw);
  times(memory, 0, MEMORY, W, (PLACE + SELF) * HIDDEN, HIDDEN, raw);
  const act = fire(raw, net.units);
  if (net.silent >= 0) act[net.silent] = 0;
  return act;
}

function nextMemory(net, here, memory) {
  const raw = new Float64Array(MEMORY);
  times(here, 0, HIDDEN, net.weights, TABLES.recall[0], MEMORY, raw);
  return Float32Array.from(memory, (m, k) => net.keep[k] * m + ((1 - net.keep[k]) * raw[k]) / (1 + Math.abs(raw[k])));
}

/**
 * One tick of thinking, from the senses to the choice. `net`: { weights, keep, units, silent }, where silent is a
 * hidden unit to switch off, or -1. What the engine does is in engine/src/learning/mind.rs: choose, judge_life, keep.
 */
export function think(net, tick, memory = tick.memory_in) {
  const W = net.weights, hidden = [], z = new Float64Array(ACTS).fill(-Infinity), wants = drives(tick.me), lure = new Float64Array(PULL), here = new Float64Array(OUT);
  for (let q = 0; q < PLACES; q++) hidden.push(hiddenAt(net, tick, memory, q));
  times(wants, 0, DRIVES, W, TABLES.lure[0], PULL, lure);
  for (let o = 0; o < OUT; o++) here[o] = W[TABLES.actBias[0] + o];
  times(hidden[0], 0, HIDDEN, W, TABLES.act[0], OUT, here);
  times(tick.places, 0, PLACE, W, TABLES.habit[0], OUT, here);
  times(wants, 0, DRIVES, W, TABLES.habit[0] + PLACE * OUT, OUT, here);
  for (let a = 0; a < ACTS; a++) {
    if (!(tick.probs[a] > 0)) continue; // it can't do that here
    if (a >= 1 && a <= 8) {
      let v = W[TABLES.strideBias[0]];
      for (let k = 0; k < HIDDEN; k++) v += hidden[a][k] * W[TABLES.stride[0] + k];
      for (let f = 0; f < PLACE; f++) v += tick.places[a * PLACE + f] * lure[f];
      z[a] = v;
    } else z[a] = here[a ? a - 8 : 0];
  }
  const top = Math.max(...z), probs = Float32Array.from(z, (v) => Math.exp(v - top)), sum = probs.reduce((a, b) => a + b, 0);
  const x = new Float64Array(VALUE_ROWS), raw = new Float64Array(VALUE_HIDDEN);
  for (let f = 0; f < PLACE; f++) {
    x[f] = tick.places[f];
    for (let q = 1; q < PLACES; q++) x[PLACE + f] = Math.max(x[PLACE + f], tick.places[q * PLACE + f]);
  }
  x.set(tick.me, 2 * PLACE);
  x.set(memory, 2 * PLACE + SELF);
  times(x, 0, VALUE_ROWS, W, TABLES.critic[0], VALUE_HIDDEN, raw);
  const judged = fire(raw, VALUE_HIDDEN);
  let value = W[TABLES.worthBias[0]];
  for (let k = 0; k < VALUE_HIDDEN; k++) value += judged[k] * W[TABLES.worth[0] + k];
  return { hidden, probs: probs.map((p) => p / sum), value, judged, memory: nextMemory(net, hidden[0], memory) };
}

/** Largest difference between our own answer and the engine's, over every act, the value and the memory. */
export function mismatch(net, tick, wires) {
  let most = 0;
  for (const [memory, theirs] of [[tick.memory_in, wires.again], [new Float32Array(MEMORY), wires.unaided]]) {
    const ours = think({ ...net, silent: -1 }, tick, memory), all = [...ours.probs, ours.value, ...ours.memory];
    all.forEach((v, k) => (most = Math.max(most, Math.abs(v - theirs[k]))));
  }
  return most;
}

/** How much of the drive to do what it did came along the direct connections, past the hidden units: 0 to 1. */
export function direct(net, tick) {
  const W = net.weights, a = tick.said[0], wants = drives(tick.me);
  let straight = 0, through = 0;
  if (a >= 1 && a <= 8) {
    for (let k = 0; k < HIDDEN; k++) through += tick.hidden[a * HIDDEN + k] * W[TABLES.stride[0] + k];
    for (let d = 0; d < DRIVES; d++) for (let f = 0; f < PLACE; f++) straight += wants[d] * W[TABLES.lure[0] + d * PULL + f] * tick.places[a * PLACE + f];
  } else {
    const o = a ? a - 8 : 0;
    for (let k = 0; k < HIDDEN; k++) through += tick.hidden[k] * W[TABLES.act[0] + k * OUT + o];
    for (let r = 0; r < PLACE + DRIVES; r++) straight += (r < PLACE ? tick.places[r] : wants[r - PLACE]) * W[TABLES.habit[0] + r * OUT + o];
  }
  return Math.abs(straight) / (Math.abs(straight) + Math.abs(through) || 1);
}

/** How much of what it would do changes, on average over these ticks: 0 for nothing, 1 for something else every time. */
export function shift(net, ticks, forgets) {
  const none = new Float32Array(MEMORY);
  let sum = 0;
  for (const t of ticks) {
    const a = think({ ...net, silent: -1 }, t).probs, b = think(net, t, forgets ? none : t.memory_in).probs;
    sum += a.reduce((s, p, k) => s + Math.abs(p - b[k]), 0) / 2;
  }
  return sum / (ticks.length || 1);
}

/** For each unit of memory: ticks until half of a nudge is gone, measured by nudging it and living the same ticks again. */
export function fading(net, ticks) {
  const own = { ...net, silent: -1 }, start = ticks[0].memory_in, plain = [start];
  for (const t of ticks) plain.push(nextMemory(own, hiddenAt(own, t, plain[plain.length - 1], 0), plain[plain.length - 1]));
  return Array.from({ length: MEMORY }, (_, m) => {
    let now = Float32Array.from(start);
    now[m] += 0.2;
    for (let k = 0; k < ticks.length; k++) {
      const next = nextMemory(own, hiddenAt(own, ticks[k], now, 0), now), left = Math.abs(next[m] - plain[k + 1][m]) / 0.2, was = Math.abs(now[m] - plain[k][m]) / 0.2;
      if (left < 0.5) return k + (was - 0.5) / (was - left || 1);
      now = next;
    }
    return Infinity;
  });
}
/** The same by its leak alone, as the genes set it. */
export const leak = (keep) => Math.log(0.5) / Math.log(keep);

/** What the brain expected at each tick of a record, and what then came: rewards of the next 300 ticks, each worth a little less than the one before. */
export function foresight(record, gamma, far = 300) {
  const said = record.thoughts.said, n = record.thoughts.rows - far, expected = [], came = [];
  for (let k = 0; k < n; k++) {
    let sum = 0;
    for (let j = far; j > 0; j--) sum = said[(k + j) * 5 + 4] + gamma * sum;
    expected.push(said[k * 5 + 1]);
    came.push(sum);
  }
  return { tick: Array.from(record.thoughts.tick.subarray(0, Math.max(0, n))), expected, came };
}

/** One row of the table `thoughts` of a record, in place. */
export function tickOf(record, k) {
  const t = record.thoughts, out = { tick: t.tick[k] };
  for (const [name, n] of THOUGHT) out[name] = t[name].subarray(k * n, k * n + n);
  return out;
}
/** One row of the table `brains`. */
export function wiresOf(record, k) {
  const b = record.brains, n = b.weights.length / b.rows, part = (name, size) => b[name].subarray(k * size, k * size + size);
  return { tick: b.tick[k], weights: part("weights", n), keep: part("keep", MEMORY), again: part("again", AGAIN), unaided: part("unaided", AGAIN) };
}

/** How many hidden units it has: those it lacks are exactly zero, even where nothing excites them. */
export function unitsOf(tick) {
  let n = 0;
  tick.hidden.forEach((v, k) => v !== 0 && (n = Math.max(n, (k % HIDDEN) + 1)));
  return Math.max(8, Math.ceil(n / 8) * 8);
}

// --- words ----------------------------------------------------------------------------------------------------------

const EVERY = (name, n) => Array.from({ length: n }, (_, k) => `${name} ${k + 1}`);
export const SEEN = [...PLANTS, "meat", "someone", "a face like its own", "someone it trusts", "a possible mate", "family", ...EVERY("animal kind", 4), ...EVERY("cry", 4), ...EVERY("call", 3), ...EVERY("tracks", 4), "water", "fire", "a slope",
  "a barrier", "slow ground", "open ground", "cover", "food remembered", "water remembered", "harm remembered", "a hearth", "shelter", "being underfoot", "a taste it likes", "an animal it fears"];
export const FELT = ["being full", "a full stomach", "having drunk", "cold", "heat", "wounds", "tiredness", "illness", "poison", "age", "daylight", "the warm season", "a storm", "warm air", "being stuck", "effort", "moving", "a bitter taste", "a sweet taste",
  "carrying food", "being pregnant", "being ready to mate", "being female", "nursing", "swimming", "pain", "being helped", "being hit", "company", ...EVERY("body gene", 7), "work on food",
  "having rested", "having walked", "having eaten", "having drunk just now", "having picked up", "having given", "having hit", "having treated food", "having built", "having called", "a constant"];
const WANTS = ["always", "hunger", "thirst", "cold", "wounds", "tiredness", "loneliness", "poison"];
const LOWER = ACTIONS.map((a, k) => (k && k < 9 ? "stepping" : a.toLowerCase()));
const atOut = (o) => (o ? o + 8 : 0);
const input = (r) => (r < PLACE ? SEEN[r] : r < PLACE + SELF ? FELT[r - PLACE] : `memory ${r - PLACE - SELF + 1}`);
const and = (list) => (list.length < 2 ? list.join("") : `${list.slice(0, -1).join(", ")} and ${list.at(-1)}`);

/** The strongest few of a list of [strength, name], those that push up and those that push down. */
const strongest = (all, n = 3) => {
  const top = Math.max(1e-9, ...all.map(([v]) => Math.abs(v))), pick = (sign) => all.filter(([v]) => v * sign > top * 0.15).sort((a, b) => sign * (b[0] - a[0])).slice(0, n).map(([, name]) => name);
  return [pick(1), pick(-1)];
};
/** An input counts by its connection and by how often it was there to be felt. */
function presence(ticks) {
  const seen = new Float64Array(ROWS);
  for (const t of ticks) {
    const q = t.said[0] >= 1 && t.said[0] <= 8 ? t.said[0] : 0;
    for (let f = 0; f < PLACE; f++) seen[f] += Math.abs(t.places[q * PLACE + f]);
    for (let f = 0; f < SELF; f++) seen[PLACE + f] += Math.abs(t.me[f]);
    for (let m = 0; m < MEMORY; m++) seen[PLACE + SELF + m] += Math.abs(t.memory_in[m]);
  }
  return seen.map((v) => v / (ticks.length || 1));
}

/** What a unit answers to and what it does, in words. `unit`: { layer, k }. Returns [title, sentence, ...]. */
export function words(net, ticks, unit) {
  const W = net.weights, { layer, k } = unit, at = (table, r, c) => W[TABLES[table][0] + r * TABLES[table][2] + c], seen = presence(ticks);
  if (layer === "hidden") {
    // Layer norm only lets differences between units through, so a connection counts against the average one.
    const mean = (r) => { let s = 0; for (let j = 0; j < net.units; j++) s += at("actor", r, j) / net.units; return s; };
    const [up, down] = strongest(Array.from({ length: ROWS }, (_, r) => [(at("actor", r, k) - mean(r)) * seen[r], input(r)]));
    const [does, stops] = strongest([[W[TABLES.stride[0] + k], "stepping there"], ...Array.from({ length: OUT }, (_, o) => [at("act", k, o), LOWER[atOut(o)]])], 2), [writes] = strongest(Array.from({ length: MEMORY }, (_, m) => [Math.abs(at("recall", k, m)), `memory ${m + 1}`]), 2);
    const on = ticks.filter((t) => { for (let q = 0; q < PLACES; q++) if (t.hidden[q * HIDDEN + k] > 0) return true; return false; }).length;
    return [`Hidden unit ${k + 1}`, `Lately it was excited most by ${and(up) || "nothing much"}${down.length ? `, and held back by ${and(down)}` : ""}.`, `When it fires it pushes towards ${and(does) || "nothing"}${stops.length ? ` and away from ${and(stops)}` : ""}. It writes mostly to ${and(writes)}.`,
      `It fired in ${Math.round((on / (ticks.length || 1)) * 100)}% of the last ${ticks.length} ticks.`];
  }
  if (layer === "memory") {
    const often = Array.from({ length: HIDDEN }, (_, j) => ticks.reduce((s, t) => s + Math.abs(t.hidden[j]), 0) / (ticks.length || 1));
    const [up, down] = strongest(Array.from({ length: HIDDEN }, (_, j) => [at("recall", j, k) * often[j], `hidden unit ${j + 1}`])), [excites, calms] = strongest(Array.from({ length: net.units }, (_, j) => [at("actor", PLACE + SELF + k, j), `hidden unit ${j + 1}`]));
    return [`Memory ${k + 1}`, `Filled by ${and(up) || "nothing much"}${down.length ? `, emptied by ${and(down)}` : ""}.`, `In the next tick it excites ${and(excites) || "nothing much"}${calms.length ? ` and calms ${and(calms)}` : ""}. That is the loop.`,
      `Left alone, half of what it holds is gone after ${ticksWords(leak(net.keep[k]))}.`];
  }
  if (layer === "judged") {
    const [up, down] = strongest(Array.from({ length: VALUE_ROWS }, (_, r) => [at("critic", r, k) * (r < 2 * PLACE ? seen[r % PLACE] : seen[r - PLACE]), r < PLACE ? `${SEEN[r]} underfoot` : r < 2 * PLACE ? `${SEEN[r - PLACE]} nearby` : input(r - PLACE)]));
    return [`Value unit ${k + 1}`, `Excited by ${and(up) || "nothing much"}${down.length ? `, held back by ${and(down)}` : ""}.`, W[TABLES.worth[0] + k] > 0 ? "When it fires, life looks better." : "When it fires, life looks worse."];
  }
  const step = k >= 1 && k <= 8, [up, down] = strongest([...Array.from({ length: net.units }, (_, j) => [step ? W[TABLES.stride[0] + j] : at("act", j, k ? k - 8 : 0), `hidden unit ${j + 1}`])]);
  return [step ? "A step there" : ACTIONS[k], `Hidden units for it: ${and(up) || "none"}${down.length ? `. Against it: ${and(down)}` : ""}.`, step ? "All eight directions use the same connections, each with what is seen in that direction." : "It also has direct connections from what is underfoot and from the drives."];
}

export const ticksWords = (t) => (t === Infinity || t > 9999 ? "more ticks than were watched" : t < 1.5 ? "about 1 tick" : `${number(t < 10 ? Math.round(t * 10) / 10 : Math.round(t))} ticks`);

// --- pictures --------------------------------------------------------------------------------------------------------

const heatOf = (theme, v, top) => (v >= 0 ? mix(rgb(theme.middle), rgb(theme.series[0]), clamp(v / top) ** 0.75) : mix(rgb(theme.middle), rgb(theme.series[1]), clamp(-v / top) ** 0.75));

/** All layers of one tick, from the senses at the top to the choice at the bottom, with the loop of memory at the side. */
export function layers(g, w, h, theme, { net, tick, chosen, time }) {
  const W = net.weights, act = tick.said[0], q = act >= 1 && act <= 8 ? act : 0, hits = [], pad = 26, wide = w - 2 * pad, spots = {};
  const name = (text, y, align = "left") => chart.write(g, text, align === "left" ? pad : w - pad, y, { colour: theme.soft, align, most: align === "left" ? wide : wide * 0.45 });
  const cell = (x, y, a, b, colour, r = 1.5) => {
    g.fillStyle = css(colour);
    g.beginPath();
    g.roundRect(x, y, a, b, r);
    g.fill();
  };
  // Where everything stands.
  const cw = wide / PLACE, ch = 5, yPlaces = 18, yBody = yPlaces + PLACES * ch + 24, half = wide * 0.7, bw = half / SELF, mw = (wide - half - 12) / MEMORY, xMemory = pad + half + 12;
  const yHidden = yBody + 78, per = 16, hw = wide / per, unit = (k) => [pad + ((k % per) + 0.5) * hw, yHidden + ((k / per) | 0) * 21], yOut = yHidden + 104, outs = ACTS - 7, ow = (wide * 0.66) / outs, vw = (wide * 0.3) / VALUE_HIDDEN, xValue = pad + wide * 0.7;
  const yNext = yOut + 62, nw = (wide * 0.5) / MEMORY, xNext = pad + wide * 0.5;
  for (let k = 0; k < net.units; k++) spots["hidden" + k] = unit(k);
  for (let m = 0; m < MEMORY; m++) (spots["in" + m] = [xMemory + (m + 0.5) * mw, yBody + 7]), (spots["memory" + m] = [xNext + (m + 0.5) * nw, yNext + 7]);
  for (let o = 0; o < outs; o++) spots["act" + o] = [pad + (o + 0.5) * ow, yOut + 7];
  const active = tick.hidden.subarray(q * HIDDEN, (q + 1) * HIDDEN), here = tick.hidden.subarray(0, HIDDEN);

  // Signals in use, strongest first: what goes in times the connection it goes through.
  const flows = [], flow = (group, from, to, v, a, b) => v && flows.push([group, from, to, v, a, b]);
  for (let k = 0; k < net.units; k++) {
    for (let f = 0; f < PLACE; f++) flow("in", [pad + (f + 0.5) * cw, yPlaces + (q + 1) * ch], spots["hidden" + k], tick.places[q * PLACE + f] * W[f * HIDDEN + k], "", "hidden" + k);
    for (let f = 0; f < SELF; f++) flow("in", [pad + (f + 0.5) * bw, yBody + 14], spots["hidden" + k], tick.me[f] * W[(PLACE + f) * HIDDEN + k], "", "hidden" + k);
    for (let m = 0; m < MEMORY; m++) flow("memory", spots["in" + m], spots["hidden" + k], tick.memory_in[m] * W[(PLACE + SELF + m) * HIDDEN + k], "memory" + m, "hidden" + k);
    flow("out", spots["hidden" + k], spots.act1, active[k] * (q ? W[TABLES.stride[0] + k] : 0), "hidden" + k, "act1");
    for (let o = 0; o < OUT; o++) flow("out", spots["hidden" + k], spots["act" + (o ? o + 1 : 0)], here[k] * W[TABLES.act[0] + k * OUT + o], "hidden" + k, "act" + (o ? o + 1 : 0));
    for (let m = 0; m < MEMORY; m++) flow("keep", spots["hidden" + k], spots["memory" + m], here[k] * W[TABLES.recall[0] + k * MEMORY + m], "hidden" + k, "memory" + m);
  }
  const focus = chosen && (chosen.layer === "act" ? "act" + (chosen.k === 0 ? 0 : chosen.k <= 8 ? 1 : chosen.k - 7) : chosen.layer + chosen.k);
  for (const [group, most] of [["in", 46], ["memory", 34], ["out", 34], ["keep", 26]]) {
    const all = flows.filter((f) => f[0] === group && (!focus || focus.startsWith("judged") || f[4] === focus || f[5] === focus)).sort((a, b) => Math.abs(b[3]) - Math.abs(a[3])).slice(0, most), top = Math.abs(all[0]?.[3] || 1);
    all.forEach(([, a, b, v], n) => {
      const s = Math.abs(v) / top;
      g.strokeStyle = css(rgb(theme.series[v > 0 ? 0 : 1]), 0.1 + 0.6 * s);
      g.lineWidth = 0.5 + 2 * s;
      g.setLineDash([5, 4]);
      g.lineDashOffset = -(time * 22 + n * 3) % 9;
      g.beginPath();
      g.moveTo(...a);
      g.bezierCurveTo(a[0], (a[1] + b[1]) / 2, b[0], (a[1] + b[1]) / 2, ...b);
      g.stroke();
    });
  }
  g.setLineDash([]);

  name(`Nine places, 44 numbers each`, yPlaces - 6);
  for (let p = 0; p < PLACES; p++) for (let f = 0; f < PLACE; f++) cell(pad + f * cw, yPlaces + p * ch, cw - 0.7, ch - 0.8, heatOf(theme, tick.places[p * PLACE + f], 1), 0.5);
  g.strokeStyle = theme.ink;
  g.lineWidth = 1.2;
  g.strokeRect(pad - 1.5, yPlaces + q * ch - 1, wide + 2, ch + 1);
  hits.push([pad, yPlaces, wide, PLACES * ch, (x, y) => ({ lines: [q === ((y / ch) | 0) ? "The place it acted on" : (y / ch) | 0 ? `Direction ${(y / ch) | 0}` : "Underfoot", `${SEEN[Math.min(PLACE - 1, (x / cw) | 0)]}: ${number(tick.places[Math.min(PLACES - 1, (y / ch) | 0) * PLACE + Math.min(PLACE - 1, (x / cw) | 0)])}`] })]);
  name("Its body, 48", yBody - 5);
  chart.write(g, "Memory, 16", xMemory, yBody - 5, { colour: theme.soft });
  for (let f = 0; f < SELF; f++) cell(pad + f * bw, yBody, bw - 0.7, 14, heatOf(theme, tick.me[f], 1), 1);
  hits.push([pad, yBody, half, 14, (x) => ({ lines: [FELT[Math.min(SELF - 1, (x / bw) | 0)], number(tick.me[Math.min(SELF - 1, (x / bw) | 0)])] })]);
  const inner = Math.max(0.2, ...tick.memory_in.map(Math.abs), ...tick.memory.map(Math.abs)), ring = (x, y, a, b) => ((g.strokeStyle = theme.accent), (g.lineWidth = 2), g.strokeRect(x - 1, y - 1, a + 2, b + 2));
  for (let m = 0; m < MEMORY; m++) {
    cell(xMemory + m * mw, yBody, mw - 0.7, 14, heatOf(theme, tick.memory_in[m], inner), 1);
    cell(xNext + m * nw, yNext, nw - 1.2, 14, heatOf(theme, tick.memory[m], inner), 2);
    if (focus === "memory" + m) ring(xMemory + m * mw, yBody, mw - 0.7, 14), ring(xNext + m * nw, yNext, nw - 1.2, 14);
  }
  const memoryAt = (list, size) => (x) => { const m = Math.min(MEMORY - 1, (x / size) | 0); return { lines: [`Memory ${m + 1}`, number(list[m])], pick: { layer: "memory", k: m } }; };
  hits.push([xMemory, yBody, mw * MEMORY, 14, memoryAt(tick.memory_in, mw)], [xNext, yNext - 4, nw * MEMORY, 24, memoryAt(tick.memory, nw)]);

  name(`${net.units} hidden units, shared by all nine places`, yHidden - 14);
  const busy = Math.max(1, ...active);
  for (let k = 0; k < net.units; k++) {
    const [x, y] = unit(k);
    g.beginPath();
    g.arc(x, y, Math.min(8, hw * 0.4), 0, 7);
    g.fillStyle = theme.surface;
    g.fill();
    g.fillStyle = css(heatOf(theme, active[k], busy));
    g.fill();
    g.strokeStyle = focus === "hidden" + k ? theme.accent : theme.rest;
    g.lineWidth = focus === "hidden" + k ? 2.5 : 1;
    g.stroke();
    hits.push([x - hw / 2, y - 10, hw, 21, () => ({ lines: [`Hidden unit ${k + 1}`, active[k] > 0 ? `fires ${number(active[k])}` : "silent"], pick: { layer: "hidden", k } })]);
  }
  // All eight steps share one row of connections, so they stand here as one: the likeliest.
  const shown = Array.from({ length: outs }, (_, o) => (o === 0 ? 0 : o === 1 ? [1, 2, 3, 4, 5, 6, 7, 8].reduce((a, b) => (tick.probs[b] > tick.probs[a] ? b : a)) : o + 7));
  name("The choice: rest, step, 15 more", yOut - 6);
  shown.forEach((a, o) => {
    const x = pad + o * ow, on = a === act || (o === 1 && act >= 1 && act <= 8), p = o === 1 ? tick.probs.subarray(1, 9).reduce((s, v) => s + v, 0) : tick.probs[a];
    cell(x, yOut, ow - 1.5, 14, mix(rgb(theme.middle), rgb(theme.series[0]), Math.sqrt(p)), 2);
    if (on || focus === "act" + o) (g.strokeStyle = theme.accent), (g.lineWidth = 2), g.strokeRect(x - 0.5, yOut - 0.5, ow - 0.5, 15);
    hits.push([x, yOut - 4, ow, 24, () => ({ lines: [o === 1 ? "A step" : ACTIONS[a], `${Math.round(p * 100)}%`, on ? "this is what it did" : ""].filter(Boolean), pick: { layer: "act", k: o === 1 ? 1 : a } })]);
  });
  const past = direct(net, tick);
  chart.write(g, `${act >= 1 && act <= 8 ? "It took a step" : `It chose: ${ACTIONS[act].toLowerCase()}`}, ${Math.round(past * 100)}% by the direct way`, pad, yOut + 29, { colour: theme.ink, most: wide * 0.68 });
  // The direct way runs down the left side, past the hidden units.
  g.strokeStyle = css(rgb(theme.series[2]), 0.35 + 0.65 * past);
  g.lineWidth = 1 + 3 * past;
  g.beginPath();
  g.moveTo(pad - 3, yPlaces + (q + 0.5) * ch);
  g.quadraticCurveTo(9, yPlaces + (q + 0.5) * ch, 9, yPlaces + PLACES * ch + 20);
  g.lineTo(9, yOut - 4);
  g.quadraticCurveTo(9, yOut + 7, pad - 4, yOut + 7);
  g.stroke();
  chart.write(g, "How good is life?", xValue, yOut - 6, { colour: theme.soft });
  const wise = Math.max(1, ...tick.judged);
  for (let k = 0; k < VALUE_HIDDEN; k++) {
    cell(xValue + k * vw, yOut, vw - 0.8, 14, heatOf(theme, tick.judged[k], wise), 1);
    if (focus === "judged" + k) ring(xValue + k * vw, yOut, vw - 0.8, 14);
  }
  hits.push([xValue, yOut - 4, vw * VALUE_HIDDEN, 24, (x) => { const k = Math.min(VALUE_HIDDEN - 1, (x / vw) | 0); return { lines: [`Value unit ${k + 1}`, number(tick.judged[k])], pick: { layer: "judged", k } }; }]);
  chart.write(g, `It expects ${tick.said[1] >= 0 ? "+" : ""}${tick.said[1].toFixed(2)}`, xValue, yOut + 29, { colour: theme.ink });
  chart.write(g, "Memory for the next tick", xNext, yNext - 6, { colour: theme.soft });

  // The loop: what memory holds now is what the hidden units are told next.
  const right = w - 9, yBack = yBody + 7;
  g.strokeStyle = theme.accent;
  g.lineWidth = 2;
  g.setLineDash([6, 5]);
  g.lineDashOffset = -(time * 26) % 11;
  g.beginPath();
  g.moveTo(xNext + nw * MEMORY, yNext + 7);
  g.lineTo(right - 6, yNext + 7);
  g.quadraticCurveTo(right, yNext + 7, right, yNext + 1);
  g.lineTo(right, yBack + 6);
  g.quadraticCurveTo(right, yBack, right - 6, yBack);
  g.lineTo(xMemory + mw * MEMORY + 5, yBack);
  g.stroke();
  g.setLineDash([]);
  g.fillStyle = theme.accent;
  g.beginPath();
  g.moveTo(xMemory + mw * MEMORY + 1, yBack);
  g.lineTo(xMemory + mw * MEMORY + 8, yBack - 4);
  g.lineTo(xMemory + mw * MEMORY + 8, yBack + 4);
  g.fill();
  return (px, py) => {
    const hit = hits.findLast(([x, y, a, b]) => px >= x && py >= y && px < x + a && py < y + b);
    return hit && { x: px, y: py, ...hit[4](px - hit[0], py - hit[1]) };
  };
}
export const LAYERS_HIGH = 348;

const EVENTS = [["Ate", "#f4b400", (t) => t.said[0] === 9], ["Drank", "#15b8b0", (t) => t.said[0] === 10], ["Hurt", "#e5484d", (t) => t.me[25] > 0.05],
  ["Hunter near", "#8b6cff", (t, truth) => [0, 1, 2, 3].some((look) => truth.kindOf[look] < 2 && Array.from({ length: PLACES }, (_, q) => t.places[q * PLACE + 14 + look]).some((v) => v > 0))]];
export const TIMES = { memory: "Memory, 16 units", moves: "Memory, each unit on its own scale", hidden: "Hidden units, where it acted", judged: "Value units", probs: "Choices" };

/** Every unit of a layer over the last ticks, with what happened to it on top. */
export function overTime(g, w, h, theme, { ticks, layer, truth, chosen, units }) {
  const left = 74, top = 4 + EVENTS.length * 13 + 6, n = Math.max(ticks.length, 60), cw = (w - left - 4) / n;
  const own = layer === "moves";
  if (own) layer = "memory";
  const pick = { memory: (t) => t.memory, judged: (t) => t.judged, probs: (t) => t.probs, hidden: (t) => { const a = t.said[0], q = a >= 1 && a <= 8 ? a : 0; return t.hidden.subarray(q * HIDDEN, q * HIDDEN + units); } }[layer];
  const rows = ticks.length ? pick(ticks[0]).length : 0, ch = (h - top - 18) / (rows || 1), most = Math.max(layer === "memory" ? 0.2 : 1, ...ticks.map((t) => Math.max(...pick(t).map(Math.abs)))), x0 = left + (n - ticks.length) * cw;
  const range = Array.from({ length: own ? rows : 0 }, (_, r) => { const v = ticks.map((t) => pick(t)[r]), a = Math.min(...v), b = Math.max(...v); return [(a + b) / 2, Math.max(1e-6, (b - a) / 2)]; });
  EVENTS.forEach(([name, colour, on], j) => {
    chart.write(g, name, left - 8, 12 + j * 13, { colour: theme.soft, align: "right" });
    g.fillStyle = colour;
    ticks.forEach((t, k) => on(t, truth) && g.fillRect(x0 + k * cw, 4 + j * 13, Math.max(1.5, cw + 0.3), 9));
  });
  ticks.forEach((t, k) => pick(t).forEach((v, r) => {
    g.fillStyle = css(own ? heatOf(theme, (v - range[r][0]) / range[r][1], 1) : heatOf(theme, v, most));
    g.fillRect(x0 + k * cw, top + r * ch, cw + 0.4, ch - (ch > 6 ? 1 : 0.3));
  }));
  const label = (r) => (layer === "probs" ? (r >= 1 && r <= 8 ? `Step ${r}` : ACTIONS[r]) : `${layer === "memory" ? "Memory" : "Unit"} ${r + 1}`), every = Math.ceil(11 / ch);
  for (let r = 0; r < rows; r += every) chart.write(g, label(r), left - 8, top + (r + 0.5) * ch, { colour: chosen?.k === r && chosen.layer === layer ? theme.accent : theme.soft, align: "right", base: "middle" });
  if (chosen?.layer === layer && chosen.k < rows) (g.strokeStyle = theme.accent), (g.lineWidth = 1.5), g.strokeRect(left - 1, top + chosen.k * ch - 0.5, w - left - 2, ch);
  chart.write(g, `${n} ticks ago`, left, h - 3, { colour: theme.faint });
  chart.write(g, "now", w - 4, h - 3, { colour: theme.faint, align: "right" });
  return (px, py) => {
    const k = Math.floor((px - x0) / cw), r = Math.floor((py - top) / ch);
    if (!ticks[k] || px < left) return;
    const what = EVENTS.filter(([, , on]) => on(ticks[k], truth)).map(([name]) => name.toLowerCase());
    if (r >= 0 && r < rows) return { x: px, y: py, lines: [label(r), number(pick(ticks[k])[r]), `${ticks.length - 1 - k} ticks ago${what.length ? `: ${what.join(", ")}` : ""}`], pick: { layer: layer === "probs" ? "act" : layer, k: r } };
  };
}

const named = (o) => LOWER[atOut(o)];
export const MATRICES = {
  loopIn: { name: "Memory to hidden units", table: "actor", from: PLACE + SELF, rows: MEMORY, of: "Each row is a unit of memory, each column a hidden unit.", row: (r) => `memory ${r + 1}`, column: (c) => `hidden unit ${c + 1}` },
  loopOut: { name: "Hidden units to memory", table: "recall", from: 0, rows: HIDDEN, of: "Each row is a hidden unit, each column a unit of memory.", row: (r) => `hidden unit ${r + 1}`, column: (c) => `memory ${c + 1}` },
  senses: { name: "Senses to hidden units", table: "actor", from: 0, rows: PLACE + SELF, of: "Each row is something it senses, each column a hidden unit.", row: input, column: (c) => `hidden unit ${c + 1}` },
  acts: { name: "Hidden units to choices", table: "act", from: 0, rows: HIDDEN, of: "Each row is a hidden unit, each column a choice.", row: (r) => `hidden unit ${r + 1}`, column: named },
  stride: { name: "Hidden units to a step", table: "stride", from: 0, rows: 1, of: "One row, shared by all eight directions. Each column is a hidden unit.", row: () => "a step there", column: (c) => `hidden unit ${c + 1}` },
  habit: { name: "Direct: underfoot and drives to choices", table: "habit", from: 0, rows: PLACE + DRIVES, of: "Each row is something underfoot or a drive, each column a choice.", row: (r) => (r < PLACE ? SEEN[r] : WANTS[r - PLACE]), column: named },
  lure: { name: "Direct: drives to a step", table: "lure", from: 0, rows: DRIVES, columns: PLACE, of: "Each row is a drive, each column something seen where a step would lead.", row: (r) => WANTS[r], column: (c) => SEEN[c] },
  critic: { name: "Everything to the value units", table: "critic", from: 0, rows: VALUE_ROWS, row: (r) => (r < PLACE ? `${SEEN[r]} underfoot` : r < 2 * PLACE ? `${SEEN[r - PLACE]} nearby` : input(r - PLACE)), of: "Each row is something it senses or remembers, each column a value unit.", column: (c) => `value unit ${c + 1}` },
};
export const matrixHigh = (m) => 34 + m.rows * Math.max(3.4, Math.min(18, 330 / m.rows));

/** One table of connections: as it is, as it was at birth, or what life changed. */
export function matrix(g, w, h, theme, { which, kind, now, born }) {
  const m = MATRICES[which], [start, , all] = TABLES[m.table], columns = m.columns || all, top = 18, cw = w / columns, ch = (h - top - 16) / m.rows;
  const at = (r, c) => { const k = start + (m.from + r) * all + c; return kind === "born" ? born[k] : kind === "learned" ? now[k] - born[k] : now[k]; };
  let most = 1e-9;
  for (let r = 0; r < m.rows; r++) for (let c = 0; c < columns; c++) most = Math.max(most, Math.abs(at(r, c)));
  for (let r = 0; r < m.rows; r++) for (let c = 0; c < columns; c++) (g.fillStyle = css(heatOf(theme, at(r, c), most))), g.fillRect(c * cw, top + r * ch, cw - (cw > 5 ? 0.8 : 0.2), ch - (ch > 5 ? 0.8 : 0.2));
  chart.write(g, m.of, 0, 10, { colour: theme.soft, most: w });
  chart.write(g, `Strongest: ${most < 0.01 ? most.toExponential(1) : most.toFixed(2)}`, 0, h - 2, { colour: theme.faint });
  return (px, py) => {
    const r = Math.floor((py - top) / ch), c = Math.floor(px / cw);
    if (r >= 0 && r < m.rows && c >= 0 && c < columns) return { x: px, y: py, lines: [`${m.row(r)} to ${m.column(c)}`.replace(/^./, (s) => s.toUpperCase()), `now ${now[start + (m.from + r) * all + c].toFixed(4)}`, `at birth ${born[start + (m.from + r) * all + c].toFixed(4)}`] };
  };
}

/** Size of what life changed in a table, against its size at birth. */
export function changed(which, now, born) {
  const m = MATRICES[which], [start, , all] = TABLES[m.table];
  let a = 0, b = 0;
  for (let k = start + m.from * all; k < start + (m.from + m.rows) * all; k++) (a += (now[k] - born[k]) ** 2), (b += born[k] ** 2);
  return Math.sqrt(a / (b || 1));
}

/** The same look, answered by the brain as it is and by the brain with something taken away. */
export function compared(g, w, h, theme, { whole, less }) {
  const sum = (p) => [["A step", p.subarray(1, 9).reduce((s, v) => s + v, 0)], ...[...p].map((v, a) => [ACTIONS[a], v, a]).filter(([, , a]) => a === 0 || a > 8)], A = sum(whole), B = sum(less);
  const rows = A.map(([name, v], k) => [name, v, B[k][1]]).sort((a, b) => Math.max(b[1], b[2]) - Math.max(a[1], a[2])).slice(0, 4);
  return chart.bars(g, w, h, theme, { rows: rows.flatMap(([name, a, b]) => [{ name, value: a, colour: theme.series[0], note: "the brain as it is" }, { name: "", value: b, colour: theme.series[1], note: "with that part taken away" }]), range: [0, 1], words: (v) => Math.round(v * 100) + "%" });
}

/** How long each unit of memory holds on, by its leak alone and as measured in the running loop. */
export function holds(g, w, h, theme, { keep, measured }) {
  const long = 1000, scale = (t) => Math.log10(1 + Math.min(long, t));
  return chart.bars(g, w, h, theme, { rows: measured.map((t, m) => ({ name: `Memory ${m + 1}`, value: scale(t), colour: theme.series[0], told: t === Infinity ? "longer" : ticksWords(t).replace("about ", "").replace(/ ticks?$/, ""), note: `by its leak alone ${ticksWords(leak(keep[m]))}` })), range: [0, scale(long)], words: (_, r) => r.told });
}
