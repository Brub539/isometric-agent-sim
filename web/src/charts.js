// Charts, drawn on canvas. Each takes (g, width, height, theme, data) and returns a function that says
// what is under a point: { x, y, lines } or nothing.

import { FONT, along, clamp, css, mix, number, rgb } from "./theme.js";

const SMALL = `12px ${FONT}`, BOLD = `600 12px ${FONT}`;

export function write(g, text, x, y, { colour, font = SMALL, align = "left", base = "alphabetic", most } = {}) {
  g.font = font;
  g.fillStyle = colour;
  g.textAlign = align;
  g.textBaseline = base;
  if (most) while (text.length > 3 && g.measureText(text).width > most) text = text.slice(0, -2).trimEnd() + "…";
  g.fillText(text, x, y);
}

/** Round numbers that cover a range. */
export function ticks(low, high, count = 4) {
  if (!(high > low)) high = low + 1;
  const raw = (high - low) / count, ten = 10 ** Math.floor(Math.log10(raw)), step = [1, 2, 2.5, 5, 10].map((k) => k * ten).find((s) => s >= raw);
  const out = [];
  for (let v = Math.ceil(low / step - 1e-9) * step; v <= high + step * 1e-6; v += step) out.push(Math.abs(v) < step * 1e-6 ? 0 : v);
  return out;
}

const extent = (values) => {
  let a = Infinity, b = -Infinity;
  for (const v of values) if (Number.isFinite(v)) (a = Math.min(a, v)), (b = Math.max(b, v));
  return a > b ? [0, 1] : [a, b];
};

/** Axes and gridlines; returns the plot's box and the two scales. */
function frame(g, w, h, theme, { x, y, xName, yName, xTicks, yTicks, left = 46, right = 14, top = 12, bottom = 34, xWords, yWords }) {
  if (yName) top += 14;
  const box = { x0: left, x1: w - right, y0: top, y1: h - bottom };
  const X = (v) => box.x0 + ((v - x[0]) / (x[1] - x[0] || 1)) * (box.x1 - box.x0), Y = (v) => box.y1 - ((v - y[0]) / (y[1] - y[0] || 1)) * (box.y1 - box.y0);
  g.strokeStyle = theme.line;
  g.lineWidth = 1;
  g.beginPath();
  for (const v of yTicks || ticks(...y, h < 170 ? 3 : 4)) {
    if (v < y[0] - 1e-9 || v > y[1] + 1e-9) continue;
    const at = Math.round(Y(v)) + 0.5;
    g.moveTo(box.x0, at);
    g.lineTo(box.x1, at);
    write(g, yWords ? yWords(v) : number(v), box.x0 - 7, at, { colour: theme.soft, align: "right", base: "middle" });
  }
  g.stroke();
  for (const v of xTicks || ticks(...x, Math.max(2, Math.floor((box.x1 - box.x0) / 90)))) {
    if (v < x[0] - 1e-9 || v > x[1] + 1e-9) continue;
    write(g, xWords ? xWords(v) : number(v), clamp(X(v), box.x0 + 8, box.x1 - 8), box.y1 + 16, { colour: theme.soft, align: "center" });
  }
  if (xName) write(g, xName, (box.x0 + box.x1) / 2, h - 3, { colour: theme.faint, align: "center" });
  if (yName) write(g, yName, 0, 11, { colour: theme.faint });
  return { ...box, X, Y };
}

function path(g, points) {
  let pen = false;
  g.beginPath();
  for (const [x, y] of points) {
    if (!Number.isFinite(y)) pen = false;
    else if (pen) g.lineTo(x, y);
    else g.moveTo(x, y), (pen = true);
  }
}

/** Names at the ends of lines, moved apart just enough to be read. */
function endNames(g, theme, ends, right, y0, y1) {
  ends.sort((a, b) => a.y - b.y);
  for (let k = 1; k < ends.length; k++) ends[k].at = Math.max(ends[k].y, (ends[k - 1].at ?? ends[k - 1].y) + 14);
  for (let k = ends.length - 1, floor = y1; k >= 0; k--, floor -= 14) ends[k].at = Math.max(y0, Math.min(ends[k].at ?? ends[k].y, floor));
  for (const e of ends) write(g, e.name, right + 8, e.at, { colour: theme.ink, font: BOLD, base: "middle" });
}

/**
 * Lines over a shared x. series: [{ name, colour, y: [], low: [], high: [], dash }]. marks: [{ x, name }] are
 * moments worth knowing; spans: [{ from, to, colour }] are shaded.
 */
