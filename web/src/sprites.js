// Everything that lives, drawn from simple shapes. Each picture is painted once per size and kept.

import { css, mix, rgb } from "./theme.js";
import { dot } from "./island.js";
import { PLANT_COLORS } from "./names.js";

const kept = new Map();
/** How canvases are made; tests outside a browser put their own here. */
export const maker = { canvas: (w, h) => Object.assign(document.createElement("canvas"), { width: w, height: h }) };

function keep(key, w, h, paint) {
  let c = kept.get(key);
  if (!c) {
    if (kept.size > 1200) kept.clear();
    c = maker.canvas(Math.max(1, Math.ceil(w)), Math.max(1, Math.ceil(h)));
    paint(c.getContext("2d"));
    kept.set(key, c);
  }
  return c;
}

function oval(g, x, y, rx, ry, colour) {
  g.fillStyle = colour;
  g.beginPath();
  g.ellipse(x, y, rx, ry, 0, 0, 7);
  g.fill();
}

const steps = (v, n) => Math.round(v * n) / n;

/**
 * A forager with its feet at (x, y). `s` is its height in pixels, `facing` 0 to 8 as in the actions,
 * `stride` a phase from 0 to 1 while it walks, `swims` hides all but the head.
 */
export function forager(g, x, y, s, colour, { facing = 0, stride = -1, swims = false, asleep = false } = {}) {
  s = Math.max(4, Math.round(s));
  const frame = stride < 0 ? -1 : (stride * 6) | 0, w = s * 0.8, pad = 2;
  const pic = keep(`f${s}|${colour}|${facing}|${frame}|${swims}|${asleep}`, w + 2 * pad, s + 2 * pad, (c) => {
    c.translate(pad, pad);
    const base = rgb(colour), dark = css(mix(base, [14, 16, 44], 0.42)), light = css(mix(base, [255, 255, 255], 0.4));
    const phase = (Math.max(0, frame) / 6) * 2 * Math.PI, walking = frame >= 0;
    const angle = facing ? ((facing - 1) * Math.PI) / 4 : Math.PI / 4;
    const look = [Math.cos(angle) - Math.sin(angle), (Math.cos(angle) + Math.sin(angle)) / 2];
    const bob = walking ? Math.abs(Math.sin(phase)) * s * 0.045 : 0;
    if (swims) {
      c.beginPath();
      c.rect(0, 0, w, s * 0.98);
      c.clip();
      c.translate(0, s * 0.42);
    } else if (s > 9)
      for (const side of [-1, 1]) {
        const p = phase + (side > 0 ? 0 : Math.PI), step = walking ? Math.sin(p) * w * 0.1 : 0, lift = walking ? Math.max(0, Math.cos(p)) * s * 0.05 : 0;
        oval(c, w / 2 + side * w * 0.17 + step * look[0], s * 0.95 - lift, w * 0.13, s * 0.05, dark);
      }
    const body = (grow, fill) => {
      c.fillStyle = fill;
      c.beginPath();
      c.roundRect(w * 0.13 - grow, s * 0.14 - bob - grow, w * 0.74 + 2 * grow, s * 0.77 + 2 * grow, w * 0.36 + grow);
      c.fill();
    };
    if (s > 7) body(Math.max(0.6, s * 0.022), dark);
    body(0, colour);
    if (s > 12) {
      c.save();
      c.beginPath();
      c.roundRect(w * 0.13, s * 0.14 - bob, w * 0.74, s * 0.77, w * 0.36);
      c.clip();
      const shade = c.createLinearGradient(w * 0.2, s * 0.2, w * 0.95, s * 0.95);
      shade.addColorStop(0.35, css(mix(base, [14, 16, 60], 0.0), 0));
      shade.addColorStop(1, css(mix(base, [14, 16, 60], 0.55), 0.9));
      c.fillStyle = shade;
      c.fillRect(0, 0, w, s);
      c.restore();
      oval(c, w * 0.33, s * 0.27 - bob, w * 0.1, s * 0.065, light);
      const tip = [w / 2 + look[0] * w * 0.1, s * 0.05 - bob * 0.6];
      c.strokeStyle = dark;
      c.lineWidth = Math.max(1, s * 0.03);
      c.beginPath();
      c.moveTo(w / 2, s * 0.17 - bob);
      c.lineTo(...tip);
      c.stroke();
      dot(c, ...tip, s * 0.035, light);
    }
    if (look[1] > -0.4 && s > 8) {
      const ex = w / 2 + look[0] * w * 0.17, ey = s * 0.41 - bob + look[1] * s * 0.05, gap = w * 0.14 * (1 - 0.25 * Math.abs(look[0]));
      for (const side of [-1, 1]) {
        if (asleep) {
          c.strokeStyle = dark;
          c.lineWidth = Math.max(1, s * 0.028);
          c.beginPath();
          c.arc(ex + side * gap, ey, w * 0.08, 0.2, Math.PI - 0.2);
          c.stroke();
          continue;
        }
        oval(c, ex + side * gap, ey, w * 0.1, s * 0.085, "#fff");
        dot(c, ex + side * gap + look[0] * w * 0.035, ey + look[1] * s * 0.03, w * 0.06, "#14162c");
        if (s > 18) dot(c, ex + side * gap + look[0] * w * 0.035 - w * 0.02, ey - s * 0.02, w * 0.02, "#fff");
      }
    }
    if (swims) {
      c.strokeStyle = "rgba(225,248,252,0.9)";
      c.lineWidth = Math.max(1, s * 0.035);
      c.beginPath();
      c.ellipse(w / 2, s * 0.5, w * 0.42, s * 0.07, 0, 0, 7);
      c.stroke();
    }
  });
  if (!swims && s > 6) oval(g, x, y - s * 0.02, s * 0.3, s * 0.12, "rgba(12,28,44,0.25)");
  g.drawImage(pic, x - w / 2 - pad, y - s - pad);
}

