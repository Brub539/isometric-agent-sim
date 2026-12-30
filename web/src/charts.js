// The kinds of chart on the page, drawn on canvas. Each takes (g, width, height, theme, data) and returns what
// is under a point: { x, y, lines } or nothing.

import { FONT, clamp, css, number, rgb } from "./theme.js";

const SMALL = `12px ${FONT}`;
const BOLD = `600 12px ${FONT}`;

export function write(g, text, x, y, { colour, font, align = "left", base = "alphabetic" }) {
  g.font = font ? BOLD : SMALL;
  g.fillStyle = colour;
  g.textAlign = align;
  g.textBaseline = base;
  g.fillText(text, x, y);
}

/** Round numbers that cover a range. */
export function ticks(low, high, count) {
  const raw = (high - low) / count;
  const ten = 10 ** Math.floor(Math.log10(raw));
  const step = [1, 2, 2.5, 5, 10].map((k) => k * ten).find((s) => s >= raw * 0.999);
  const out = [];
  for (let k = Math.ceil(low / step - 1e-9); k * step <= high + step * 1e-6; k++) out.push(k * step || 0);
  return out;
}

const extent = (values) => [Math.min(...values), Math.max(...values)];
const colourOf = (theme, tone) => (tone === undefined ? theme.rest : theme.series[tone]);

/** Axes with their names; returns the plot's box and its two scales. */
function frame(g, w, h, theme, { x, y, at, xName, yName, right }) {
  const box = { x0: 40, x1: w - right, y0: 24, y1: h - 36 };
  const X = (v) => box.x0 + ((v - x[0]) / (x[1] - x[0])) * (box.x1 - box.x0);
  const Y = (v) => box.y1 - ((v - y[0]) / (y[1] - y[0])) * (box.y1 - box.y0);
  for (const v of ticks(...y, 4)) {
    g.fillStyle = theme.line;
    g.fillRect(box.x0, Math.round(Y(v)), box.x1 - box.x0, 1);
    write(g, number(v), box.x0 - 7, Y(v), { colour: theme.soft, align: "right", base: "middle" });
  }
  for (const v of at ?? ticks(...x, 4)) {
    const middle = clamp(X(v), box.x0 + 6, box.x1 - 8);
    write(g, number(v), middle, box.y1 + 16, { colour: theme.soft, align: "center" });
  }
  write(g, xName, (box.x0 + box.x1) / 2, h - 3, { colour: theme.soft, align: "center" });
  write(g, yName, 0, 11, { colour: theme.soft });
  return { ...box, X, Y };
}

/** Names at the ends of lines, moved apart just enough to be read. */
function endNames(g, theme, ends, f) {
  ends.sort((a, b) => a.y - b.y);
  let above = -Infinity;
  for (const end of ends) end.y = above = Math.max(end.y, above + 15);
  let below = f.y1;
  for (const end of ends.toReversed()) {
    end.y = Math.min(end.y, below);
    below = end.y - 15;
    write(g, end.name, f.x1 + 8, end.y, { colour: theme.ink, font: "bold", base: "middle" });
  }
}

/**
 * Lines over a shared x. series: [{ name, tone, y }]; one without a name is one of many and stays faint.
 * `change` is a moment to mark, `top` the end of the scale where it is known, `marks` a dot for each value. */
export function lines(g, w, h, theme, { x, series, xName, yName, change, top, marks }) {
  g.font = BOLD;
  const right = Math.max(...series.map((s) => (s.name ? g.measureText(s.name).width + 14 : 8)));
  const [low, high] = extent(series.flatMap((s) => s.y));
  const f = frame(g, w, h, theme, { x: extent(x), y: [Math.min(0, low), top ?? high * 1.05], at: marks && x, xName, yName, right });
  if (change !== undefined) {
    g.fillStyle = theme.ink;
    g.fillRect(f.X(change), f.y0, 1, f.y1 - f.y0);
  }
  const ends = [];
  g.lineJoin = "round";
  for (const s of series) {
    g.strokeStyle = s.name ? colourOf(theme, s.tone) : css(rgb(theme.series[0]), 0.3);
    g.lineWidth = s.name ? 2.5 : 1.2;
    g.beginPath();
    s.y.forEach((v, k) => g.lineTo(f.X(x[k]), f.Y(v)));
    g.stroke();
    if (marks) s.y.forEach((v, k) => dot(g, theme, f.X(x[k]), f.Y(v), 4.5, colourOf(theme, s.tone)));
    if (s.name) ends.push({ name: s.name, y: f.Y(s.y.at(-1)) });
  }
  endNames(g, theme, ends, f);
  return (px, py) => {
    if (px < f.x0 || px > f.x1 || py < f.y0 || py > f.y1) return null;
    const near = x.reduce((best, v, k) => (Math.abs(f.X(v) - px) < Math.abs(f.X(x[best]) - px) ? k : best), 0);
    const said = series.filter((s) => s.name && near < s.y.length).map((s) => `${s.name} ${number(s.y[near])}`);
    return [`${number(x[near])} ${xName.toLowerCase()}`, ...said];
  };
}

/** A dot with a ring of the surface around it, so that those that touch stay apart. */
function dot(g, theme, x, y, r, colour) {
  g.fillStyle = theme.surface;
  g.beginPath();
  g.arc(x, y, r + 2, 0, 7);
  g.fill();
  g.fillStyle = colour;
  g.beginPath();
  g.arc(x, y, r, 0, 7);
  g.fill();
}

