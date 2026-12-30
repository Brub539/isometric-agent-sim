// Many islands at once, each a small picture from straight above: the land, snow in winter, and a dot for
// everyone alive, white when full and red when starving.

import { FRESH, SEA, YEAR } from "./names.js";
import { css, mix, rgb } from "./theme.js";
import { COLOURS } from "./ground.js";

const WATER = rgb("#5aa9c4");
const OCEAN = "#4d94b3";
const WHITE = [250, 252, 253];
const FED = rgb("#ffffff");
const STARVING = rgb("#e0332a");
const WINTER = [0.68, 0.98]; // of a year: when snow lies
const GONE = 1400; // milliseconds for which an island is shown that has just ended

/** Numbers that an engine tells of an island: see `at_a_glance` in src/web.rs. */
export function readGlance(list, at = 0) {
  const [size, tick, alive, swing] = list.subarray(at, at + 4);
  const people = list.subarray(at + 4, at + 4 + alive * 3);
  return { size, tick, alive, swing, people, end: at + 4 + alive * 3 };
}

/** The land as a picture with a pixel for each tile. */
export function picture(ground) {
  const size = Math.sqrt(ground.length);
  const canvas = Object.assign(document.createElement("canvas"), { width: size, height: size });
  const g = canvas.getContext("2d");
  const image = g.createImageData(size, size);
  ground.forEach((kind, t) => {
    const colour = kind <= FRESH ? WATER : rgb(COLOURS[kind]);
    image.data.set([...colour, kind === SEA ? 0 : 255], t * 4);
  });
  g.putImageData(image, 0, 0);
  return canvas;
}

const winters = new WeakMap();
/** The same land under snow. */
function winter(land) {
  if (winters.has(land)) return winters.get(land);
  const canvas = Object.assign(document.createElement("canvas"), { width: land.width, height: land.height });
  const g = canvas.getContext("2d");
  g.drawImage(land, 0, 0);
  g.globalCompositeOperation = "source-atop";
  g.fillStyle = css(WHITE, 0.7);
  g.fillRect(0, 0, land.width, land.height);
  winters.set(land, canvas);
  return canvas;
}

/** One island in a square of the canvas. `dim`: from 0 to 1, how much of it has faded. */
export function drawSmall(g, x, y, wide, { land, glance, dim = 0 }) {
  if (!land || !glance) return;
  const scale = wide / glance.size;
  const time = (glance.tick % YEAR) / YEAR;
  const snow = time > WINTER[0] && time < WINTER[1];
  g.save();
  g.translate(x, y);
  g.beginPath();
  g.roundRect(0, 0, wide, wide, wide * 0.12);
  g.clip();
  g.fillStyle = OCEAN;
  g.fillRect(0, 0, wide, wide);
  g.imageSmoothingEnabled = false;
  g.drawImage(snow ? winter(land) : land, 0, 0, wide, wide);
  const radius = Math.max(1.4, scale * 0.8);
  g.strokeStyle = "rgb(20 36 43 / 0.75)";
  g.lineWidth = 0.7;
  for (let k = 0; k < glance.people.length; k += 3) {
    const [px, py, full] = glance.people.subarray(k, k + 3);
    g.fillStyle = css(mix(STARVING, FED, Math.min(1, full * 1.6)));
    g.beginPath();
    g.arc(px * scale, py * scale, radius, 0, 7);
    g.fill();
    g.stroke();
  }
  if (dim) {
    g.fillStyle = `rgb(20 36 43 / ${0.6 * dim})`;
    g.fillRect(0, 0, wide, wide);
  }
  g.restore();
}

/** All islands of all teachers. Each keeps its place until it ends and another takes it. */
export class Islands {
  constructor(askGround) {
    Object.assign(this, { askGround, cells: new Map(), coming: null });
  }

  /** Others will come. The old ones stay in view until all of theirs can be drawn. */
  renew() {
    this.coming = new Map();
  }

  /** `list`: what teacher k of so many told of all its islands. */
  hear(k, list, teachers) {
    const cells = this.coming ?? this.cells;
    if (this.coming?.size && this.heard(teachers)) [this.cells, this.coming] = [cells, null];
    let [at, slot] = [0, 0];
    while (at < list.length) {
      const [number, landed, again, before] = list.subarray(at, at + 4);
      const glance = readGlance(list, at + 4);
      at = glance.end;
      const place = `${k} ${slot}`;
      const was = cells.get(place);
      if (was?.number === number) {
        was.glance = glance;
        slot++;
        continue;
      }
      const gone = was?.land && before >= 0 ? { land: was.land, glance: was.glance, left: before, since: performance.now() } : null;
      cells.set(place, { k, slot: slot++, number, landed, again, glance, gone, land: null });
      this.askGround(k, number);
    }
  }

  /** Whether each teacher has told of its new islands, and what all their land looks like. */
  heard(teachers) {
    const coming = [...this.coming.values()];
    return coming.every((cell) => cell.land) && new Set(coming.map((cell) => cell.k)).size === teachers;
  }

  ground(k, number, ground) {
    for (const cell of (this.coming ?? this.cells).values()) if (cell.k === k && cell.number === number) cell.land = picture(ground);
  }

  /** Fits as many squares as there are into the box. */
  layout(wide, high) {
    const n = Math.max(1, this.cells.size);
    const side = (across) => Math.min(wide / across, high / Math.ceil(n / across));
    // Full rows look calmer, even when the squares are a little smaller.
    const worth = (across) => side(across) * (n % across ? 0.8 : 1);
    let across = 1;
    for (let k = 2; k <= n; k++) if (worth(k) > worth(across)) across = k;
    const whole = Math.max(40, Math.floor(side(across)));
    return { across, side: whole, left: (wide - whole * across) / 2, high: whole * Math.ceil(n / across) };
  }

  draw(g, { across, side, left }, theme) {
    const label = 16;
    [...this.cells.values()].forEach((cell, n) => {
      const [x, y] = [left + (n % across) * side + 3, Math.floor(n / across) * side + 2];
      const box = side - label - 4;
      const inset = (side - 6 - box) / 2;
      const age = cell.gone ? (performance.now() - cell.gone.since) / GONE : 1;
      const shown = age < 1 ? { ...cell.gone, dim: cell.gone.left ? 0 : Math.min(1, age * 2) } : cell;
      drawSmall(g, x + inset, y, box, shown);
      const died = age < 1 && !cell.gone.left;
      const text = age < 1 ? (died ? "Died out" : `${cell.gone.left} made it`) : `${shown.glance.alive}`;
      g.font = `600 ${side < 80 ? 10 : 12}px Inter, system-ui, sans-serif`;
      g.fillStyle = died ? theme.series[7] : age < 1 ? theme.series[2] : theme.soft;
      g.textAlign = "center";
      g.fillText(text, x + side / 2 - 3, y + box + 12);
    });
  }

  /** The island under a point. */
  under(px, py, { across, side, left }) {
    if (this.coming) return null; // those in view are gone already
    const [column, row] = [Math.floor((px - left) / side), Math.floor(py / side)];
    if (column < 0 || column >= across) return null;
    return [...this.cells.values()][row * across + column] ?? null;
  }
}