/** Lifts a forager off a busy ground when it is seen from afar. */
export function halo(g, x, y, s) {
  g.fillStyle = "rgba(255,255,255,0.85)";
  g.beginPath();
  g.roundRect(x - s * 0.37, y - s * 0.92, s * 0.74, s * 0.94, s * 0.36);
  g.fill();
}

/** A plant seen from afar. */
export function speck(g, look, x, y, r) {
  g.fillStyle = css(mix(rgb(PLANT_COLORS[look]), [70, 120, 80], 0.45), 0.8);
  g.beginPath();
  g.ellipse(x, y - r, r, r * 0.9, 0, 0, 7);
  g.fill();
}

/** One of the eight looks of plant, rooted at (x, y). `size` is that of a tile, `full` from 0 to 1. */
export function plant(g, look, x, y, size, full) {
  const s = Math.max(3, Math.round(size * (0.34 + 0.4 * steps(full, 5)))), colour = PLANT_COLORS[look];
  const pic = keep(`p${look}|${s}|${full <= 0}`, s * 1.2, s * 1.3, (c) => {
    c.translate(s * 0.6, s * 1.15);
    oval(c, 0, 0, s * 0.42, s * 0.14, "rgba(12,40,36,0.25)");
    const base = rgb(colour), dark = css(mix(base, [20, 10, 40], 0.4)), light = css(mix(base, [255, 255, 255], 0.55));
    const green = "#3a8455", deep = "#205c46", pale = "#76b765";
    if (full <= 0) {
      for (const k of [-1, 0, 1]) oval(c, k * s * 0.14, -s * 0.06, s * 0.08, s * 0.05, "#7d8a55");
      return;
    }
    const berry = (px, py, r) => {
      dot(c, px * s, py * s, r * s * 1.25, dark);
      dot(c, px * s, py * s, r * s, colour);
      if (s > 12) dot(c, (px - r * 0.3) * s, (py - r * 0.35) * s, r * s * 0.32, light);
    };
    const bush = () => {
      for (const [px, py, r] of [[-0.22, -0.24, 0.24], [0.22, -0.24, 0.24], [0, -0.46, 0.28]]) dot(c, px * s, py * s, (r + 0.025) * s, deep);
      for (const [px, py, r] of [[-0.22, -0.24, 0.24], [0.22, -0.24, 0.24], [0, -0.46, 0.28]]) dot(c, px * s, py * s, r * s, green);
      dot(c, -0.09 * s, -0.57 * s, 0.11 * s, pale);
    };
    const stem = (px, top, bend = 0) => {
      c.strokeStyle = green;
      c.lineWidth = Math.max(1, s * 0.06);
      c.beginPath();
      c.moveTo(px * 0.4 * s, 0);
      c.quadraticCurveTo(px * 0.6 * s, top * 0.6 * s, (px + bend) * s, top * s);
      c.stroke();
    };
    if (look === 0) {
      bush();
      for (const [px, py] of [[-0.25, -0.28], [0.02, -0.6], [0.24, -0.3], [0, -0.3], [-0.13, -0.46]]) berry(px, py, 0.075);
    } else if (look === 1) {
      for (const [px, top] of [[-0.24, -0.62], [0.22, -0.56], [0, -0.85]]) {
        stem(px, top);
        c.fillStyle = dark;
        c.beginPath();
        c.moveTo((px - 0.17) * s, (top + 0.2) * s);
        c.quadraticCurveTo(px * s, (top - 0.24) * s, (px + 0.17) * s, (top + 0.2) * s);
        c.fill();
        c.fillStyle = colour;
        c.beginPath();
        c.moveTo((px - 0.14) * s, (top + 0.16) * s);
        c.quadraticCurveTo(px * s, (top - 0.2) * s, (px + 0.12) * s, (top + 0.16) * s);
        c.fill();
      }
    } else if (look === 2) {
      stem(0, -0.4);
      for (let k = 0; k < 4; k++) {
        const w = (0.3 - 0.06 * k) * s, py = -(0.14 + 0.2 * k) * s;
        c.fillStyle = k % 2 ? colour : css(mix(base, [120, 60, 0], 0.25));
        c.beginPath();
        c.moveTo(-w, py);
        c.lineTo(0, py - 0.32 * s);
        c.lineTo(w, py);
        c.fill();
      }
    } else if (look === 3) {
      for (const [px, top, r] of [[-0.22, -0.36, 0.2], [0.13, -0.6, 0.3]]) {
        c.fillStyle = "#efe6d6";
        c.fillRect((px - 0.05) * s, top * s, 0.1 * s, -top * s);
        c.fillStyle = dark;
        c.beginPath();
        c.ellipse(px * s, (top + 0.03) * s, r * s * 1.08, r * s * 0.95, 0, Math.PI, 0);
        c.fill();
        c.fillStyle = colour;
        c.beginPath();
        c.ellipse(px * s, top * s, r * s, r * s * 0.85, 0, Math.PI, 0);
        c.fill();
        dot(c, (px - r * 0.35) * s, (top - r * 0.4) * s, r * s * 0.16, light);
        dot(c, (px + r * 0.35) * s, (top - r * 0.3) * s, r * s * 0.12, light);
      }
    } else if (look === 4) {
      for (const a of [-1.15, -0.65, -0.2, 0.25, 0.7, 1.2]) {
        c.strokeStyle = Math.abs(a) > 0.6 ? css(mix(base, [10, 60, 30], 0.4)) : colour;
        c.lineWidth = Math.max(1, s * 0.1);
        c.lineCap = "round";
        c.beginPath();
        c.moveTo(0, 0);
        c.quadraticCurveTo(Math.sin(a) * s * 0.3, -s * 0.55, Math.sin(a) * s * 0.52, -s * (0.35 + 0.45 * Math.cos(a)));
        c.stroke();
      }
    } else if (look === 5) {
      stem(0, -0.3);
      for (const a of [-1.2, -0.72, -0.24, 0.24, 0.72, 1.2]) {
        c.fillStyle = Math.abs(a) > 1 ? dark : colour;
        c.beginPath();
        c.moveTo(0, -0.12 * s);
        c.lineTo(Math.sin(a - 0.22) * s * 0.62, -0.12 * s - Math.cos(a - 0.22) * s * 0.7);
        c.lineTo(Math.sin(a + 0.22) * s * 0.62, -0.12 * s - Math.cos(a + 0.22) * s * 0.7);
        c.fill();
      }
      dot(c, 0, -0.2 * s, 0.1 * s, light);
    } else if (look === 6) {
      for (const [px, top] of [[-0.26, -0.5], [0.24, -0.62], [-0.02, -0.82]]) {
        stem(px, top);
        dot(c, px * s, top * s, 0.17 * s, "#aebccb");
        dot(c, px * s, (top - 0.015) * s, 0.145 * s, colour);
        dot(c, px * s, top * s, 0.055 * s, "#f3b93c");
      }
    } else {
      for (const [px, top] of [[-0.24, -0.5], [0.24, -0.46], [0, -0.78]]) {
        stem(px, top);
        oval(c, px * s, top * s, 0.13 * s, 0.2 * s, dark);
        oval(c, px * s, (top - 0.01) * s, 0.1 * s, 0.17 * s, colour);
        oval(c, (px - 0.03) * s, (top - 0.07) * s, 0.03 * s, 0.06 * s, light);
      }
    }
  });
  g.drawImage(pic, x - s * 0.6, y - s * 1.15);
}

