// Night and weather, laid over the island. Even the darkest night leaves land, water and people easy to tell apart.

import { maker } from "./sprites.js";
import { chance, clamp, css } from "./theme.js";

const NIGHT = [22, 34, 84];
const DARKEST = 0.36;
const COARSE = 0.25; // the shade is painted small and stretched
let shade = null;

/** `fires`: points of the screen that light up the dark, each [x, y, reach]. */
export function night(g, wide, high, light, fires) {
  const dark = DARKEST * clamp(1 - light / 0.45);
  if (dark < 0.01) return;
  const w = Math.ceil(wide * COARSE);
  const h = Math.ceil(high * COARSE);
  if (shade?.width !== w || shade?.height !== h) shade = maker.canvas(w, h);
  const n = shade.getContext("2d");
  n.globalCompositeOperation = "copy";
  n.fillStyle = css(NIGHT, dark);
  n.fillRect(0, 0, w, h);
  n.globalCompositeOperation = "destination-out";
  for (const [x, y, reach] of fires) {
    const r = reach * COARSE;
    const glow = n.createRadialGradient(x * COARSE, y * COARSE, 0, x * COARSE, y * COARSE, r);
    glow.addColorStop(0, "rgba(0,0,0,1)");
    glow.addColorStop(1, "rgba(0,0,0,0)");
    n.fillStyle = glow;
    n.fillRect(x * COARSE - r, y * COARSE - r, 2 * r, 2 * r);
  }
  g.drawImage(shade, 0, 0, wide, high);
}

export function rain(g, wide, high, time) {
  g.fillStyle = "rgba(38,54,72,0.10)";
  g.fillRect(0, 0, wide, high);
  g.strokeStyle = "rgba(226,240,248,0.35)";
  g.lineWidth = 1;
  g.beginPath();
  for (let k = 0; k < (wide * high) / 9000; k++) {
    const speed = 0.8 + chance(k, 3) * 0.4;
    const x = (((chance(k, 1) * wide * 1.2 - time * 160 * speed) % (wide * 1.1)) + wide * 1.1) % (wide * 1.1);
    const y = (chance(k, 2) * high + time * 900 * speed) % high;
    g.moveTo(x, y);
    g.lineTo(x - 3, y + 15);
  }
  g.stroke();
}
