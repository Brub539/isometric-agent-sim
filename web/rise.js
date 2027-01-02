// What one sees while the page is still on its way: the sea at once, and the island that one is about to play on, which
// rises out of it block by block as the page comes in. It stands first in the page and needs nothing else of it.

/** The island in blocks of eight tiles by eight, row by row: a letter for its ground and a figure for its height. Made by rise.mjs. */
const BLOCKS =
  "s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0" +
  "s0s0s0s0s0d1s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0" +
  "s0s0s0s0s0s0s0s0s0s0a1a1a1t1a1a1a1d1d1s0s0s0s0s0s0s0s0s0s0d1s0s0s0s0s0s0s0s0s0s0s0s0a1a2a1t1a2a2a2a3d3d1s0s0s0s0s0s0s0s0s0d1s0s0" +
  "s0s0s0s0s0s0s0s0s0a2t3f1a1t1t1a2a3r4d3d1s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0a1w5w5t2t2a2f2f2f2t2t2d1d1d1s0s0s0s0d0s0s0s0s0s0" +
  "s0s0s0s0s0s0a1a1t1a3a3a2f2f2f2f2f2f2a2a2t1a2d1d1t1d1d1d1s0s0s0s0s0s0s0s0a0a1a2a2a2a2a2a2f2f2f2f2f2f2a2a2a2a2a2d1d1d1t1s0s0s0s0s0" +
  "s0s0s0a0a1a2a2a3a3a3a2t2f2f2f2f2f2f2f2a2a3a3r4d2a2d2d1t1s0s0s0s0s0s0s0a1a1a2a2a3a3a3a2f2f2f2f2f2f2f2f2a3a3r4w5r4a3d2d2d1d0s0s0s0" +
  "s0s0s0a1a1a2a2a2a2a3a2t2f2a2f2f2f2t2a2a3a2r4r4w5r4d2d2d1d1s0s0s0s0s0a0a1a1a1f1f1f1a3a3t2t2a2a2t2t2f2f2t2t2a3r4w5r4d3d2d1d1s0s0s0" +
  "s0s0s0a1f1f1f1f1f1a2a3f2t2a2a2a2f2f2f2t2a2a3w5w5r4d2t1d1s0s0s0s0s0s0s0f1f1f1f1f1f1f1a2f1f1f1a2f2f2f2f2f2a2a3r4r4t3d2t1t1s0s0s0s0" +
  "s0s0s0a1f1f1f1f1f1f1f1f1f1f1f1f2f2t2t2t2t2a2a3a3t2d2f1t1s0s0s0s0s0s0a1a2f1f1f1f1f1f2t2f1t2a2a2a2t2f2f2f2t2a2a2a2t2f1f1d1d1s0s0s0" +
  "s0s0a1a2t2f1f1f1f1t2a2f1a2a2a2a2a2a2a2a3t2a2a2a2f1f1d1d1d1s0s0s0s0s0a1a1a2a2f2f1f1f2f2a2a2a2a2a2a2a2a2a2a2a2a2a2t1t1d1d1d1s0s0s0" +
  "s0s0a0a1a1a1a2a1t2a2f2t2a2a2f1f1f2a2f1f1a2a2a2a2a2a2a2d2d1s0s0s0s0s0s0a0a0a1a1a1f1a1a2t2t2a2a2f2f2f1f1f2a3a2t2a2a2a2a2a2d1s0s0s0" +
  "s0s0s0s0s0s0a0a1t1t1a1a2f1a2a2t2a2f1f1f1t2t1t2a2a3t2a2a2d2d1s0s0s0s0s0s0s0s0s0t0a1a1a1a2f2a1a2f1m1m1m1f1f1a2a2a2a2a2a1a1d1d1s0s0" +
  "s0s0s0s0s0s0s0s0a1a1a1a2a2a2a2a2a2f1m1f2f1a2a2a2a1a1a1a0s0s0s0s0s0s0s0s0s0s0s0s0s0a1a1a1a1a1a1a1a1t1f1f1a2a2d1a1a0s0s0s0s0s0s0s0" +
  "s0s0s0s0s0s0s0s0s0s1a1a1s0s0a0a0a1f1f1d1d1d1s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0t1t1s0d0s0s0s0s0s0s0s0d0d0s0s0" +
  "s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0d0d1s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0" +
  "s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0s0";
const RISES = 1400; // milliseconds that all of it takes at least