const HIDES = [["#5a4632", "#e0b56a"], ["#59606e", "#c7ccd4"], ["#b98149", "#f3e0c0"], ["#4c3a35", "#8f7468"]];

/** An animal with its feet at (x, y): 0 stalker, 1 chaser, 2 grazer, 3 boar. */
export function animal(g, kind, x, y, size, { left = false, lying = false, stride = 0 } = {}) {
  const s = Math.max(5, Math.round(size * [0.8, 0.72, 0.74, 0.66][kind])), frame = lying ? -1 : (stride * 4) | 0;
  const pic = keep(`a${kind}|${s}|${left}|${frame}`, s * 1.5, s * 1.25, (c) => {
    c.translate(s * 0.75, s * 1.12);
    if (left) c.scale(-1, 1);
    const [hide, pale] = HIDES[kind], dark = css(mix(rgb(hide), [10, 10, 30], 0.35)), low = lying ? 0.22 : 0;
    oval(c, 0, 0, s * 0.5, s * 0.11, "rgba(12,28,44,0.25)");
    const leg = (px, k) => {
      const swing = frame < 0 ? 0 : Math.sin(((frame + 2 * k) / 4) * 2 * Math.PI) * 0.07;
      c.strokeStyle = k ? hide : dark;
      c.lineWidth = Math.max(1, s * (kind === 2 ? 0.06 : 0.09));
      c.lineCap = "round";
      c.beginPath();
      c.moveTo(px * s, -0.34 * s);
      c.lineTo((px + swing) * s, -0.03 * s);
      c.stroke();
    };
    if (!lying) [[-0.26, 0], [0.28, 0], [-0.18, 1], [0.2, 1]].forEach(([px, k]) => leg(px, k));
    const y0 = (-0.45 + low) * s;
    if (kind === 0 || kind === 1) {
      c.strokeStyle = hide;
      c.lineWidth = Math.max(1, s * (kind ? 0.11 : 0.06));
      c.beginPath();
      c.moveTo(-0.34 * s, y0);
      c.quadraticCurveTo(-0.6 * s, y0 - 0.02 * s, -0.62 * s, y0 + (kind ? 0.16 : -0.2) * s);
      c.stroke();
    }
    oval(c, 0, y0, s * 0.42, s * (kind === 3 ? 0.27 : 0.19), dark);
    oval(c, 0, y0 - 0.015 * s, s * 0.4, s * (kind === 3 ? 0.245 : 0.165), hide);
    if (kind === 0) for (const px of [-0.24, -0.08, 0.08, 0.2]) dot(c, px * s, y0 - 0.06 * s, 0.035 * s, pale);
    if (kind === 1) oval(c, -0.02 * s, y0 + 0.07 * s, s * 0.28, s * 0.06, pale);
    if (kind === 2) oval(c, -0.36 * s, y0 - 0.02 * s, s * 0.06, s * 0.09, pale);
    if (kind === 3) for (let k = 0; k < 6; k++) c.fillRect((-0.25 + 0.09 * k) * s, y0 - 0.29 * s, 0.035 * s, 0.1 * s);
    const hx = (kind === 2 ? 0.46 : 0.42) * s, hy = y0 - (kind === 2 ? 0.27 : kind === 3 ? 0.0 : 0.11) * s;
    if (kind === 2) {
      c.strokeStyle = hide;
      c.lineWidth = s * 0.12;
      c.beginPath();
      c.moveTo(0.3 * s, y0 - 0.02 * s);
      c.lineTo(hx - 0.02 * s, hy);
      c.stroke();
      c.strokeStyle = "#6b4a2b";
      c.lineWidth = Math.max(1, s * 0.035);
      for (const k of [-0.05, 0.05]) {
        c.beginPath();
        c.moveTo(hx + k * s, hy - 0.08 * s);
        c.lineTo(hx + 1.6 * k * s, hy - 0.26 * s);
        c.stroke();
      }
    } else for (const k of [-0.08, 0.06]) {
      c.fillStyle = dark;
      c.beginPath();
      c.moveTo(hx + (k - 0.05) * s, hy - 0.08 * s);
      c.lineTo(hx + k * s, hy - 0.23 * s);
      c.lineTo(hx + (k + 0.05) * s, hy - 0.08 * s);
      c.fill();
    }
    oval(c, hx, hy, s * (kind === 3 ? 0.17 : 0.13), s * (kind === 3 ? 0.14 : 0.115), hide);
    oval(c, hx + s * 0.12, hy + s * 0.035, s * 0.08, s * 0.055, kind === 3 ? "#c79a8a" : pale);
    dot(c, hx + s * 0.04, hy - s * 0.03, Math.max(0.8, s * 0.028), lying ? dark : kind < 2 ? "#ffd84a" : "#1b1b2a");
    if (kind === 3) {
      c.strokeStyle = "#fff6e0";
      c.lineWidth = Math.max(1, s * 0.03);
      c.beginPath();
      c.moveTo(hx + 0.12 * s, hy + 0.07 * s);
      c.lineTo(hx + 0.17 * s, hy - 0.03 * s);
      c.stroke();
    }
  });
  g.drawImage(pic, x - s * 0.75, y - s * 1.12);
}

