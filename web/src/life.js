// One life: what a single forager is, senses, wants, expects and does, straight from its brain.

import * as chart from "./charts.js";
import { FONT, along, clamp, css, diverge, mix, number, rgb } from "./theme.js";
import { ACTIONS, ANIMALS, EXPECTS, NATURES, NEEDS, PLANTS, PLANT_COLORS, TEMPER } from "./names.js";
import { DRIVES, HIDDEN, MEMORY, OUT, PLACE, PLACES, PULL, SELF, VALUE_HIDDEN } from "./engine.js";
import { forager } from "./sprites.js";

const INPUTS = [
  ["Plants", 0, 8], ["Meat", 8, 9], ["Foragers", 9, 14], ["Animals", 14, 18], ["Cries and calls", 18, 25], ["Tracks", 25, 29], ["Water", 29, 30], ["Fire and shelter", 30, 31],
  ["Lie of the land", 31, 36], ["Places it remembers", 36, 39], ["Tastes and fears", 42, 44],
];
const BODY = [["Its body", 0, 10], ["Day and weather", 10, 14], ["What just happened", 14, 38]];
const DX = [0, 1, 1, 0, -1, -1, -1, 0, 1], DY = [0, 0, 1, 1, 1, 0, -1, -1, -1];
const cap = (s) => s[0].toUpperCase() + s.slice(1);

/** The eight directions as seen on screen, where x runs right and down and y left and down. */
const onScreen = (a) => {
  const x = DX[a] - DY[a], y = (DX[a] + DY[a]) / 2, n = Math.hypot(x, y) || 1;
  return [x / n, (y / n) * 0.72];
};

/** What it would do next, as petals around it, and the things right here as bars. */
export function decides(g, w, h, theme, head) {
  const cx = Math.min(w * 0.3, 110), cy = h / 2 + 4, r = Math.min(cx - 6, h * 0.5 - 4);
  g.strokeStyle = theme.line;
  g.lineWidth = 1;
  for (const k of [0.5, 1]) {
    g.beginPath();
    g.ellipse(cx, cy, r * k, r * k * 0.72, 0, 0, 7);
    g.stroke();
  }
  const most = Math.max(0.12, ...head.probs.slice(1, 9));
  for (let a = 1; a <= 8; a++) {
    const p = head.probs[a] / most;
    if (p < 0.01) continue;
    const [dx, dy] = onScreen(a), long = r * (0.18 + 0.82 * Math.sqrt(p)), side = 0.17;
    g.fillStyle = a === head.action ? theme.accent : theme.series[0];
    g.beginPath();
    g.moveTo(cx, cy);
    g.quadraticCurveTo(cx + dx * long * 0.6 - dy * long * side * 1.6, cy + dy * long * 0.6 + dx * long * side, cx + dx * long, cy + dy * long);
    g.quadraticCurveTo(cx + dx * long * 0.6 + dy * long * side * 1.6, cy + dy * long * 0.6 - dx * long * side, cx, cy);
    g.fill();
  }
  const here = [...head.probs].map((p, a) => [p, a]).filter(([p, a]) => (a === 0 || a > 8) && p > 0.004).sort((a, b) => b[0] - a[0]).slice(0, 5), walk = head.probs.slice(1, 9).reduce((s, v) => s + v, 0);
  const rows = [["Walk", walk, head.action >= 1 && head.action <= 8], ...here.map(([p, a]) => [ACTIONS[a], p, a === head.action])], left = cx + r + 18;
  g.save();
  g.translate(left, 6);
  chart.bars(g, w - left, Math.min(h - 8, rows.length * 25), theme, { rows: rows.map(([name, value, on]) => ({ name, value, colour: on ? theme.accent : theme.series[0] })), range: [0, 1], words: (v) => Math.round(v * 100) + "%" });
  g.restore();
}

/** What it feels: the needs that weigh on it, each by how much its genes make it care. */
export function needs(g, w, h, theme, head) {
  const rows = NEEDS.map((name, k) => ({ name, value: head.needs[k] * head.temper[k], note: `need ${number(head.needs[k])}, weight ${number(head.temper[k])}` })).sort((a, b) => b.value - a.value).slice(0, 5);
  return chart.bars(g, w, h, theme, { rows: rows.map((r) => ({ ...r, colour: theme.series[1] })), range: [0, Math.max(0.3, rows[0].value)], words: (v) => v.toFixed(2) });
}

