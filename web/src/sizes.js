// All buildings side by side in a village that stands still, to choose how many squares each takes. The village is laid
// out anew by the engine for every choice, by the rules that hold on the island.

import { el } from "./dom.js";
import { Engine } from "./engine.js";
import { connect } from "./gl.js";
import { gestures } from "./gestures.js";
import { BUILDINGS, FIELD, MARKS, PLANNED, STATES, by, large, mark, table } from "./grid.js";
import { Scene } from "./scene.js";
import { WorldView } from "./world.js";

const EACH = 6; // numbers for each thing that is laid out
const KEEP = "isosim sizes"; // under which the choice is kept in this browser
const MOST = 6; // squares along a side
const NEAR = { spans: 4.4, tilt: 0.7 };
const ALL = { x: 36, y: 44, tilt: 0.85, spans: [25, 21] }; // the whole village, on a wide screen and a tall one
const same = (a, b) => a && b && a[0] === b[0] && a[1] === b[1];

export class Sizes {
  /** `box`: where all of it goes. `home()` goes back to the island. `live(sizes)` begins an island on which people build with these sizes. */
  constructor(box, wasm, live, home) {
    Object.assign(this, { box, wasm, live, home, sizes: null, picked: null, open: null });
  }

  /** Opens the view; the first time it makes the village. */
  async show() {
    if (this.made) return this.made;
    return (this.made = this.make());
  }

  async make() {
    this.canvas = el("canvas", { "aria-label": "A village with one of every building. Tap a building to see its squares." });
    this.word = el("p", { role: "status" }, "Laying out the village");
    this.whole = el("button", { onclick: () => this.pick(null) }, "Whole village");
    const home = el("button", { class: "home", onclick: this.home }, "‹ Island");
    this.stage = el("div", { class: "stage" }, this.canvas, this.word, this.whole, home);
    this.list = el("div", { class: "list" });
    this.box.replaceChildren(this.stage, this.list);
    this.engine = await Engine.load(this.wasm);
    const gl = connect(this.canvas);
    if (!gl) return void (this.word.textContent = "This page needs WebGL 2");
    this.scene = new Scene(gl);
    this.lay(new Float32Array(BUILDINGS.length * 2).fill(1));
    this.table = table(this.engine.ask("sizes"));
    this.sizes = this.kept() ?? this.table.map(({ chosen }) => chosen);
    this.write();
    this.build();
    gestures(this.canvas, {
      pan: (from, to) => this.view.camera.pan(from, to),
      turn: (around, over) => this.view.camera.turn(around, over),
      zoom: (factor, x, y) => this.view.camera.zoom(factor, x, y),
      tap: (x, y) => this.tap(this.view.camera.tileAt(x, y)),
    });
    this.pick(null);
  }

  lay(sizes) {
    const laid = this.engine.lend(sizes, (at) => this.engine.calls.lay_out(at)) ? this.engine.answer().slice() : [];
    this.laid = Array.from({ length: laid.length / EACH }, (_, k) => {
      const [what, x, y, wide, deep, way] = laid.slice(k * EACH, (k + 1) * EACH);
      return { what, x, y, wide, deep, way };
    });
  }

  /** The village with the sizes as they are chosen now. */
  build() {
    this.lay(Float32Array.from(this.sizes.flat()));
    const before = this.view?.camera;
    this.view = new WorldView(this.engine);
    this.view.sizes = { hut: this.sizes[1] };
    this.view.begin();
    this.view.still = true;
    const { camera, land } = this.view;
    if (before) Object.assign(camera, { goal: { ...before.goal }, now: { ...before.now }, level: before.level });
    camera.farthest = 80;
    this.view.grid = { on: true, picture: null, version: (this.version = (this.version ?? 0) + 1) };
    this.scene.begin(land);
    this.rule();
  }

  /** The squares: what each building takes, and more strongly those of the one that was picked. */
  rule() {
    const { width, height } = this.view.land;
    const picture = new Uint8Array(width * height * 4);
    const paint = (plot, state) => {
      for (let y = plot.y; y < plot.y + plot.deep; y++) for (let x = plot.x; x < plot.x + plot.wide; x++) picture[4 * (y * width + x)] = state;
    };
    const there = this.laid.filter(({ x }) => x >= 0);
    there.forEach((plot) => paint(plot, STATES.plot));
    for (const plot of there.filter(({ what }) => what === this.picked)) mark(picture, plot, width, MARKS.good, this.table[plot.what].door);
    Object.assign(this.view.grid, { picture, version: ++this.version });
  }

