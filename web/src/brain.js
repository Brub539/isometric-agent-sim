// One brain as it runs: what it senses, its hidden units, its memory and what it is about to do.

import { HIDDEN, MEMORY, OUT, PLACE, SELF, WAYS } from "./engine.js";
import { ACTS, ACTS_SHORT, SENSES } from "./names.js";
import { write } from "./charts.js";
import { clamp, css, mix, rgb } from "./theme.js";

const SENSE = Object.entries(SENSES);
const ACT = Object.entries(ACTS);
const FEWER = Object.entries(ACTS_SHORT);
const ROW = 15; // pixels that a row of the acts needs to be read
const INPUTS = [...SENSE.map(([name]) => name), "Body"];
const COLUMNS = Math.ceil(HIDDEN / 16); // that the hidden units stand in
const ROWS = Math.ceil(HIDDEN / COLUMNS);
const ASIDE = 34; // pixels from one column to the next, at most
/** How many of the strongest links are drawn, by layer. */
const LINKS = { sense: 14, act: 8, recall: 6, store: 6 };
const FOCUSED = 3; // times as many for the unit that was tapped

const goes = (act) => act >= 1 && act <= WAYS;
/** The place whose hidden units decided: the one it sets out for, or the one underfoot. */
const chosenPlace = (tick) => (goes(tick.said[0]) ? tick.said[0] : 0);

/** Every signal of one tick: what a unit sends times the weight it is sent through. */
function signals(tick, weights, rows) {
  const q = chosenPlace(tick);
  const out = { sense: [], act: [], recall: [], store: [] };
  const sends = tick.hidden.subarray(q * HIDDEN, (q + 1) * HIDDEN);
  for (let k = 0; k < HIDDEN; k++) {
    if (!sends[k]) continue; // silent, or a unit this brain does not have
    const weight = (row) => weights.senses[row * HIDDEN + k];
    SENSE.forEach(([, numbers], s) => {
      const sum = numbers.reduce((n, f) => n + tick.places[q * PLACE + f] * weight(f), 0);
      out.sense.push({ from: `in${s}`, to: `hidden${k}`, sum });
    });
    let body = 0;
    for (let f = 0; f < SELF; f++) body += tick.me[f] * weight(PLACE + f);
    out.sense.push({ from: `in${SENSE.length}`, to: `hidden${k}`, sum: body });
    for (let m = 0; m < MEMORY; m++) {
      const recall = tick.memoryBefore[m] * weight(PLACE + SELF + m);
      out.recall.push({ from: `memory${m}`, to: `hidden${k}`, sum: recall });
      const store = tick.hidden[k] * weights.memory[k * MEMORY + m];
      out.store.push({ from: `hidden${k}`, to: `memory${m}`, sum: store });
    }
    rows.forEach(([, all], a) => {
      const acts = all.filter((act) => act < WAYS + OUT); // the last is decided for each tile near by
      if (!acts.length) return;
      const sum = goes(acts[0])
        ? sends[k] * weights.step[k]
        : acts.reduce((n, act) => n + tick.hidden[k] * weights.acts[k * OUT + (act && act - WAYS)], 0) / acts.length;
      out.act.push({ from: `hidden${k}`, to: `act${a}`, sum });
    });
  }
  return out;
}

/** Where every unit stands in a picture of w by h. */
function layout(w, h) {
  const rows = (h - 72) / ACT.length < ROW ? FEWER : ACT;
  const at = {};
  const top = 14;
  const low = h - 58; // memory lies below this line
  const left = 72;
  const right = w - Math.max(96, w * 0.26);
  const middle = (left + right) / 2;
  const row = (k, n) => top + ((k + 0.5) * (low - top)) / n;
  INPUTS.forEach((_, k) => (at[`in${k}`] = [left, row(k, INPUTS.length)]));
  rows.forEach((_, k) => (at[`act${k}`] = [right, row(k, rows.length)]));
  for (let k = 0; k < HIDDEN; k++) {
    const column = Math.floor(k / ROWS);
    const x = middle + (column - (COLUMNS - 1) / 2) * Math.min(ASIDE, (right - left) / (COLUMNS + 1.5));
    at[`hidden${k}`] = [x, row((k % ROWS) + (column % 2 ? 0.5 : 0), ROWS + 0.5)];
  }
  const step = (right - left) / (MEMORY - 1);
  for (let m = 0; m < MEMORY; m++) at[`memory${m}`] = [left + m * step, h - 16];
  return { at, step, rows };
}

/** Blue for what excites, orange for what holds back. */
const heat = (theme, v) => {
  const pole = rgb(theme.series[v >= 0 ? 0 : 1]);
  return css(mix(rgb(theme.middle), pole, clamp(Math.abs(v)) ** 0.7));
};

function drawLinks(g, theme, at, links, most, focus, time) {
  const own = focus ? links.filter((l) => l.from === focus || l.to === focus) : links;
  const strongest = own.sort((a, b) => Math.abs(b.sum) - Math.abs(a.sum)).slice(0, most);
  const top = Math.abs(strongest[0]?.sum) || 1;
  strongest.forEach(({ from, to, sum }, n) => {
    const strength = Math.abs(sum) / top;
    const [a, b] = [at[from], at[to]];
    const upright = from.startsWith("memory") || to.startsWith("memory");
    g.strokeStyle = css(rgb(theme.series[sum > 0 ? 0 : 1]), 0.08 + 0.6 * strength);
    g.lineWidth = 0.6 + 2.4 * strength;
    g.lineDashOffset = -(time * 24 + n * 3) % 9;
    g.beginPath();
    g.moveTo(...a);
    if (upright) g.bezierCurveTo(a[0], (a[1] + b[1]) / 2, b[0], (a[1] + b[1]) / 2, ...b);
    else g.bezierCurveTo((a[0] + b[0]) / 2, a[1], (a[0] + b[0]) / 2, b[1], ...b);
    g.stroke();
  });
}