/** Plants and animals: what they are, what it felt at birth, and what it thinks now. */
export function likes(g, w, h, theme, head, truth) {
  const order = [...Array(8).keys()].sort((a, b) => truth.nature[a] - truth.nature[b]), size = (h - 22) / 12, left = 164, col = (w - left - 8) / 3;
  ["At birth", "Now", "Remembers"].forEach((n, k) => chart.write(g, n, left + col * (k + 0.5), 11, { colour: theme.soft, align: "center" }));
  const cell = (k, y, v, colour, text) => {
    g.fillStyle = v === null ? theme.wash : css(colour);
    g.beginPath();
    g.roundRect(left + col * k + 1, y + 1, col - 2, size - 2, 3);
    g.fill();
    if (v !== null) chart.write(g, text, left + col * (k + 0.5), y + size / 2, { colour: colour[0] * 0.3 + colour[1] * 0.59 + colour[2] * 0.11 > 140 ? "#14242b" : "#fff", align: "center", base: "middle" });
  };
  const eat = (v) => [v, along(theme.ramp, v), Math.round(v * 100) + "%"], lean = (v) => [v, diverge(theme, v), (v > 0 ? "+" : "") + v.toFixed(2)];
  order.forEach((k, j) => {
    const y = 20 + j * size;
    g.fillStyle = PLANT_COLORS[k];
    g.strokeStyle = theme.rest;
    g.lineWidth = 1;
    g.beginPath();
    g.arc(8, y + size / 2, 5, 0, 7);
    g.fill();
    g.stroke();
    chart.write(g, `${PLANTS[k]}, ${NATURES[truth.nature[k]]}`, 20, y + size / 2, { colour: theme.ink, base: "middle", most: left - 26 });
    cell(0, y, ...eat(head.instinct[k]));
    cell(1, y, ...eat(head.opinion[k]));
    cell(2, y, ...(head.liked[k] ? lean(head.liked[k]) : [null]));
  });
  [0, 1, 2, 3].map((look) => [truth.kindOf[look], look]).sort((a, b) => a[0] - b[0]).forEach(([kind, look], j) => {
    const y = 22 + (8 + j) * size;
    chart.write(g, `${ANIMALS[kind]}, ${kind < 2 ? "hunts" : kind === 3 ? "fights back" : "harmless"}`, 20, y + size / 2, { colour: theme.ink, base: "middle", most: left - 26 });
    cell(0, y, ...lean(head.instinct[8 + look]));
    cell(1, y, ...lean(head.opinion[8 + look]));
    cell(2, y, ...(head.feared[look] ? lean(-head.feared[look]) : [null]));
  });
}

/** What it expected of its last act, against what it usually gets wrong. */
export function expects(g, w, h, theme, head) {
  return chart.bars(g, w, h, theme, { rows: EXPECTS.map((name, k) => ({ name: cap(name), value: head.expected[k], colour: head.expected[k] >= 0 ? theme.series[2] : theme.series[1] })), range: [Math.min(-0.3, ...head.expected), Math.max(0.6, ...head.expected)], words: (v) => (v > 0 ? "+" : "") + v.toFixed(2) });
}

const DRIVE_NAMES = ["Always", "When hungry", "When thirsty", "When cold", "When hurt", "When tired", "When lonely", "When sick"];
const SIGHTS = [["Liked food", 42], ["Water", 29], ["Others", 9], ["Family", 13], ["Feared animal", 43], ["Fire", 30], ["Shelter", 40], ["Food was", 36], ["Water was", 37], ["Harm was", 38], ["Uphill", 31]];

/** What draws it and what repels it, in every state it can be in: its inborn drives, as life has changed them. */
export function draws(g, w, h, theme, head) {
  const start = (PLACE + SELF + MEMORY) * HIDDEN + HIDDEN * OUT + OUT + HIDDEN + 1 + (PLACE + DRIVES) * OUT, at = (n, f) => head.weights[start + n * PULL + f];
  const cells = SIGHTS.map(([, f]) => DRIVE_NAMES.map((_, n) => at(n, f))), top = Math.max(0.3, ...cells.flat().map(Math.abs));
  return chart.grid(g, w, h, theme, { rows: SIGHTS.map((s) => s[0]), columns: DRIVE_NAMES.map((n) => n.replace("When ", "")), cells, paint: (v) => diverge(theme, v / top), words: (v) => (v > 0 ? "+" : "") + v.toFixed(1) });
}

