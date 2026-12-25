// The training on the page: the slider over what was trained before, and training that goes on right here.

import { ready } from "./dom.js";
import { School } from "./school.js";

const LINE = "#ffd166";
const $ = (id) => document.getElementById(id);

/** The brain trained here before, if it was built like those of today: { steps, life, state }. A page without storage just forgets it. */
function recall(key) {
  try {
    const { steps, life, state } = JSON.parse(localStorage.getItem(key));
    const bytes = Uint8Array.from(atob(state), (c) => c.charCodeAt(0));
    return { steps, life, state: new Float32Array(bytes.buffer) };
  } catch {
    return null;
  }
}

function keep(key, { steps, life, state }) {
  try {
    const bytes = new Uint8Array(state.buffer);
    let text = "";
    for (let k = 0; k < bytes.length; k += 8192) text += String.fromCharCode(...bytes.subarray(k, k + 8192));
    localStorage.setItem(key, JSON.stringify({ steps, life, state: btoa(text) }));
  } catch {
    // Without storage the brain lives as long as the page.
  }
}

export class Training {
  /**
   * `saved`: { steps, brains } from the page. `restart()` begins a new island with the brain of the
   * slider; `show(batch)` the first island of a batch, and `goes(tick)` says how far that is.
   */
  constructor(engine, wasm, saved, { restart, show, goes }) {
    Object.assign(this, { saved, restart, curve: [], steps: 0, batch: 0 });
    this.genes = engine.calls.genes_each();
    this.key = `isosim ${this.genes}`;
    this.school = new School(wasm, {
      begins: (batch) => show(batch, (this.batch += 1)),
      goes,
      ends: (result) => this.learn(result),
    });
    this.mine = recall(this.key);
    this.slider = $("training").firstChild;
    this.slider.oninput = () => this.label();
    this.slider.onchange = () => restart();
    $("train").onclick = () => (this.school.open ? this.stop() : this.choose());
    $("start").onclick = (e) => e.target.value && this.start(e.target.value);
    this.fill(saved.brains.length - 1);
  }

  /** The slider has a stop for every saved brain, and one for the brain trained here. */
  fill(at) {
    this.slider.max = this.saved.brains.length - 1 + (this.mine ? 1 : 0);
    this.slider.value = at;
    this.label();
  }

  get stage() {
    return +this.slider.value;
  }

  get brain() {
    return this.saved.brains[this.stage] ?? this.mine.state.subarray(0, this.genes);
  }

  label() {
    const steps = this.saved.steps[this.stage] ?? this.mine.steps / 1e6;
    this.write(steps, this.stage >= this.saved.steps.length ? "steps, yours" : "steps");
  }

  write(millions, what) {
    $("training").lastChild.textContent = `${+millions.toFixed(1)}M ${what}`;
  }

  choose() {
    $("start").hidden = !$("start").hidden;
    $("start").querySelector('[value="mine"]').hidden = !this.mine;
  }

  start(from) {
    $("start").hidden = true;
    const own = from === "mine" || (from === "here" && this.stage >= this.saved.steps.length);
    this.steps = own ? this.mine.steps : from === "here" ? this.saved.steps[this.stage] * 1e6 : 0;
    [this.curve, this.batch] = [[], 0];
    this.slider.disabled = true;
    $("train").textContent = "Stop";
    this.school.begin(own ? this.mine.state : from === "here" ? this.brain : undefined);
  }

  /** A batch is over, and something was learned from it. */
  learn({ state, steps, life }) {
    this.steps += steps;
    this.curve.push([this.batch, life]);
    this.mine = { steps: this.steps, life, state };
    this.write(this.steps / 1e6, "steps");
    $("curve").hidden = false;
    this.draw();
    keep(this.key, this.mine);
  }

  stop() {
    this.school.close();
    $("train").textContent = "Train";
    this.slider.disabled = false;
    if (this.curve.length) this.fill(this.saved.brains.length);
    this.restart();
  }

  /** How long a life lasted in each batch. */
  draw() {
    const [g, wide, high] = ready($("curve"));
    const last = this.curve.at(-1);
    const top = Math.max(600, ...this.curve.map((p) => p[1])) * 1.1;
    const x = (batch) => 14 + ((batch - 1) / Math.max(1, last[0] - 1)) * (wide - 28);
    const y = (life) => high - 10 - (life / top) * (high - 44);
    g.clearRect(0, 0, wide, high);
    g.fillStyle = "#ffffff";
    g.font = "600 13px Inter, system-ui, sans-serif";
    g.fillText(`Life ${Math.round(last[1])} ticks`, 10, 20);
    g.strokeStyle = "rgb(255 255 255 / 0.3)";
    g.beginPath();
    g.moveTo(10, y(0));
    g.lineTo(wide - 10, y(0));
    g.stroke();
    Object.assign(g, { strokeStyle: LINE, fillStyle: LINE, lineWidth: 2, lineJoin: "round" });
    g.beginPath();
    for (const [batch, life] of this.curve) g.lineTo(x(batch), y(life));
    g.stroke();
    const size = this.curve.length < 25 ? 3 : 0;
    for (const p of this.curve) {
      g.beginPath();
      g.arc(x(p[0]), y(p[1]), p === last ? 4 : size, 0, 7);
      g.fill();
    }
  }
}
