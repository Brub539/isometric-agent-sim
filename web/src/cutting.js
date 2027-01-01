// The panel to look below ground: how deep the island is cut, what shows there, and a way to the caves.

import { DEEPEST, HIGHEST, ROCKS, heightOf } from "./below.js";
import { el } from "./dom.js";

export class Cutting {
  /** `box`: where the panel goes. `act`: under(), middle(), fly(tile), changed(), below(row), miners(), digging(), send(). */
  constructor(box, act) {
    Object.assign(this, { box, act, on: false, visited: -1, quiet: 0 });
    this.slide = el("input", { type: "range", min: DEEPEST, max: HIGHEST - 1, step: 1, "aria-label": "How deep the island is cut", oninput: () => this.go(+this.slide.value) });
    this.word = el("output", {});
    const step = (by, name, sign) => el("button", { "aria-label": name, onclick: () => this.go(this.act.under().cut + by) }, sign);
    this.cave = el("button", { onclick: () => this.next() }, "Next cave");
    this.miner = el("button", { onclick: () => (this.act.miners().length ? this.watch() : this.send()) }, "Send miners");
    this.key = el("ul", { "aria-label": "Ore in this cut" });
    this.box.replaceChildren(
      el("div", { class: "how" }, step(-1, "One storey deeper", "▼"), this.slide, step(1, "One storey up", "▲"), el("button", { class: "shut", "aria-label": "Back to the surface", onclick: () => this.open(false) }, "✕")),
      el("div", { class: "where" }, this.word, this.miner, this.cave),
      this.key,
    );
    this.open(false);
  }

  open(on) {
    const under = this.act.under();
    this.on = on && !!under?.exists;
    this.box.hidden = !this.on;
    document.body.classList.toggle("cutting", this.on);
    if (under) under.on = this.on;
    if (this.on) {
      // First where there is something to see: the entrance nearest to the middle.
      if (this.visited < 0) this.next();
      else this.go(under.cut);
    }
    this.act.changed();
  }

  go(z) {
    const under = this.act.under();
    under.cut = Math.max(DEEPEST, Math.min(HIGHEST - 1, z));
    this.slide.value = under.cut;
    this.tell();
    this.act.changed();
  }

  /** Goes from entrance to entrance, the nearest first. */
  next() {
    const under = this.act.under();
    const { mouths, land } = under;
    if (!mouths.length) return this.go(under.cut);
    if (this.visited < 0) {
      const { x, y } = this.act.middle();
      const far = ({ t }) => Math.hypot(...land.centre(t).map((c, k) => c - [x, y][k]));
      this.order = mouths.toSorted((a, b) => far(a) - far(b));
    }
    this.visited = (this.visited + 1) % this.order.length;
    const { t, z } = this.order[this.visited];
    this.go(z);
    this.act.fly(t);
  }

  /** Goes to the next of those who are below ground. */
  watch() {
    const [under, all] = [this.act.under(), this.act.miners()];
    if (!all.length) return;
    this.watched = ((this.watched ?? -1) + 1) % all.length;
    const [t, z] = under.place(this.act.below(all[this.watched]));
    this.go(z);
    this.act.fly(t, true);
  }

  async send() {
    this.miner.disabled = true;
    this.miner.textContent = "Asking";
    this.quiet = Infinity;
    const went = await this.act.send();
    this.miner.textContent = went ? `${went} going` : "No ore near";
    this.quiet = performance.now() + 2000; // let that be read
    this.act.changed();
  }

  /** How many are below ground now, or on their way there. */
  count() {
    if (!this.on || performance.now() < this.quiet) return;
    const [many, coming] = [this.act.miners().length, this.act.digging()];
    this.miner.disabled = !many && coming > 0;
    this.miner.textContent = many ? `${many} below` : coming ? `${coming} going` : "Send miners";
  }

  /** Another island. */
  begin() {
    this.visited = -1;
    this.open(false);
  }

  tell() {
    const under = this.act.under();
    this.word.textContent = heightOf(under.cut);
    const ores = [...under.ores()].sort((a, b) => a[0] - b[0]);
    const line = ([rock]) => el("li", { style: `--ore: ${ROCKS[rock][1]}` }, ROCKS[rock][0]);
    this.key.replaceChildren(...(ores.length ? ores.map(line) : [el("li", { class: "none" }, "No ore at this height")]));
  }
}
