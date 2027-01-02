// The main screen of whoever plays: the path with its seven places, as far as one has come, one button to go on, and little
// else. Each place is a small island with a building, drawn by the same hand as the map of skills.

import { ALL } from "./advances.js";
import { el } from "./dom.js";

const row = (name) => ALL.findIndex((one) => one.name === name);
/** The places: what each is called, what stands there, where it lies on the picture, in parts of its width and height, and
 * from which year on one is there. */
export const PLACES = [
  ["First winter", "Hut", [0.24, 0.865], 0],
  ["Hamlet", "House", [0.73, 0.745], 40],
  ["Village", "Village hall", [0.26, 0.625], 60],
  ["Trade", "Market", [0.74, 0.505], 80],
  ["Neighbors", "Watchtower", [0.26, 0.385], 100],
  ["Town", "Smithy", [0.74, 0.265], 120],
  ["Year 150", "Castle", [0.4, 0.135], 150],
];
export const LAST = 150; // years
const SIDE = 208; // pixels along the side of a picture
const PAINT = [0.91, 0.51, 0.23];
const SEA = [0x1a / 255, 0x7e / 255, 0xa6 / 255]; // as in style.css, so that they have no edge
const NEAR = [[0.18, 0.52], [0.5, 0.42], [0.82, 0.52]]; // where the next places lie for whoever comes back
const WHOLE = 99;
const DOTS = 7; // between two places

/** The place one is at in a year, from 1. */
export const placeOf = (year) => PLACES.filter(([, , , from]) => year >= from).length;

export class Home {
  /** `box`: the screen. `act`: path() gives { place, year, stars }, and goes(where): null to play on, or "seen" and the like. */
  constructor(box, act) {
    Object.assign(this, { box, act, wishes: [], pictures: new Map() });
    this.way = box.querySelector("#way");
    box.querySelector("#on").onclick = () => this.close(null);
    this.besides = [...box.querySelector("#besides").children];
    // What cannot be taken back is asked twice.
    for (const b of this.besides) b.onclick = () => (b.textContent === "Start again" ? (b.textContent = "Sure?") : this.close(b.value));
  }

  get open() {
    return !this.box.hidden;
  }

  /** `says`: what there is to tell, `on`: what the button is called, `besides`: what else one can go to. */
  show({ says, on, besides, near = false }) {
    const { place, year, stars } = this.act.path();
    this.box.querySelector("#year").textContent = `Year ${year} of ${LAST}`;
    this.box.querySelector("#tells").textContent = says;
    this.box.querySelector("#on").textContent = on;
    for (const b of this.besides) b.hidden = !besides.includes(b.value);
    this.besides.find((b) => b.value === "again").textContent = "Start again";
    // Upward where the screen is high, and along where it is wide.
    const at = ([x, y]) => `--a: ${100 * x}%; --b: ${100 * y}%; --c: ${near ? 100 * x : 104 - 108 * y}%; --d: ${near ? 100 * y : 100 * x}%`;
    // Whoever comes back sees their village, and of the path only what is next.
    const first = near ? Math.min(place - 1, PLACES.length - NEAR.length) : 0;
    const seen = near ? PLACES.slice(first, first + NEAR.length).map(([name, piece], k) => [name, piece, NEAR[k]]) : PLACES;
    this.box.classList.toggle("near", near);
    this.way.replaceChildren(
      ...seen.slice(1).flatMap(([, , to], n) => {
        const k = n + first;
        const from = seen[n][2];
        return Array.from({ length: DOTS }, (_, m) => {
          const t = (m + 1) / (DOTS + 1);
          const bow = 0.02 * Math.sin(Math.PI * t) * (k % 2 ? 1 : -1);
          return el("i", { class: k + 1 < place ? "dot gone" : "dot", style: at([from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t + bow]) });
        });
      }),
      ...seen.map(([name, piece, where], n) => {
        const k = n + first;
        const reached = k < place;
        const next = k === place;
        const box = el("div", { class: `place${reached ? " reached" : ""}${k + 1 === place ? " here" : ""}${next ? " next" : ""}`, style: at(where) }, this.picture(piece, reached || next), el("b", {}, name));
        if (stars?.[k]) box.append(el("small", { "aria-label": `${stars[k]} of 3 stars` }, "★".repeat(stars[k]) + "☆".repeat(3 - stars[k])));
        return box;
      }),
    );
    this.box.hidden = false;
    document.body.classList.add("at-home");
  }

  close(where) {
    this.box.hidden = true;
    document.body.classList.remove("at-home");
    this.act.goes(where);
  }

  picture(piece, reached) {
    const name = `${piece} ${reached}`;
    if (!this.pictures.has(name)) {
      const canvas = el("canvas", { width: SIDE, height: SIDE, "aria-hidden": "true" });
      this.pictures.set(name, canvas);
      this.wishes.push({ canvas, k: row(piece), reached });
    }
    return this.pictures.get(name);
  }

  /** Makes one of the pictures that wait, as in seen.js. */
  draw(islets, shade) {
    const wish = this.wishes.shift();
    if (!wish) return false;
    const { canvas, k, reached } = wish;
    const { canvas: big } = islets.gl;
    islets.begin(SEA);
    const fill = reached ? WHOLE : 0;
    islets.put("islet", [0, 0, 0], 1, [1, 1, 1], 0, fill);
    const { tall, wide } = islets.piece(k);
    islets.put(k, [0, 0, 0], Math.min(1.7 / tall, 0.86 / wide), PAINT, 0, fill);
    islets.draw({ u: 0, v: 0.42, scale: SIDE / 2.9 }, SIDE, SIDE, 0, shade, [SIDE, SIDE]);
    canvas.getContext("2d").drawImage(big, 0, big.height - SIDE, SIDE, SIDE, 0, 0, SIDE, SIDE);
    return true;
  }
}