/** The brain at work: what comes in, the hidden units, what goes out, and the strongest connections in use. */
export function network(g, w, h, theme, head) {
  const units = head.units, act = head.hidden.subarray(0, HIDDEN), place = head.places.subarray(0, PLACE), W = head.weights, A = HIDDEN;
  // Which place it is attending to: the one it acted on.
  const at = head.action >= 1 && head.action <= 8 ? head.action : 0, there = head.places.subarray(at * PLACE, (at + 1) * PLACE), on = head.hidden.subarray(at * HIDDEN, (at + 1) * HIDDEN);
  const groups = [...INPUTS.map(([n, a, b]) => [n, there, a, b, 0]), ...BODY.map(([n, a, b]) => [n, head.me, a, b, PLACE]), ["Memory", head.memory, 0, MEMORY, PLACE + SELF]];
  const left = 132, right = w - 92, mid = (left + right) / 2, rowIn = (h - 16) / groups.length, outs = ["Step there", ...[0, 9, 10, 11, 13, 14, 21].map((a) => ACTIONS[a])], rowOut = (h - 16) / outs.length;
  const cols = units > 16 ? 2 : 1, per = Math.ceil(units / cols), unitAt = (k) => [mid + (cols === 2 ? ((k / per) | 0 ? 15 : -15) : 0), 10 + ((k % per) + 0.5) * ((h - 16) / per)];
  const inFlow = groups.map(([, x, a, b, row]) => {
    const f = new Float32Array(units);
    for (let r = a; r < b; r++) if (x[r]) for (let k = 0; k < units; k++) f[k] += x[r] * W[(row + r) * A + k];
    return f;
  });
  const start = (PLACE + SELF + MEMORY) * A, outFlow = outs.map((_, o) => {
    const f = new Float32Array(units);
    for (let k = 0; k < units; k++) f[k] = o === 0 ? on[k] * W[start + HIDDEN * OUT + OUT + k] : act[k] * W[start + k * OUT + (o === 1 ? 0 : [0, 0, 1, 2, 3, 5, 6, 13][o])];
    return f;
  });
  const line = (x1, y1, x2, y2, v, top) => {
    const a = Math.abs(v) / top;
    if (a < 0.16) return;
    g.strokeStyle = css(rgb(v > 0 ? theme.series[0] : theme.series[1]), 0.12 + 0.6 * a);
    g.lineWidth = 0.6 + 2.6 * a;
    g.beginPath();
    g.moveTo(x1, y1);
    g.bezierCurveTo((x1 + x2) / 2, y1, (x1 + x2) / 2, y2, x2, y2);
    g.stroke();
  };
  const topIn = Math.max(1e-6, ...inFlow.flatMap((f) => [...f].map(Math.abs))), topOut = Math.max(1e-6, ...outFlow.flatMap((f) => [...f].map(Math.abs)));
  inFlow.forEach((f, j) => f.forEach((v, k) => line(left + 6, 10 + (j + 0.5) * rowIn, unitAt(k)[0] - 6, unitAt(k)[1], v, topIn)));
  outFlow.forEach((f, j) => f.forEach((v, k) => line(unitAt(k)[0] + 6, unitAt(k)[1], right - 6, 10 + (j + 0.5) * rowOut, v, topOut)));
  const busy = Math.max(1e-6, ...[...on].map(Math.abs));
  for (let k = 0; k < units; k++) {
    const [x, y] = unitAt(k), v = on[k] / busy;
    g.fillStyle = theme.surface;
    g.beginPath();
    g.arc(x, y, 6.5, 0, 7);
    g.fill();
    g.fillStyle = css(mix(rgb(theme.middle), rgb(theme.series[0]), clamp(v)));
    g.strokeStyle = css(rgb(theme.ink), 0.25 + 0.75 * clamp((head.gates[k] - 0.4) / 1.2));
    g.lineWidth = 1.4;
    g.beginPath();
    g.arc(x, y, Math.min(5, ((h - 16) / per) * 0.38), 0, 7);
    g.fill();
    g.stroke();
  }
  groups.forEach(([name, x, a, b], j) => {
    let s = 0;
    for (let r = a; r < b; r++) s = Math.max(s, Math.abs(x[r]));
    chart.write(g, name, left - 2, 10 + (j + 0.5) * rowIn, { colour: s > 0.02 ? theme.ink : theme.faint, align: "right", base: "middle", most: left - 4 });
  });
  outs.forEach((name, j) => chart.write(g, name, right, 10 + (j + 0.5) * rowOut, { colour: theme.ink, base: "middle" }));
  return (px, py) => {
    for (let k = 0; k < units; k++) {
      const [x, y] = unitAt(k);
      if ((x - px) ** 2 + (y - py) ** 2 < 80) return { x, y, lines: [`Hidden unit ${k + 1}`, `active ${number(on[k])}`, `open to learning ${number(head.gates[k])}`] };
    }
  };
}