/** A bar from nothing for each group, its 95% range, and a dot under it for each training. rows: [{ name, tone, value, low, high, dots }]. */
export function dots(g, w, h, theme, { rows, xName }) {
  const gap = (h - 40) / rows.length;
  const most = Math.max(...rows.flatMap((r) => [r.high, ...r.dots]));
  const X = (v) => (v / most) * (w - 44);
  rows.forEach((r, k) => {
    const y = gap * k + 9;
    const bar = y + 13;
    const tall = Math.min(18, gap - 26);
    write(g, r.name, 0, y, { colour: theme.ink, base: "middle" });
    g.fillStyle = colourOf(theme, r.tone);
    g.beginPath();
    g.roundRect(0, bar, Math.max(2, X(r.value)), tall, [0, 4, 4, 0]);
    g.fill();
    g.fillStyle = theme.ink;
    const middle = bar + tall / 2;
    g.fillRect(X(r.low), middle - 0.75, X(r.high) - X(r.low), 1.5);
    for (const v of [r.low, r.high]) g.fillRect(X(v) - 0.75, middle - 4, 1.5, 8);
    if (r.tone !== undefined) for (const v of r.dots) dot(g, theme, X(v), bar + tall + 8, 3, colourOf(theme, r.tone));
    write(g, number(r.value), Math.max(X(r.high), X(r.value), ...r.dots.map(X)) + 10, middle, { colour: theme.ink, font: "bold", base: "middle" });
  });
  write(g, xName, 0, h - 4, { colour: theme.soft });
  return (px, py) => {
    const r = rows[Math.floor(py / gap)];
    return r ? [`${r.name}: ${number(r.value)}`, `${number(r.low)} to ${number(r.high)}`] : null;
  };
}

/** What was learned, first things first: a small line over the training for each, a dot where half of it was there, and how it stands now. */
export function skills(g, w, h, theme, { rows, x, xName }) {
  const gap = (h - 34) / rows.length;
  const from = w * 0.52;
  const X = (v) => from + ((v - x[0]) / (x.at(-1) - x[0])) * (w - from - 8);
  for (const v of ticks(x[0], x.at(-1), 3)) {
    g.fillStyle = theme.line;
    g.fillRect(Math.round(X(v)), 0, 1, gap * rows.length);
    write(g, number(v), X(v), h - 20, { colour: theme.soft, align: "center" });
  }
  write(g, xName, (from + w) / 2, h - 3, { colour: theme.soft, align: "center" });
  rows.forEach((r, k) => {
    const top = gap * k;
    const [low, high] = extent([1, ...r.y]);
    const Y = (v) => top + gap - 8 - ((v - low) / (high - low || 1)) * (gap - 22);
    write(g, r.name, 0, top + gap / 2 - 17, { colour: theme.ink, font: "bold", base: "middle" });
    r.says.split(", ").forEach((say, n) => write(g, say, 0, top + gap / 2 + 16 * n, { colour: theme.soft, base: "middle" }));
    g.fillStyle = theme.rest;
    g.fillRect(from, Y(1) - 0.75, w - from - 8, 1.5);
    g.strokeStyle = theme.series[0];
    g.lineWidth = 2;
    g.lineJoin = "round";
    g.beginPath();
    r.y.forEach((v, n) => g.lineTo(X(x[n]), Y(v)));
    g.stroke();
    const n = Math.max(1, x.findIndex((v) => v >= r.mark));
    const share = (r.mark - x[n - 1]) / (x[n] - x[n - 1] || 1);
    dot(g, theme, X(r.mark), Y(r.y[n - 1] + share * (r.y[n] - r.y[n - 1])), 4.5, theme.series[0]);
  });
  return (px, py) => {
    const r = rows[Math.floor(py / gap)];
    return r ? [`${r.name}: ${r.says}`, `Half learned at ${number(r.mark)} ${xName.toLowerCase()}`] : null;
  };
}

/** One bar a row, with its 95% range. rows: [{ name, value, low, high }]. Those that may be chance stay grey. */
export function bars(g, w, h, theme, { rows, xName, percent }) {
  g.font = SMALL;
  h -= 6;
  const say = (v) => (percent ? `${v > 0 ? "+" : ""}${Math.round(v)}%` : number(v));
  const left = Math.max(...rows.map((r) => g.measureText(r.name).width)) + 12;
  const gap = (h - 22) / rows.length;
  const [low, high] = extent([0, ...rows.flatMap((r) => [r.low, r.high])]);
  const X = (v) => left + 4 + ((v - low) / (high - low)) * (w - left - 58);
  rows.forEach((r, k) => {
    const y = gap * (k + 0.5);
    const sure = r.low > 0 || r.high < 0;
    const [from, to] = extent([X(0), X(r.value)]);
    write(g, r.name, left - 8, y, { colour: theme.ink, align: "right", base: "middle" });
    g.fillStyle = sure ? theme.series[r.value > 0 ? 0 : 1] : theme.rest;
    g.fillRect(from, y - 8, Math.max(1, to - from), 16);
    g.fillStyle = theme.ink;
    g.fillRect(X(r.low), y - 0.75, X(r.high) - X(r.low), 1.5);
    for (const v of [r.low, r.high]) g.fillRect(X(v) - 0.75, y - 4, 1.5, 8);
    const end = Math.max(X(r.high), to) + 7;
    write(g, say(r.value), end, y, { colour: theme.ink, font: "bold", base: "middle" });
  });
  g.fillStyle = theme.soft;
  g.fillRect(X(0) - 0.5, 0, 1, gap * rows.length);
  write(g, xName, left + 4, h - 3, { colour: theme.soft });
  return (px, py) => {
    const r = rows[Math.floor(py / gap)];
    return r ? [`${r.name} ${say(r.value)}`, `${say(r.low)} to ${say(r.high)}`] : null;
  };
}