/** The network at one tick. Returns a function that names the unit under a point. */
export function network(g, w, h, theme, { tick, weights, focus, time }) {
  const { at, step, rows } = layout(w, h);
  const q = chosenPlace(tick);
  g.setLineDash([5, 4]);
  for (const [layer, links] of Object.entries(signals(tick, weights, rows))) {
    drawLinks(g, theme, at, links, LINKS[layer] * (focus ? FOCUSED : 1), focus, time);
  }
  g.setLineDash([]);

  const unit = (name, r, value) => {
    g.beginPath();
    g.arc(...at[name], r, 0, 7);
    g.fillStyle = theme.surface;
    g.fill();
    g.fillStyle = heat(theme, value);
    g.fill();
    g.lineWidth = focus === name ? 2.5 : 1;
    g.strokeStyle = focus === name ? theme.ink : theme.rest;
    g.stroke();
  };
  INPUTS.forEach((name, k) => {
    const seen = SENSE[k]?.[1].map((f) => tick.places[q * PLACE + f]) ?? [...tick.me];
    unit(`in${k}`, 7, Math.max(...seen.map(Math.abs)));
    const [x, y] = at[`in${k}`];
    write(g, name, x - 14, y, { colour: theme.ink, align: "right", base: "middle" });
  });
  const active = tick.hidden.subarray(q * HIDDEN, (q + 1) * HIDDEN);
  const loudest = Math.max(1, ...active);
  active.forEach((v, k) => unit(`hidden${k}`, 6.5, v / loudest));
  const fullest = Math.max(0.2, ...tick.memory.map(Math.abs));
  tick.memory.forEach((v, m) => unit(`memory${m}`, Math.min(7, step * 0.42), v / fullest));
  write(g, "Memory", at.memory0[0] - 14, h - 16, { colour: theme.ink, align: "right", base: "middle" });
  drawActs(g, w, theme, at, tick, unit, rows);
  return (px, py) => {
    const near = Object.entries(at).map(([name, [x, y]]) => [Math.hypot(x - px, y - py), name]);
    const [far, name] = near.reduce((a, b) => (b[0] < a[0] ? b : a));
    return far < 18 ? name : null;
  };
}

/** What it is about to do: a bar for how likely each act is, the one it chose in full colour. */
function drawActs(g, w, theme, at, tick, unit, rows) {
  rows.forEach(([row, acts], a) => {
    const chance = acts.reduce((sum, act) => sum + tick.probs[act], 0);
    const chosen = acts.includes(tick.said[0]);
    const name = chosen && rows === FEWER ? ACT.find(([, own]) => own.includes(tick.said[0]))[0] : row;
    const [x, y] = at[`act${a}`];
    unit(`act${a}`, 7, chance);
    const font = chosen ? "bold" : undefined;
    if (rows === FEWER) {
      // No room for a bar below the name: it lies behind it.
      const [wide, high] = [w - x - 12, at.act1[1] - at.act0[1] - 3];
      g.globalAlpha = chosen ? 0.45 : 0.6;
      g.fillStyle = chosen ? theme.series[0] : theme.rest;
      g.fillRect(x + 12, y - high / 2, wide * chance, high);
      g.globalAlpha = 1;
      write(g, name, x + 17, y, { colour: chosen ? theme.ink : theme.soft, base: "middle", font });
      return;
    }
    write(g, name, x + 14, y - 5, { colour: chosen ? theme.ink : theme.soft, base: "middle", font });
    g.fillStyle = theme.line;
    g.fillRect(x + 14, y + 5, w - x - 16, 4);
    g.fillStyle = chosen ? theme.series[0] : theme.rest;
    g.fillRect(x + 14, y + 5, (w - x - 16) * chance, 4);
  });
}

const EVENTS = [
  ["Ate", "#f4b400", (tick) => tick.said[0] === ACTS.Eat[0]],
  ["Drank", "#15b8b0", (tick) => tick.said[0] === ACTS.Drink[0]],
  ["Hurt", "#e5484d", (tick) => tick.me[7] > 0.05],
];
export const KEPT = 120; // ticks of thought to look back on

/** Its memory over the last ticks, a row for each unit, under what happened to it. */
export function memory(g, w, h, theme, { ticks }) {
  const left = 48;
  const top = EVENTS.length * 13 + 6;
  const wide = (w - left) / KEPT;
  const high = (h - top) / MEMORY;
  const start = left + (KEPT - ticks.length) * wide;
  EVENTS.forEach(([name, colour, happened], k) => {
    write(g, name, left - 8, k * 13 + 7, { colour: theme.soft, align: "right", base: "middle" });
    g.fillStyle = colour;
    ticks.forEach((tick, t) => happened(tick) && g.fillRect(start + t * wide, k * 13 + 2, wide + 0.5, 9));
  });
  for (let m = 0; m < MEMORY; m++) {
    const values = ticks.map((tick) => tick.memory[m]);
    const middle = (Math.max(...values) + Math.min(...values)) / 2;
    const reach = Math.max(1e-6, Math.max(...values) - middle);
    values.forEach((v, t) => {
      g.fillStyle = heat(theme, (v - middle) / reach);
      g.fillRect(start + t * wide, top + m * high, wide + 0.5, high - 1);
    });
  }
}