/** How far the connections that read each kind of input have moved since birth. */
export function rewired(g, w, h, theme, head) {
  const now = head.weights, then = head.birthWeights;
  const moved = (row, a, b) => {
    let s = 0;
    for (let r = a; r < b; r++) for (let k = 0; k < HIDDEN; k++) s += (now[(row + r) * HIDDEN + k] - then[(row + r) * HIDDEN + k]) ** 2;
    return Math.sqrt(s / (b - a));
  };
  const rows = [...INPUTS.map(([n, a, b]) => [n, moved(0, a, b)]), ...BODY.map(([n, a, b]) => [n, moved(PLACE, a, b)]), ["Memory", moved(PLACE + SELF, 0, MEMORY)]].sort((a, b) => b[1] - a[1]).slice(0, 7);
  return chart.bars(g, w, h, theme, { rows: rows.map(([name, value]) => ({ name, value })), range: [0, Math.max(1e-4, rows[0][1])], words: (v) => v.toFixed(3) });
}

/** Where it remembers food, water and harm, with itself in the middle. */
export function remembers(g, w, h, theme, head, x, y) {
  const spots = [];
  for (let k = 0; k < 16; k++) if (head.spots[k * 4 + 3] > 0.02) spots.push(head.spots.subarray(k * 4, k * 4 + 4));
  const cx = w / 2, cy = h / 2, far = Math.max(12, ...spots.map((s) => Math.hypot(s[0] - x, s[1] - y))), k = (Math.min(w, h * 1.7) / 2 - 16) / far;
  g.strokeStyle = theme.line;
  g.lineWidth = 1;
  for (const r of [0.5, 1]) {
    g.beginPath();
    g.ellipse(cx, cy, far * k * r, far * k * r * 0.56, 0, 0, 7);
    g.stroke();
  }
  chart.write(g, `${Math.round(far * 100)} m`, cx + far * k * 0.72, cy - far * k * 0.45, { colour: theme.faint });
  const colours = [theme.series[2], theme.series[0], theme.accent], points = spots.map((s) => {
    const dx = s[0] - x, dy = s[1] - y;
    return [cx + ((dx - dy) * k) / 1.42, cy + ((dx + dy) * k * 0.56) / 1.42, s];
  });
  for (const [px, py, s] of points) {
    g.fillStyle = theme.surface;
    g.beginPath();
    g.arc(px, py, 5 + 4 * s[3], 0, 7);
    g.fill();
    g.fillStyle = css(rgb(colours[s[2]]), 0.35 + 0.65 * s[3]);
    g.beginPath();
    g.arc(px, py, 3 + 4 * s[3], 0, 7);
    g.fill();
  }
  forager(g, cx, cy + 9, 22, theme.dark ? "#a194f5" : "#8b6cff");
  let at = 0;
  ["Food", "Water", "Harm"].forEach((n, j) => {
    g.fillStyle = colours[j];
    g.beginPath();
    g.arc(at + 5, h - 6, 4, 0, 7);
    g.fill();
    chart.write(g, n, at + 13, h - 2, { colour: theme.soft });
    g.font = `12px ${FONT}`;
    at += 27 + g.measureText(n).width;
  });
  return (px, py) => {
    const near = points.find((p) => (p[0] - px) ** 2 + (p[1] - py) ** 2 < 120);
    if (near) return { x: near[0], y: near[1], lines: [["Food", "Water", "Harm"][near[2][2]], `sure ${Math.round(near[2][3] * 100)}%`] };
  };
}

/** How good life seemed, and how wrong it was each time, over the last moments. */
export function mood(g, w, h, theme, trail) {
  return chart.lines(g, w, h, theme, { x: trail.tick, xWords: (t) => `${Math.round(t - trail.tick[trail.tick.length - 1])}`, xName: "Ticks ago", series: [{ name: "expects", colour: theme.series[0], y: trail.value }, { name: "error", colour: theme.series[1], y: trail.error }] });
}

/** Its character against everyone else's: how many of the others have less of each. */
export function character(g, w, h, theme, head, others) {
  const rows = TEMPER.map((name, k) => {
    const all = others.map((o) => o[k]);
    return { name, value: all.length ? all.filter((v) => v < head.temper[k]).length / all.length : 0.5 };
  });
  return chart.bars(g, w, h, theme, { rows: rows.map((r) => ({ ...r, colour: r.value >= 0.5 ? theme.series[0] : theme.series[1] })), range: [0, 1], words: (v) => Math.round(v * 100) + "%", reference: { x: 0.5 } });
}

export const WEIGHTS_NOTE = `${PLACES} places, ${SELF} inner senses, ${MEMORY} memory cells, up to ${HIDDEN} hidden units, and ${VALUE_HIDDEN} more that judge how good life is`;
