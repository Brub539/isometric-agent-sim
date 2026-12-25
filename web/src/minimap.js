// The whole island in a corner, from straight above and turned like the large picture, with a frame
// around what is in view there.

import { light } from "./light.js";

const EDGE = 7; // pixels around the land

export class MiniMap {
  /** `ground`: the Ground whose colours it shows. `wide`: pixels along each side. */
  constructor(view, ground, wide) {
    const { land } = view;
    Object.assign(this, { view, ground, wide });
    const { x, y } = land.middle();
    const reach = Math.max(...land.rim().map(([a, b]) => Math.hypot(a - x, b - y)));
    this.middle = [x, y];
    this.size = (wide / 2 - EDGE) / reach; // pixels for a tile
    const picture = document.createElement("canvas");
    this.picture = Object.assign(picture, { width: land.width, height: land.height });
  }

  /** Paints the land, a pixel for each tile. */
  paint() {
    this.painted = this.ground.painted;
    const { land } = this.view;
    const g = this.picture.getContext("2d");
    const image = g.createImageData(land.width, land.height);
    const { pixels } = this.ground; // its fourth channel is snow
    for (let t = 0; t < land.kind.length; t++) {
      const snow = pixels[t * 4 + 3] / 255;
      for (let k = 0; k < 3; k++) image.data[t * 4 + k] = pixels[t * 4 + k] + (250 - pixels[t * 4 + k]) * snow;
      image.data[t * 4 + 3] = land.offshore[t] ? 0 : 255;
    }
    g.putImageData(image, 0, 0);
  }

  place(x, y) {
    const [sin, cos] = this.angle;
    const [dx, dy] = [x - this.middle[0], y - this.middle[1]];
    const half = this.wide / 2;
    return [half + (dx * cos - dy * sin) * this.size, half + (dx * sin + dy * cos) * this.size];
  }

  draw(g) {
    const { view, wide, size } = this;
    const { camera, land } = view;
    if (this.painted !== this.ground.painted) this.paint();
    this.angle = [Math.sin(camera.now.turn), Math.cos(camera.now.turn)];
    g.clearRect(0, 0, wide, wide);
    g.save();
    g.translate(wide / 2, wide / 2);
    g.rotate(camera.now.turn);
    g.scale(size, size);
    g.drawImage(this.picture, -this.middle[0], -this.middle[1], land.width, land.height);
    g.restore();
    const { dark } = light(view.now.tick, view.season(), view.storm);
    g.globalCompositeOperation = "source-atop";
    g.fillStyle = `rgb(8 22 48 / ${0.55 * dark})`;
    g.fillRect(0, 0, wide, wide);
    g.globalCompositeOperation = "source-over";
    g.strokeStyle = "#ffffff";
    g.lineWidth = 1.5;
    g.beginPath();
    for (const [x, y] of [[0, 0], [1, 0], [1, 1], [0, 1]])
      g.lineTo(...this.place(...camera.under(x * camera.wide, y * camera.high)));
    g.closePath();
    g.stroke();
    if (view.selected >= 0) this.dot(g, view.selected);
  }

  dot(g, i) {
    const { view } = this;
    g.fillStyle = view.families.of(view.now, i, i);
    g.lineWidth = 2;
    g.beginPath();
    g.arc(...this.place(...view.moves.place(i)), 4, 0, 7);
    g.fill();
    g.stroke();
  }

  /** Whether the large picture leaves out enough of the island for this map to be of use. */
  get needed() {
    const { camera } = this.view;
    return camera.now.far < camera.farthest * 0.6;
  }

  /** The point of the island under a point of this map. */
  under(px, py) {
    const [sin, cos] = this.angle;
    const [a, b] = [px, py].map((p) => (p - this.wide / 2) / this.size);
    return { x: this.middle[0] + a * cos + b * sin, y: this.middle[1] + b * cos - a * sin };
  }
}