export function lines(g, w, h, theme, { x, series, xName, yName, y, marks = [], spans = [], xWords, yWords, yTicks, reference, xRange }) {
  const names = series.length > 1, room = names ? Math.max(...series.map((s) => ((g.font = BOLD), g.measureText(s.name).width))) + 16 : 14;
  const range = y || (() => {
    const [a, b] = extent([...series.flatMap((s) => [...s.y, ...(s.low || []), ...(s.high || [])]), ...(reference ? [reference.y] : [])]);
    const low = a >= 0 && (a < b * 0.6 || a === b) ? 0 : a;
    return [low, b + (b - low) * 0.06 || 1];
  })();
  const f = frame(g, w, h, theme, { x: xRange || extent(x), y: range, xName, yName, right: room, xWords, yWords, yTicks });
  for (const s of spans) {
    g.fillStyle = s.colour;
    g.fillRect(f.X(s.from), f.y0, Math.max(1, f.X(s.to) - f.X(s.from)), f.y1 - f.y0);
  }
  marks.forEach((m) => {
    g.strokeStyle = theme.rest;
    g.lineWidth = 1;
    g.beginPath();
    g.moveTo(f.X(m.x), f.y0);
    g.lineTo(f.X(m.x), f.y1);
    g.stroke();
    if (m.name) write(g, m.name, f.X(m.x) + 4, f.y0 + 9, { colour: theme.soft, most: 120 });
  });
  if (reference) {
    g.strokeStyle = theme.soft;
    g.setLineDash([6, 4]);
    g.lineWidth = 1.5;
    g.beginPath();
    g.moveTo(f.x0, f.Y(reference.y));
    g.lineTo(f.x1, f.Y(reference.y));
    g.stroke();
    g.setLineDash([]);
    write(g, reference.name, f.x1, f.Y(reference.y) - 5, { colour: theme.soft, align: "right" });
  }
  for (const s of series)
    if (s.low) {
      const up = x.map((v, k) => [f.X(v), f.Y(s.high[k])]).filter((p) => Number.isFinite(p[1])), down = x.map((v, k) => [f.X(v), f.Y(s.low[k])]).filter((p) => Number.isFinite(p[1])).reverse();
      path(g, [...up, ...down]);
      g.fillStyle = css(rgb(s.colour), 0.16);
      g.fill();
    }
  const ends = [];
  for (const s of series) {
    const points = x.map((v, k) => [f.X(v), f.Y(s.y[k])]);
    path(g, points);
    g.strokeStyle = s.colour;
    g.lineWidth = 2;
    g.lineJoin = g.lineCap = "round";
    if (s.dash) g.setLineDash(s.dash);
    g.stroke();
    g.setLineDash([]);
    const last = points.filter((p) => Number.isFinite(p[1])).pop();
    if (last) ends.push({ name: s.name, y: last[1] });
  }
  if (names) endNames(g, theme, ends, f.x1, f.y0 + 6, f.y1);
  return (px, py) => {
    if (px < f.x0 - 8 || px > f.x1 + 8 || py < f.y0 || py > f.y1 || !x.length) return;
    let k = 0;
    x.forEach((v, j) => Math.abs(f.X(v) - px) < Math.abs(f.X(x[k]) - px) && (k = j));
    return { x: f.X(x[k]), y: py, rule: [f.y0, f.y1], lines: [xWords ? xWords(x[k]) : number(x[k]), ...series.map((s) => [s.colour, s.name, Number.isFinite(s.y[k]) ? (yWords ? yWords(s.y[k]) : number(s.y[k])) + (s.low ? ` (${number(s.low[k])} to ${number(s.high[k])})` : "") : "no data"])] };
  };
}