globalThis.Rise = class {
  constructor(canvas) {
    Object.assign(this, { canvas, share: 0, shown: 0 });
    const side = Math.sqrt(BLOCKS.length / 2);
    const land = [];
    for (let k = 0; k < side * side; k++) {
      const kind = "sfadtmrw".indexOf(BLOCKS[2 * k]);
      if (kind < 1) continue;
      const [a, b] = [k % side, Math.floor(k / side)];
      const far = Math.hypot(a - side / 2, b - side / 2) / (side / 2);
      land.push({ a: side - a, b: side - b, kind, high: parseInt(BLOCKS[2 * k + 1], 36), when: 0.72 * (0.75 * far + 0.25 * (((k * 7919) % 97) / 97)) });
    }
    // The ones behind first.
    this.land = land.sort((p, q) => p.a + p.b - q.a - q.b);
    this.side = side;
  }

  /** `share`: how much of the page is here. It never goes back, and never jumps. */
  draw(now, wide, high, scale = 1) {
    this.shown += Math.min(this.share - this.shown, (now - (this.last ?? now)) / RISES);
    this.last = now;
    const g = this.canvas.getContext("2d");
    g.setTransform(scale, 0, 0, scale, 0, 0);
    const sea = g.createLinearGradient(0, 0, 0, high);
    sea.addColorStop(0, "#1b6fa3");
    sea.addColorStop(0.5, "#0e76a8");
    sea.addColorStop(1, "#0b6a9c");
    g.fillStyle = sea;
    g.fillRect(0, 0, wide, high);
    const unit = Math.min(wide / this.side, high / this.side);
    const [x0, y0] = [wide / 2, high * 0.51 - this.side * unit * 0.5];
    const at = (a, b, up) => [x0 + (a - b) * unit * 0.72, y0 + (a + b) * unit * 0.5 - up * unit * 0.3];
    const quad = (colour, ...points) => {
      g.fillStyle = colour;
      g.beginPath();
      points.forEach(([x, y], k) => (k ? g.lineTo(x, y) : g.moveTo(x, y)));
      g.fill();
    };
    const risen = this.land.map((one) => {
      const t = Math.max(0, Math.min(1, (this.shown - one.when) / 0.28));
      return 1 - (1 - t) ** 3;
    });
    // Foam around whatever has come up.
    this.land.forEach(({ a, b }, k) => risen[k] > 0 && quad(`rgba(158, 222, 226, ${0.45 * risen[k]})`, at(a - 0.55, b - 0.55, 0), at(a + 1.55, b - 0.55, 0), at(a + 1.55, b + 1.55, 0), at(a - 0.55, b + 1.55, 0)));
    const TOPS = ["", "#55b4dc", "#ecd9a6", "#93c05c", "#7fb04f", "#86ab74", "#b0aba3", "#f4f6f8"];
    this.land.forEach(({ a, b, kind, high: up }, k) => {
      const r = risen[k];
      if (!r) return;
      const top = (up + 0.9) * r + 0.5 * Math.sin(Math.PI * r) * (1 - r);
      quad("#a98659", at(a, b + 1, top), at(a + 1, b + 1, top), at(a + 1, b + 1, -0.2), at(a, b + 1, -0.2));
      quad("#8f6f49", at(a + 1, b, top), at(a + 1, b + 1, top), at(a + 1, b + 1, -0.2), at(a + 1, b, -0.2));
      quad(TOPS[kind], at(a, b, top), at(a + 1.03, b, top), at(a + 1.03, b + 1.03, top), at(a, b + 1.03, top));
      if (kind !== 4) return;
      const grown = Math.max(0, 2 * r - 1);
      for (const [u, v, big] of [[0.3, 0.35, 0.34], [0.72, 0.6, 0.4]]) {
        const [x, y] = at(a + u, b + v, top);
        g.fillStyle = "#4f8f3f";
        g.beginPath();
        g.ellipse(x, y - unit * big * grown, unit * big * grown, unit * big * 1.15 * grown, 0, 0, 7);
        g.fill();
        g.fillStyle = "#6fae4d";
        g.beginPath();
        g.ellipse(x - unit * 0.07, y - unit * big * 1.25 * grown, unit * big * 0.7 * grown, unit * big * 0.72 * grown, 0, 0, 7);
        g.fill();
      }
    });
    return this.shown;
  }
};

// How much of what one needs to play is here, from 0 to 1. The page says so itself as it comes in: see build.py.
globalThis.rising = new Rise(document.getElementById("rise"));
globalThis.came = (share) => (rising.share = Math.max(rising.share, share));
/** A piece of a file that is packed into the page. */
globalThis.part = (name, text, share) => {
  ((globalThis.PACKED ??= {})[name] ??= []).push(text);
  came(share);
};
came(0.06);
requestAnimationFrame(function turn(now) {
  const { canvas } = rising;
  if (!canvas.isConnected || canvas.parentElement.classList.contains("gone")) return;
  const [wide, high, scale] = [canvas.clientWidth, canvas.clientHeight, Math.min(2, devicePixelRatio || 1)];
  const size = [Math.round(wide * scale), Math.round(high * scale)];
  if (canvas.width !== size[0] || canvas.height !== size[1]) [canvas.width, canvas.height] = size;
  rising.draw(now, wide, high, scale);
  canvas.parentElement.style.setProperty("--came", rising.shown.toFixed(3)); // the line of the mark runs around with it
  requestAnimationFrame(turn);
});