  /** What stands on a tile is picked by a tap on it. */
  tap(t) {
    const { width } = this.view.land;
    const [x, y] = [t % width, (t / width) | 0];
    const hit = this.laid.find((p) => p.x >= 0 && x >= p.x && y >= p.y && x < p.x + p.wide && y < p.y + p.deep);
    if (hit) this.pick(hit.what, hit);
  }

  /** Flies to a building and opens its line, or shows all of them with null. */
  pick(what, plot = this.laid.find((p) => p.what === what && p.x >= 0)) {
    this.picked = what;
    const { camera } = this.view;
    if (what === null) {
      const tall = this.canvas.clientHeight > this.canvas.clientWidth;
      camera.fly({ x: ALL.x, y: ALL.y, tilt: ALL.tilt, far: camera.span(ALL.spans[+tall]) });
    } else if (plot) {
      const spans = NEAR.spans + 0.9 * Math.max(plot.wide, plot.deep);
      // From where one sees the door, the shorter way around.
      const door = ((plot.way + 0.5) * Math.PI) / 2;
      const round = Math.round((camera.goal.turn - door) / (2 * Math.PI)) * 2 * Math.PI;
      const turn = this.table[what].door ? door + round : camera.goal.turn;
      camera.fly({ x: plot.x + plot.wide / 2, y: plot.y + plot.deep / 2, tilt: NEAR.tilt, turn, far: camera.span(spans) });
    }
    this.rule();
    this.tell(plot);
    this.press();
  }

  tell(plot) {
    this.whole.hidden = this.picked === null;
    if (this.picked === null) {
      const missing = new Set(this.laid.filter(({ x }) => x < 0).map(({ what }) => BUILDINGS[what].name.toLowerCase()));
      this.word.textContent = missing.size ? `At these sizes there is no room for ${missing.size > 1 ? "some of these" : "a"}: ${[...missing].join(", ")}.` : "Tap a building, or pick one from the list.";
      return;
    }
    const { name, apart, door } = this.table[this.picked];
    const more = [door && "a free row before the door", apart && `${apart} ${apart > 1 ? "squares" : "square"} from any roof`].filter(Boolean);
    this.word.textContent = `${name}: ${large(this.sizes[this.picked])}${plot ? (more.length ? `, ${more.join(", ")}` : "") : ". No room for it in this village"}.`;
  }

  choose(what, size) {
    if (same(this.sizes[what], size)) return this.pick(what);
    this.sizes[what] = size;
    this.keep();
    this.build();
    this.pick(what);
    this.pressAll();
  }

  all(from) {
    this.sizes = this.table.map(from);
    this.keep();
    this.build();
    this.pick(null);
    this.pressAll();
  }

  /** The list: a line for each building. */
  write() {
    this.lines = this.table.map((building, k) => this.line(building, k));
    this.said = el("p", { role: "status" });
    this.lists = [["Chosen", ({ chosen }) => chosen], ["As before", ({ before }, k) => before ?? this.sizes[k]]];
    this.presets = this.lists.map(([name, from]) => el("button", { onclick: () => this.all(from) }, name));
    this.list.replaceChildren(
      el("header", {}, el("h1", {}, "How large each building is"), el("div", { class: "row", role: "group", "aria-label": "All sizes at once" }, ...this.presets)),
      el("h2", {}, "Built today"),
      ...this.lines.slice(0, PLANNED).map(({ line }) => line),
      el("h2", {}, "Planned, nobody builds these yet"),
      ...this.lines.slice(PLANNED).map(({ line }) => line),
      el("footer", {}, el("button", { class: "act", onclick: () => this.copy() }, "Copy my sizes"), el("button", { onclick: () => this.live(this.sizes) }, "New island with these"), this.said),
    );
    this.pressAll();
  }