export function meat(g, x, y, size) {
  const s = size * 0.2;
  oval(g, x, y, s * 1.1, s * 0.5, "rgba(12,28,44,0.2)");
  oval(g, x, y - s * 0.3, s, s * 0.6, "#b8434a");
  oval(g, x - s * 0.2, y - s * 0.42, s * 0.5, s * 0.25, "#f0b2ad");
}

export function flame(g, x, y, size, beat) {
  for (const [r, colour] of [[1, "#ff6b2c"], [0.68, "#ffb02e"], [0.36, "#fff2b0"]]) {
    const s = size * 0.42 * r * (0.88 + 0.12 * Math.sin(beat * 9 + r * 5 + x));
    g.fillStyle = colour;
    g.beginPath();
    g.moveTo(x - s * 0.55, y - s * 0.2);
    g.quadraticCurveTo(x - s * 0.6, y - s * 0.9, x + Math.sin(beat * 6 + x) * s * 0.18, y - s * 1.7);
    g.quadraticCurveTo(x + s * 0.65, y - s * 0.9, x + s * 0.55, y - s * 0.2);
    g.quadraticCurveTo(x, y + s * 0.18, x - s * 0.55, y - s * 0.2);
    g.fill();
  }
}

export function hut(g, x, y, size, done) {
  const s = size * 0.8;
  oval(g, x, y, s * 0.55, s * 0.2, "rgba(12,28,44,0.25)");
  g.fillStyle = "#8a6440";
  g.beginPath();
  g.moveTo(x - s * 0.5, y);
  g.lineTo(x, y - s * (0.25 + 0.6 * done));
  g.lineTo(x + s * 0.5, y);
  g.fill();
  g.fillStyle = "#c49a62";
  g.beginPath();
  g.moveTo(x - s * 0.5, y);
  g.lineTo(x, y - s * (0.25 + 0.6 * done));
  g.lineTo(x + s * 0.08, y);
  g.fill();
  g.fillStyle = "#3a2a22";
  g.beginPath();
  g.moveTo(x - s * 0.24, y);
  g.lineTo(x - s * 0.1, y - s * 0.34);
  g.lineTo(x - s * 0.01, y);
  g.fill();
}
