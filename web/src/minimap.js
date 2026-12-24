// The small map that stays in sight beside every view: the whole island, everyone on it, a heatmap of the run, and the
// part that the large picture shows. A tap or a drag on it moves the large picture.

import { Island } from "./island.js";
import { SEA } from "./names.js";
import { heatOn } from "./questions.js";
import { maker } from "./sprites.js";

export class MiniMap {
  /** `island`: its Island. The canvas is `wide` pixels wide; how high it is follows from the island. */
  constructor(island, wide, scale) {
    const [l, t, r, b] = island.shores(1);
    this.island = island;
    this.size = (wide - 12) / (r - l);
    this.wide = wide;
    this.high = Math.ceil((b - t) * this.size + 12);
    this.scale = scale;
    this.ox = 6 - l * this.size;
    this.oy = 6 - t * this.size;
    this.ground = null;
  }

  /** Paints the land once for each heatmap. `heat`: { record, layer, from, to } or null for plain land. */
  paint(heat, theme) {
    const c = maker.canvas(Math.round(this.wide * this.scale), Math.round(this.high * this.scale)), g = c.getContext("2d");
    g.setTransform(this.scale, 0, 0, this.scale, this.ox * this.scale, this.oy * this.scale);
    const colour = heat && heatOn(heat.record, heat.layer, heat.from, heat.to, theme);
    // Trees would only be noise at this size, so grass stands in for them.
    this.island.backToFront((t) => this.island.kind[t] !== SEA && this.island.tile(g, t, this.size, {}, colour ? colour(t) : this.island.colour(t, {})));
    this.ground = c;
    this.heated = !!heat;
  }

  /** Everyone alive as dots, and a frame around what `view` shows. */
  draw(g, view, blend, path) {
    const plain = this.heated ? "#ff7a3d" : null;
    const isl = this.island, now = view.now, s = this.size, at = (x, y) => {
      const [px, py] = isl.place(x, y, view.ground(x, y), s);
      return [px + this.ox, py + this.oy];
    };
    g.clearRect(0, 0, this.wide, this.high);
    g.drawImage(this.ground, 0, 0, this.wide, this.high);
    if (path?.length > 1) {
      g.strokeStyle = "#ffffff";
      g.lineWidth = 1.2;
      g.beginPath();
      path.forEach(([x, y], k) => g[k ? "lineTo" : "moveTo"](...at(x, y)));
      g.stroke();
    }
    for (const back of [true, false])
      for (let i = 0; i < now.px.length; i++) {
        if (now.energy[i] <= 0) continue;
        const [x, y] = at(...view.where(i, blend));
        g.fillStyle = back ? "rgba(12,26,32,0.6)" : plain || view.colourOf(i);
        g.beginPath();
        g.arc(x, y, back ? 2.3 : 1.6, 0, 7);
        g.fill();
      }
    if (view.selected >= 0 && now.energy[view.selected] > 0) {
      const [x, y] = at(...view.where(view.selected, blend));
      g.strokeStyle = "#ffffff";
      g.lineWidth = 2;
      g.beginPath();
      g.arc(x, y, 5, 0, 7);
      g.stroke();
    }
    const c = view.camera, k = s / c.size, [px, cy] = isl.place(c.x, c.y, 1.5, s), cx = px - view.aside * k, w = view.wide * k, h = view.high * k;
    if (w < this.wide * 0.95 || h < this.high * 0.95) {
      g.strokeStyle = "#ffffff";
      g.lineWidth = 1.5;
      g.strokeRect(cx + this.ox - w / 2, cy + this.oy - h / 2, w, h);
    }
  }

  /** The point of the island under a point of the map. */
  under(px, py) {
    let best = null, near = Infinity;
    const { width: w, height: h } = this.island;
    for (let t = 0; t < w * h; t++) {
      const x = (t % w) + 0.5, y = ((t / w) | 0) + 0.5, [sx, sy] = this.island.place(x, y, this.island.ground(t), this.size), d = (sx + this.ox - px) ** 2 + (2 * (sy + this.oy - py)) ** 2;
      if (d < near) (near = d), (best = [x, y]);
    }
    return best;
  }
}