  line({ name, use, sizes, before, chosen }, what) {
    const one = sizes.length === 1; // a piece of wall, or a well
    const offered = [...sizes, chosen, before].filter((size, k, all) => size && all.findIndex((other) => same(size, other)) === k);
    const label = (size) => (same(size, chosen) ? "chosen" : same(size, before) ? "before" : "");
    const chips = offered.map((size) => ({ size, button: el("button", { onclick: () => this.choose(what, [...size]) }, plan(size), el("b", {}, by(size)), label(size) && el("small", {}, label(size))) }));
    const step = (k, by) => el("button", { "aria-label": `${by > 0 ? "More" : "Fewer"} squares ${k ? "deep" : "across"}`, onclick: () => this.choose(what, this.sizes[what].map((n, j) => (j === k ? Math.min(MOST, Math.max(1, n + by)) : n))) }, by > 0 ? "+" : "−");
    const counts = [0, 1].map(() => el("output", {}));
    const other = el("div", { class: "row other" }, el("span", {}, "Across"), step(0, -1), counts[0], step(0, 1), el("span", {}, "Deep"), step(1, -1), counts[1], step(1, 1));
    const more = el("div", { class: "more" }, el("div", { class: "row chips", role: "group", "aria-label": `Size of a ${name.toLowerCase()}` }, ...chips.map(({ button }) => button)), !one && other);
    const size = el("b");
    const head = el("button", { class: "head", "aria-expanded": "false", onclick: () => this.pick(this.picked === what ? null : what) }, el("span", {}, name), size, el("small", {}, use));
    return { line: el("article", {}, head, more), head, more, size, chips, counts };
  }

  press() {
    this.lines.forEach(({ head, more }, k) => {
      const open = k === this.picked;
      head.setAttribute("aria-expanded", String(open));
      more.hidden = !open;
      if (open) head.scrollIntoView?.({ block: "nearest", behavior: "smooth" });
    });
  }

  pressAll() {
    this.lines.forEach(({ size, chips, counts }, k) => {
      size.textContent = by(this.sizes[k]);
      chips.forEach((chip) => chip.button.setAttribute("aria-pressed", String(same(chip.size, this.sizes[k]))));
      counts.forEach((count, j) => (count.textContent = this.sizes[k][j]));
    });
    this.presets.forEach((button, n) => button.setAttribute("aria-pressed", String(this.table.every((building, k) => same(this.lists[n][1](building, k), this.sizes[k])))));
    this.press();
  }

  /** The choice as text, to send. */
  text() {
    return `My building sizes, across by deep:\n${this.table.map(({ name, chosen }, k) => `${name} ${by(this.sizes[k])}${same(this.sizes[k], chosen) ? "" : ` (chosen ${by(chosen)})`}`).join("\n")}`;
  }

  async copy() {
    const text = this.text();
    try {
      await navigator.clipboard.writeText(text);
      this.said.textContent = "Copied. Paste it in the chat.";
    } catch {
      const area = el("textarea", { readonly: "", rows: 8, "aria-label": "My sizes" });
      area.value = text;
      this.said.replaceChildren("Copy this and paste it in the chat:", area);
      area.select();
    }
  }

  keep() {
    try {
      localStorage.setItem(KEEP, JSON.stringify(this.sizes));
    } catch {} // a browser that keeps nothing
  }

  kept() {
    try {
      const all = JSON.parse(localStorage.getItem(KEEP));
      const good = Array.isArray(all) && all.length === BUILDINGS.length && all.every((size) => size?.length === 2 && size.every((n) => n >= 1 && n <= MOST));
      return good ? all : null;
    } catch {
      return null;
    }
  }

  draw(dt) {
    if (!this.view) return;
    const { clientWidth: wide, clientHeight: high } = this.canvas;
    if (!wide) return;
    const first = this.view.camera.wide <= 1;
    this.view.step(1, dt);
    this.view.camera.step(wide, high, dt);
    if (first) {
      this.pick(this.picked);
      this.view.camera.leap({ ...this.view.camera.goal });
    }
    this.scene.fit(1);
    this.scene.draw(this.view, dt);
  }
}

/** A size as squares, drawn small. */
function plan([across, deep]) {
  const box = el("i", { class: "plan", style: `--across: ${across}`, "aria-hidden": "true" });
  for (let k = 0; k < across * deep; k++) box.append(el("i"));
  return box;
}
