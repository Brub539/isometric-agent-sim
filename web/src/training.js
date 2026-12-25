// The training on the page: the slider over what was trained before, and training that goes on right here.

import { ready } from "./dom.js";
import { School } from "./school.js";

const KEY = "isosim";
const NEWCOMERS = 40; // that keep the island on show peopled while its brain still learns
const SMOOTH = 0.15;
const $ = (id) => document.getElementById(id);

/** The brain trained here before: { steps, life, state }. A page without storage just forgets it. */
function recall() {
  try {
    const { steps, life, state } = JSON.parse(localStorage.getItem(KEY));
    const bytes = Uint8Array.from(atob(state), (c) => c.charCodeAt(0));
    return { steps, life, state: new Float32Array(bytes.buffer) };
  } catch {
    return null;
  }
}

function keep({ steps, life, state }) {
  try {
    const bytes = new Uint8Array(state.buffer);
    let text = "";
    for (let k = 0; k < bytes.length; k += 8192) text += String.fromCharCode(...bytes.subarray(k, k + 8192));
    localStorage.setItem(KEY, JSON.stringify({ steps, life, state: btoa(text) }));
  } catch {
    // Without storage the brain lives as long as the page.
  }
}

export class Training {
  /** `saved`: { steps, brains } from the page. `teach(brain, least)` changes the brain on the island, `restart()` begins anew. */
  constructor(engine, wasm, saved, { teach, restart }) {
    Object.assign(this, { saved, teach, restart, curve: [], life: 0, steps: 0 });
    this.genes = engine.calls.genes_each();
    this.school = new School(wasm, (update) => this.learn(update));
    this.mine = recall();
    this.slider = $("training").firstChild;
    this.slider.oninput = () => this.show();
    this.slider.onchange = () => restart();
    $("train").onclick = () => (this.school.open ? this.stop() : this.choose());
    $("start").onclick = (e) => e.target.value && this.start(e.target.value);
    this.fill(saved.brains.length - 1);
  }

  /** The slider has a stop for every saved brain, and one for the brain trained here. */
  fill(at) {
    this.slider.max = this.saved.brains.length - 1 + (this.mine ? 1 : 0);
    this.slider.value = at;
    this.show();
  }

  get stage() {
    return +this.slider.value;
  }

  get brain() {
    return this.saved.brains[this.stage] ?? this.mine.state.subarray(0, this.genes);
  }

  show() {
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
    [this.curve, this.life, this.best] = [[], 0, 0];
    this.fresh = true;
    this.slider.disabled = true;
    $("train").textContent = "Stop";
    $("curve").hidden = false;
    this.school.begin(own ? this.mine.state : from === "here" ? this.brain : undefined);
  }

  /** One update later. */
  learn({ state, steps, life }) {
    this.steps += steps;
    this.life += (this.life ? SMOOTH : 1) * (life - this.life);
    this.curve.push([this.steps, this.life]);
    this.mine = { steps: this.steps, life: this.life, state };
    if (this.fresh) this.restart(state.subarray(0, this.genes));
    this.fresh = false;
    this.teach(state.subarray(0, this.genes), NEWCOMERS);
    this.write(this.steps / 1e6, "steps");
    this.draw();
    if (this.curve.length % 10 === 0) keep(this.mine);
  }

  stop() {
    this.school.close();
    $("train").textContent = "Train";
    this.slider.disabled = false;
    if (!this.curve.length) return;
    keep(this.mine);
    this.teach(this.mine.state.subarray(0, this.genes), 0);
    this.fill(this.saved.brains.length);
  }

  /** How long a life lasts, over the steps taken here. */
  draw() {
    const [g, wide, high] = ready($("curve"));
    const [first, last] = [this.curve[0][0], this.curve.at(-1)[0]];
    const top = Math.max(600, ...this.curve.map((p) => p[1])) * 1.1;
    const x = (s) => 10 + ((s - first) / Math.max(1, last - first)) * (wide - 24);
    const y = (v) => high - 10 - (v / top) * (high - 44);
    g.clearRect(0, 0, wide, high);
    g.fillStyle = "#ffffff";
    g.font = "600 13px Inter, system-ui, sans-serif";
    g.fillText(`Life ${Math.round(this.life)} ticks`, 10, 20);
    g.strokeStyle = "rgb(255 255 255 / 0.3)";
    g.beginPath();
    g.moveTo(10, y(0));
    g.lineTo(wide - 10, y(0));
    g.stroke();
    Object.assign(g, { strokeStyle: "#ffd166", fillStyle: "#ffd166", lineWidth: 2, lineJoin: "round" });
    g.beginPath();
    const every = Math.ceil(this.curve.length / 300);
    this.curve.forEach(([s, v], k) => (k % every === 0 || k === this.curve.length - 1) && g.lineTo(x(s), y(v)));
    g.stroke();
    g.beginPath();
    g.arc(x(last), y(this.life), 4, 0, 7);
    g.fill();
  }
}