/** Parts of a whole over time. layers: [{ name, colour, y }], bottom first. */
export function layers(g, w, h, theme, { x, layers: all, xName, yName, xWords, marks = [], spans = [] }) {
  const room = Math.max(...all.map((s) => ((g.font = BOLD), g.measureText(s.name).width))) + 16;
  const total = x.map((_, k) => all.reduce((sum, s) => sum + s.y[k], 0));
  const f = frame(g, w, h, theme, { x: extent(x), y: [0, Math.max(...total) * 1.05 || 1], xName, yName, right: room, xWords });
  spans.forEach((s) => ((g.fillStyle = s.colour), g.fillRect(f.X(s.from), f.y0, Math.max(1, f.X(s.to) - f.X(s.from)), f.y1 - f.y0)));
  let under = x.map(() => 0);
  const ends = [];
  for (const s of all) {
    const over = under.map((v, k) => v + s.y[k]);
    path(g, [...x.map((v, k) => [f.X(v), f.Y(over[k])]), ...x.map((v, k) => [f.X(v), f.Y(under[k])]).reverse()]);
    g.fillStyle = s.colour;
    g.fill();
    path(g, x.map((v, k) => [f.X(v), f.Y(over[k])]));
    g.strokeStyle = theme.surface;
    g.lineWidth = 1.5;
    g.stroke();
    const last = x.length - 1;
    if (s.y[last] > total[last] * 0.03) ends.push({ name: s.name, y: f.Y((under[last] + over[last]) / 2) });
    under = over;
  }
  marks.forEach((m) => ((g.strokeStyle = theme.ink), (g.lineWidth = 1), g.beginPath(), g.moveTo(f.X(m.x), f.y0), g.lineTo(f.X(m.x), f.y1), g.stroke()));
  endNames(g, theme, ends, f.x1, f.y0 + 6, f.y1);
  return (px, py) => {
    if (px < f.x0 || px > f.x1 || py < f.y0 || py > f.y1) return;
    let k = 0;
    x.forEach((v, j) => Math.abs(f.X(v) - px) < Math.abs(f.X(x[k]) - px) && (k = j));
    return { x: f.X(x[k]), y: py, rule: [f.y0, f.y1], lines: [xWords ? xWords(x[k]) : number(x[k]), ...all.slice().reverse().map((s) => [s.colour, s.name, number(s.y[k])])] };
  };
}

/** One bar a row, with an optional range. rows: [{ name, value, low, high, colour, note }]. */
export function bars(g, w, h, theme, { rows, xName, words = number, range, reference }) {
  g.font = SMALL;
  const left = Math.min(w * 0.42, Math.max(...rows.map((r) => g.measureText(r.name).width)) + 12), gap = (h - (xName ? 20 : 4)) / rows.length, thick = Math.min(18, gap * 0.62);
  const [a, b] = range || extent([0, ...rows.flatMap((r) => [r.value, r.low ?? r.value, r.high ?? r.value]), ...(reference ? [reference.x] : [])]), end = w - 58;
  const X = (v) => left + ((v - a) / (b - a || 1)) * (end - left), zero = X(clamp(0, a, b));
  g.fillStyle = theme.rest;
  g.fillRect(zero - 0.5, 0, 1, gap * rows.length);
  rows.forEach((r, k) => {
    const y = gap * (k + 0.5), x = X(r.value);
    write(g, r.name, left - 10, y, { colour: theme.ink, align: "right", base: "middle", most: left - 10 });
    g.fillStyle = r.colour || theme.series[0];
    g.beginPath();
    const [p, q] = [Math.min(zero, x), Math.max(zero, x)], round = Math.min(4, (q - p) / 2);
    g.roundRect(p, y - thick / 2, Math.max(1, q - p), thick, x >= zero ? [0, round, round, 0] : [round, 0, 0, round]);
    g.fill();
    let after = Math.max(q, x);
    if (r.low !== undefined) {
      g.strokeStyle = theme.ink;
      g.lineWidth = 1.5;
      g.beginPath();
      g.moveTo(X(r.low), y);
      g.lineTo(X(r.high), y);
      for (const v of [r.low, r.high]) g.moveTo(X(v), y - 4), g.lineTo(X(v), y + 4);
      g.stroke();
      after = Math.max(after, X(r.high));
    }
    write(g, words(r.value), after + 7, y, { colour: theme.ink, font: BOLD, base: "middle" });
  });
  if (reference) {
    g.strokeStyle = theme.soft;
    g.setLineDash([6, 4]);
    g.lineWidth = 1.5;
    g.beginPath();
    g.moveTo(X(reference.x), 0);
    g.lineTo(X(reference.x), gap * rows.length);
    g.stroke();
    g.setLineDash([]);
  }
  if (xName) write(g, xName, left, h - 4, { colour: theme.faint });
  return (px, py) => {
    const r = rows[Math.floor(py / gap)];
    if (r) return { x: X(r.value), y: py, lines: [r.name, [r.colour || theme.series[0], "", words(r.value)], ...(r.low !== undefined ? [`95% range ${words(r.low)} to ${words(r.high)}`] : []), ...(r.note ? [r.note] : [])] };
  };
}

