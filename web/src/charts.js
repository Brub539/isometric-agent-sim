// The two kinds of chart on the page, drawn on canvas. Each takes (g, width, height, theme, data) and returns what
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
function frame(g, w, h, theme, { x, y, xName, yName, right }) {
  const box = { x0: 40, x1: w - right, y0: 24, y1: h - 36 };
  const X = (v) => box.x0 + ((v - x[0]) / (x[1] - x[0])) * (box.x1 - box.x0);
  const Y = (v) => box.y1 - ((v - y[0]) / (y[1] - y[0])) * (box.y1 - box.y0);
  for (const v of ticks(...y, 3)) {
    g.fillStyle = theme.line;
    g.fillRect(box.x0, Math.round(Y(v)), box.x1 - box.x0, 1);
    write(g, number(v), box.x0 - 7, Y(v), { colour: theme.soft, align: "right", base: "middle" });
  }
  for (const v of ticks(...x, 4)) {
    const at = clamp(X(v), box.x0 + 6, box.x1 - 8);
    write(g, number(v), at, box.y1 + 16, { colour: theme.soft, align: "center" });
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
 * `change` is a moment to mark, `top` the end of the scale where it is known. */
export function lines(g, w, h, theme, { x, series, xName, yName, change, top }) {
  g.font = BOLD;
  const right = Math.max(...series.map((s) => (s.name ? g.measureText(s.name).width + 14 : 8)));
  const [low, high] = extent(series.flatMap((s) => s.y));
  const f = frame(g, w, h, theme, { x: extent(x), y: [Math.min(0, low), top ?? high * 1.05], xName, yName, right });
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

/** One bar a row, with its 95% range. rows: [{ name, value, low, high }]. Those that may be chance stay grey. */
export function bars(g, w, h, theme, { rows, xName, percent }) {
  g.font = SMALL;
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
