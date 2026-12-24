// The whole island in a corner, with a frame around the part that the large picture shows.

import { SEA } from "./names.js";
import { maker } from "./sprites.js";

const EDGE = 6;

export class MiniMap {
  constructor(view, wide, scale) {
    const [left, top, right, bottom] = view.island.shores(1);
    this.view = view;
    this.wide = wide;
    this.size = (wide - 2 * EDGE) / (right - left);
    this.high = Math.ceil((bottom - top) * this.size + 2 * EDGE);
    this.origin = [EDGE - left * this.size, EDGE - top * this.size];
    this.scale = scale;
  }

  /** Paints the land, once it has its colours. */
  paint() {
    const { island } = this.view;
    const k = this.scale;
    this.ground = maker.canvas(Math.round(this.wide * k), Math.round(this.high * k));
    const g = this.ground.getContext("2d");
    g.setTransform(k, 0, 0, k, this.origin[0] * k, this.origin[1] * k);
    island.backToFront((t) => island.kind[t] !== SEA && island.tile(g, t, this.size));
  }

  place(x, y) {
    const { island } = this.view;
    const [px, py] = island.place(x, y, island.ground(this.view.tileAt(x, y)), this.size);
    return [px + this.origin[0], py + this.origin[1]];
  }

  draw(g, blend) {
    const { view } = this;
    const { camera, island } = view;
    if (!this.ground) this.paint();
    g.clearRect(0, 0, this.wide, this.high);
    g.drawImage(this.ground, 0, 0, this.wide, this.high);
    const s = view.selected;
    if (s >= 0) {
      g.fillStyle = view.families.of(view.now, s, s);
      g.strokeStyle = "#ffffff";
      g.lineWidth = 2;
      g.beginPath();
      g.arc(...this.place(...view.where(s, blend)), 4, 0, 7);
      g.fill();
      g.stroke();
    }
    const k = this.size / camera.size;
    const [x, y] = island.place(camera.x, camera.y, 1.5, this.size);
    const [w, h] = [camera.wide * k, camera.high * k];
    g.strokeStyle = "#ffffff";
    g.lineWidth = 1.5;
    g.strokeRect(x + this.origin[0] - w / 2, y + this.origin[1] - h / 2, w, h);
  }

  /** Whether the large picture leaves out enough of the island for this map to be of use. */
  get needed() {
    const { camera } = this.view;
    return camera.wide / camera.size < ((this.wide - 2 * EDGE) / this.size) * 0.8;
  }

  /** The point of the island under a point of this map. */
  under(px, py) {
    const [x, y] = [px - this.origin[0], py - this.origin[1]];
    const a = (x * 2) / this.size;
    const b = (y * 4) / this.size;
    return [(a + b) / 2, (b - a) / 2];
  }
}