/** A table of coloured cells. cells[row][column] is a number or null; `paint` turns it into a colour. */
export function grid(g, w, h, theme, { rows, columns, cells, paint, words = number, rowName, columnName, note }) {
  g.font = SMALL;
  const left = Math.min(w * 0.4, Math.max(...rows.map((r) => g.measureText(r).width)) + 14), top = columnName ? 34 : 20, foot = 4;
  const cw = (w - left - 4) / columns.length, ch = Math.min(40, (h - top - foot) / rows.length);
  columns.forEach((c, k) => write(g, c, left + cw * (k + 0.5), top - 7, { colour: theme.soft, align: "center", most: cw - 2 }));
  if (columnName) write(g, columnName, left, 11, { colour: theme.faint });
  if (rowName) write(g, rowName, 0, top - 7, { colour: theme.faint });
  rows.forEach((r, j) => {
    write(g, r, left - 10, top + ch * (j + 0.5), { colour: theme.ink, align: "right", base: "middle", most: left - 10 });
    columns.forEach((_, k) => {
      const v = cells[j][k];
      const c = v === null || !Number.isFinite(v) ? null : paint(v);
      g.fillStyle = c ? css(c) : theme.wash;
      g.beginPath();
      g.roundRect(left + cw * k + 1, top + ch * j + 1, cw - 2, ch - 2, 3);
      g.fill();
      if (c && cw > 34 && ch > 15) write(g, words(v), left + cw * (k + 0.5), top + ch * (j + 0.5), { colour: c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11 > 140 ? "#14242b" : "#ffffff", align: "center", base: "middle" });
    });
  });
  return (px, py) => {
    const j = Math.floor((py - top) / ch), k = Math.floor((px - left) / cw);
    if (rows[j] !== undefined && columns[k] !== undefined && px >= left) return { x: px, y: py, lines: [`${rows[j]}, ${columns[k]}`, cells[j][k] === null ? "no data" : words(cells[j][k]), ...(note ? [note(j, k)] : [])] };
  };
}

/** A light to dark key with its two ends named. */
export function key(g, x, y, w, ramp, low, high, theme) {
  const shade = g.createLinearGradient(x, 0, x + w, 0);
  for (let k = 0; k <= 10; k++) shade.addColorStop(k / 10, css(ramp(k / 10)));
  g.fillStyle = shade;
  g.beginPath();
  g.roundRect(x, y, w, 8, 4);
  g.fill();
  write(g, low, x, y + 21, { colour: theme.soft });
  write(g, high, x + w, y + 21, { colour: theme.soft, align: "right" });
}

/** Turns points in a cube from -1 to 1 for the eye. `turn` is [around, tilt]. */
export function eye(w, h, [around, tilt], grow = 1) {
  const s = Math.min(w * 0.36, h * 0.33) * grow, ca = Math.cos(around), sa = Math.sin(around), ct = Math.cos(tilt), st = Math.sin(tilt);
  return ([x, y, z]) => {
    const a = x * ca - y * sa, b = x * sa + y * ca, far = b * ct - z * st, k = 1 / (1 + far * 0.13);
    return [w / 2 + a * s * k, h / 2 - (z * ct + b * st) * s * k, far];
  };
}

function cage(g, w, h, theme, at, names) {
  // The three walls furthest from the eye, and the three names.
  g.strokeStyle = theme.line;
  g.lineWidth = 1;
  for (const axis of [0, 1, 2]) {
    const middle = (side) => at([0, 0, 0].map((_, k) => (k === axis ? side : 0)))[2], side = middle(1) > middle(-1) ? 1 : -1, [p, q] = [0, 1, 2].filter((k) => k !== axis);
    g.beginPath();
    for (const v of [-1, -0.5, 0, 0.5, 1])
      for (const [run, still] of [[p, q], [q, p]]) {
        const a = [0, 0, 0], b = [0, 0, 0];
        a[axis] = b[axis] = side;
        a[run] = -1;
        b[run] = 1;
        a[still] = b[still] = v;
        const [ax, ay] = at(a), [bx, by] = at(b);
        g.moveTo(ax, ay);
        g.lineTo(bx, by);
      }
    g.stroke();
  }
  names.forEach((name, axis) => {
    // On the edge that lies nearest to the bottom of the picture.
    const others = [0, 1, 2].filter((k) => k !== axis);
    let best = null;
    for (const a of [-1, 1])
      for (const b of [-1, 1]) {
        const p = [0, 0, 0];
        p[others[0]] = a * 1.14;
        p[others[1]] = b * 1.14;
        const spot = at(p), score = axis === 2 ? -spot[0] : spot[1];
        if (!best || score > best[1]) best = [spot, score];
      }
    g.font = BOLD;
    const half = g.measureText(name).width / 2 + 4;
    write(g, name, clamp(best[0][0], half, w - half), clamp(best[0][1], 10, h - 8), { colour: theme.soft, align: "center", base: "middle", font: BOLD });
  });
}

/** Points in a space that can be turned. points: [{ at: [x, y, z] from -1 to 1, colour, size, lines }]. */
export function cloud(g, w, h, theme, { points, names, turn, grow }) {
  const at = eye(w, h, turn, grow);
  cage(g, w, h, theme, at, names);
  const seen = points.map((p) => ({ p, s: at(p.at) })).sort((a, b) => b.s[2] - a.s[2]);
  for (const { p, s } of seen) {
    const r = (p.size || 4) * (1 - s[2] * 0.14);
    g.fillStyle = theme.surface;
    g.beginPath();
    g.arc(s[0], s[1], r + 1.2, 0, 7);
    g.fill();
    g.fillStyle = css(mix(rgb(p.colour), rgb(theme.surface), clamp(0.12 + s[2] * 0.2, 0, 0.5)));
    g.beginPath();
    g.arc(s[0], s[1], r, 0, 7);
    g.fill();
  }
  return (px, py) => {
    const near = seen.filter(({ s }) => (s[0] - px) ** 2 + (s[1] - py) ** 2 < 196).pop();
    if (near) return { x: near.s[0], y: near.s[1], lines: near.p.lines || [], pick: near.p.pick };
  };
}

/** A surface that can be turned: z[row][column] in -1 to 1 or null, coloured by `paint(value)`. */
export function surface(g, w, h, theme, { z, values, names, turn, paint, note, grow }) {
  const at = eye(w, h, turn, grow), n = z.length, m = z[0].length;
  cage(g, w, h, theme, at, names);
  const faces = [];
  for (let j = 0; j + 1 < n; j++)
    for (let k = 0; k + 1 < m; k++) {
      const corners = [[j, k], [j, k + 1], [j + 1, k + 1], [j + 1, k]];
      if (corners.some(([a, b]) => z[a][b] === null)) continue;
      const points = corners.map(([a, b]) => at([(b / (m - 1)) * 2 - 1, (a / (n - 1)) * 2 - 1, z[a][b]]));
      faces.push({ points, far: points.reduce((s, p) => s + p[2], 0) / 4, v: corners.reduce((s, [a, b]) => s + values[a][b], 0) / 4, j, k });
    }
  faces.sort((a, b) => b.far - a.far);
  for (const f of faces) {
    path(g, f.points);
    g.closePath();
    g.fillStyle = css(paint(f.v));
    g.fill();
    g.strokeStyle = css(rgb(theme.surface), 0.55);
    g.lineWidth = 1;
    g.stroke();
  }
  return (px, py) => {
    const near = faces.filter((f) => {
      const cx = f.points.reduce((s, p) => s + p[0], 0) / 4, cy = f.points.reduce((s, p) => s + p[1], 0) / 4;
      return (cx - px) ** 2 + (cy - py) ** 2 < 260;
    }).pop();
    if (near) return { x: px, y: py, lines: note(near.j, near.k, near.v) };
  };
}

/** Dots of a few kinds on two axes. */
export function dots(g, w, h, theme, { points, x, y, xName, yName, line }) {
  const f = frame(g, w, h, theme, { x: x || extent(points.map((p) => p.x)), y: y || extent(points.map((p) => p.y)), xName, yName });
  if (line) {
    path(g, line.map(([a, b]) => [f.X(a), f.Y(b)]));
    g.strokeStyle = theme.soft;
    g.lineWidth = 1.5;
    g.setLineDash([6, 4]);
    g.stroke();
    g.setLineDash([]);
  }
  for (const p of points) {
    g.fillStyle = css(rgb(p.colour || theme.series[0]), p.alpha ?? 0.7);
    g.beginPath();
    g.arc(f.X(p.x), f.Y(p.y), p.size || 3.5, 0, 7);
    g.fill();
  }
  return (px, py) => {
    const near = points.find((p) => (f.X(p.x) - px) ** 2 + (f.Y(p.y) - py) ** 2 < 100);
    if (near) return { x: f.X(near.x), y: f.Y(near.y), lines: near.lines || [`${number(near.x)}, ${number(near.y)}`] };
  };
}

/** A value from 0 to 1 on the theme's one-hue ramp. */
export const shade = (theme) => (t) => along(theme.ramp, t);
