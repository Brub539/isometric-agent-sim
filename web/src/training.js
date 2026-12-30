// Training on the page, in phases that one steers: set up, live, learn, compare, and round again. The islands
// and the brains are real; this only starts, stops, shows and keeps.

import { el, ready, theme } from "./dom.js";
import { Keepsake } from "./keepsake.js";
import { LIFE_YEAR, MOMENTS } from "./names.js";
import { Contest, School } from "./school.js";
import { Islands, drawSmall, picture, readGlance } from "./small.js";
import { number } from "./theme.js";
import { write } from "./charts.js";

const $ = (id) => document.getElementById(id);
const PHASES = { setup: "Set up", live: "Live", learn: "Learn", compare: "Compare" };
const GLANCE = 250; // milliseconds between two looks at all islands
const SAVES = 8000; // and between two times that the state is stored
const SETTLES = 8; // rounds before the length of a life says anything, since all have just landed
const FLAT = 480; // pixels of height up to which the islands stand beside the rest, as in style.css
const LEFT = 150; // pixels below the islands, at least
const READS = 5000; // for which a phase is shown before the next one comes by itself
const SHOWN = 5; // moments, at most
const ASKED = 6; // people who have to be asked before an answer counts

/** What can be set, what each choice means, and what it is at first. */
const SETTINGS = {
  islands: { title: "Islands at once", choices: { 8: "8", 16: "16", 32: "32" }, first: "16" },
  winters: { title: "Winters", choices: { 0.3: "Grow harder", 1: "Hard at once" }, first: "0.3" },
  length: { title: "Compare after", choices: { 60: "1 min", 300: "5 min", 0: "When I say" }, first: "60" },
  auto: { title: "Next phase", choices: { "": "When I press", yes: "By itself" }, first: "" },
};

const button = (text, onclick, kind) => el("button", { onclick, class: kind }, text);

export class Training {
  /**
   * `saved`: { steps, brains } from the page. `restart()` begins a new island with the brain of the slider;
   * `enter(story)` shows one island as it is, and `leave()` goes back from there; `show(open)` opens and
   * closes the training.
   */
  constructor(engine, wasm, saved, { restart, enter, show }) {
    Object.assign(this, { wasm, saved, restart, enter, show, phase: "setup", from: "nothing" });
    this.genes = engine.calls.genes_each();
    this.keepsake = new Keepsake(engine.calls.state_each());
    this.mine = this.keepsake.read("mine"); // the brain that was kept last
    this.before = this.keepsake.read("before"); // and the one before it
    const open = this.keepsake.read("open"); // a training that never came to an end
    this.open = open?.steps > (this.mine?.steps ?? 0) ? open : null;
    this.settings = { ...Object.fromEntries(Object.entries(SETTINGS).map(([key, s]) => [key, s.first])), ...this.keepsake.read("settings") };
    this.school = new School(wasm, {
      ends: (round) => this.round(round),
      glance: (k, list) => this.islands.hear(k, list, this.school.teachers),
      hired: () => {
        this.islands.renew();
        if (this.asking) this.pause((this.asking = false)); // nobody is left to answer
      },
      trouble: (left, why) => this.trouble(left, why),
    });
    this.islands = new Islands((k, n) =>
      this.school.ask(k, "ground", n, (told) => told.ground && this.islands.ground(k, told.number, told.ground)),
    );
    this.slider = $("training").firstChild;
    this.slider.oninput = () => this.label();
    this.slider.onchange = () => restart();
    $("train").onclick = () => this.go(this.phase);
    $("leave").onclick = () => this.close();
    $("islands").onclick = (e) => this.visit(e);
    $("phases").replaceChildren(...Object.entries(PHASES).map(([key, name]) => el("li", { "data-phase": key }, name)));
    addEventListener("pagehide", () => this.store());
    document.addEventListener("visibilitychange", () => (document.hidden ? this.store() : this.stayAwake()));
    this.fill(this.mine ? saved.brains.length : saved.brains.length - 1);
    this.from = this.open ? "open" : this.mine ? "mine" : "nothing";
  }

  // The slider over what was trained before, on the island.

  /** It has a stop for every saved brain, and one for the brain trained here. */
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
    $("training").lastChild.textContent = `${+steps.toFixed(1)}M steps${this.stage < this.saved.steps.length ? "" : ", yours"}`;
  }

  // Phases.

  /** Goes to a phase and shows it. */
  go(phase) {
    Object.assign(this, { phase, since: performance.now() });
    this.show(true);
    for (const li of $("phases").children) li.setAttribute("aria-current", String(li.dataset.phase === phase));
    for (const key of Object.keys(PHASES)) $(`${key}-phase`).hidden = key !== phase;
    this.say("");
    this[phase]();
  }

  acts(...buttons) {
    $("acts").replaceChildren(...buttons.filter(Boolean));
  }

  /** A core stopped, and why, so that somebody can tell. */
  trouble(left, why) {
    if (left) this.say(`One core stopped (${why}). Going on with ${left}.`);
    else if (!this.school.crew.alone) this.say(`The last core stopped (${why}). Going on more slowly.`);
    else {
      this.say(`Training stopped: ${why}. What they learned is kept.`);
      this.acts(button("Go on", () => this.begin(), "main"));
    }
  }

  say(text) {
    $("word").textContent = text;
  }

  close() {
    clearTimeout(this.timer);
    this.school.pause(true);
    this.store();
    if (this.contest) {
      this.contest.close();
      Object.assign(this, { contest: null, pairs: null, phase: "learn" });
    }
    this.show(false);
    this.restart();
  }

  /** Whatever comes next by itself, if that was asked for. */
  byItself(next) {
    clearTimeout(this.timer);
    if (this.settings.auto) this.timer = setTimeout(next, READS);
  }

  setup() {
    clearTimeout(this.timer);
    const at = (steps) => `${+(steps / 1e6).toFixed(1)}M steps`;
    const from = {
      nothing: ["Nothing", "Untrained"],
      open: this.open && ["Unfinished", at(this.open.steps)],
      mine: this.mine && ["Yours", at(this.mine.steps)],
      before: this.before && ["One before", at(this.before.steps)],
      saved: ["Computer's", at(this.saved.steps.at(-1) * 1e6)],
    };
    if (!from[this.from]) this.from = "nothing";
    const pick = (title, choices, chosen, choose) =>
      el("fieldset", {}, el("legend", {}, title), el("div", { style: `--across: ${choices.length === 4 ? 2 : Math.min(3, choices.length)}` }, ...choices.map(([key, name, more]) => {
        const b = button(name, () => (choose(key), this.setup()));
        b.setAttribute("aria-pressed", String(key === chosen));
        if (more) b.append(el("small", {}, more));
        return b;
      })));
    $("setup-phase").replaceChildren(
      pick("Begin with", Object.entries(from).filter(([, v]) => v).map(([key, v]) => [key, ...v]), this.from, (key) => (this.from = key)),
      ...Object.entries(SETTINGS).map(([key, { title, choices }]) =>
        pick(title, Object.entries(choices).sort((a, b) => (+a[0] || 1e9) - (+b[0] || 1e9)), this.settings[key], (value) => {
          this.settings[key] = value;
          this.keepsake.write("settings", this.settings);
        }),
      ),
    );
    if (!this.keepsake.works) this.say("This page can't store anything, so what you train is gone when you close it.");
    this.acts(button("Start", () => this.start(), "main"));
  }

  start() {
    const { from } = this;
    const begun = from === "nothing" ? null : from === "saved" ? { state: this.saved.brains.at(-1), steps: this.saved.steps.at(-1) * 1e6 } : this[from];
    this.last = { state: begun?.state, steps: begun?.steps ?? 0 }; // what the next brain is compared with
    this.now = { ...this.last };
    this.begin();
  }

  /** Islands for the brain of now, and a new stretch of training. */
  begin() {
    const { islands, winters } = this.settings;
    Object.assign(this, { taught: 0, rounds: 0, halted: false, deaths: null, life: null, pace: null, curve: [] });
    this.islands.cells.clear();
    this.school.begin({ from: this.now.state, islands: +islands, winters: +winters });
    this.stayAwake();
    this.go("live");
  }

  live() {
    clearTimeout(this.timer);
    if (!this.school.open) return this.begin();
    this.pause(this.halted ?? false);
    this.stats();
  }

  pause(on) {
    this.school.pause(on);
    if (this.phase !== "live") return;
    const ask = button("What did they learn?", () => this.go("learn"), "main");
    ask.disabled = !this.rounds; // nothing yet
    this.acts(button(on ? "Go on" : "Pause", () => (this.halted = !on, this.pause(!on))), ask);
  }

  /** A round is over, and something was learned from it. */
  round({ state, lived, deaths, took, teachers }) {
    const steps = this.now.steps + lived;
    this.now = { state, steps };
    this.taught += took / 1000;
    const calm = (was, is, share) => (was ? was + share * (is - was) : is);
    this.pace = calm(this.pace, (lived / took) * 1000, 0.2);
    this.deaths = calm(this.deaths, deaths / lived, 0.1);
    this.life = 1 / this.deaths / LIFE_YEAR;
    if (++this.rounds > SETTLES) this.curve.push(this.life);
    this.teachers = teachers;
    if (performance.now() - (this.stored ?? 0) > SAVES) this.store();
    if (this.phase !== "live") return;
    this.stats();
    if (this.rounds === 1) this.pause(this.school.paused);
    const { length } = this.settings;
    if (+length && this.taught > +length) this.go("learn");
  }

  stats() {
    const say = (value, what) => el("p", {}, el("b", {}, value), what);
    const { pace, life, teachers, now } = this;
    const hard = now.state?.length > this.genes ? now.state.at(-1) : +this.settings.winters;
    $("stats").replaceChildren(
      say(`${(now.steps / 1e6).toFixed(1)}M`, "steps"),
      say(pace ? `${number(pace)}/s` : "…", `on ${teachers ?? "…"} core${teachers === 1 ? "" : "s"}`),
      say(life ? life.toFixed(0) : "…", "years in a life"),
      say(`${Math.round(hard * 100)}%`, "of a full winter"),
    );
  }

  /** Called with every picture of the page while the training is open. */
  draw(ms) {
    if (this.phase === "live") {
      if (ms - (this.glanced ?? 0) > GLANCE && !this.school.paused) {
        this.glanced = ms;
        this.school.glance();
      }
      const box = $("islands");
      const room = Math.max(120, box.parentElement.clientHeight - (innerHeight > FLAT ? LEFT : 16));
      if (!box.clientWidth) return;
      this.layout = this.islands.layout(box.clientWidth, room);
      box.style.height = `${this.layout.high}px`;
      this.islands.draw(ready(box)[0], this.layout, theme());
      this.line(...ready($("curve")));
    }
    if (this.phase === "compare" && this.pairs) this.drawPairs(...ready($("pairs")));
  }

  /** How long a life lasts, round by round. */
  line(g, wide, high) {
    const { curve } = this;
    if (!curve || curve.length < 2) return;
    const colours = theme();
    const top = Math.max(10, ...curve) * 1.15;
    const x = (k) => (k / (curve.length - 1)) * (wide - 2) + 1;
    const y = (life) => high - 1 - (life / top) * (high - 2);
    g.beginPath();
    curve.forEach((life, k) => g.lineTo(x(k), y(life)));
    Object.assign(g, { strokeStyle: colours.series[0], lineWidth: 2, lineJoin: "round" });
    g.stroke();
    g.lineTo(x(curve.length - 1), high);
    g.lineTo(0, high);
    g.globalAlpha = 0.12;
    g.fillStyle = colours.series[0];
    g.fill();
    g.globalAlpha = 1;
  }

  /** One island from close by, as it is at this moment. The others wait. */
  async visit(e) {
    const cell = this.islands.under(e.offsetX, e.offsetY, this.layout);
    if (!cell) return;
    this.school.pause((this.asking = true));
    this.school.ask(cell.k, "story", cell.slot, (told) => {
      this.asking = false;
      this.enter(told, () => this.go("live"));
    });
  }

  // What changed.

  learn() {
    if (!this.school.open) return this.go("compare"); // they have gone home already
    this.school.pause(true);
    this.store();
    this.acts(button("Train on", () => this.go("live")), button("Compare", () => this.go("compare"), "main"));
    $("moments").replaceChildren(el("li", {}, "Asking them…"));
    const both = new Float32Array(2 * this.genes);
    both.set(this.earlier);
    both.set(this.now.state.subarray(0, this.genes), this.genes);
    this.school.answers(both, (sums) => {
      if (this.phase !== "learn") return;
      this.answers(sums);
      this.byItself(() => this.go("compare"));
    });
  }

  /** The genes of the brain that this stretch began with. */
  get earlier() {
    return this.last.state?.subarray(0, this.genes) ?? this.saved.brains[0];
  }

  /** What they do in moments that ask for something, before and now. What changed most comes first. */
  answers(sums) {
    const all = MOMENTS.map(([when, what], k) => {
      const [, was, , is, asked] = sums.slice(k * 5, k * 5 + 5);
      return { when, what, was: was / asked, is: is / asked, asked };
    });
    const most = all.filter((m) => m.asked >= ASKED).toSorted((a, b) => Math.abs(b.is - b.was) - Math.abs(a.is - a.was)).slice(0, SHOWN);
    const percent = (v) => `${Math.round(v * 100)}%`;
    const bar = (share, kind) => el("i", { class: kind, style: `width: ${100 * share}%` });
    $("moments").replaceChildren(
      ...most.map(({ when, what, was, is }) => el("li", {}, el("b", {}, `${percent(was)} → ${percent(is)}`), el("span", {}, when), el("p", {}, what), bar(was, "was"), bar(is, "is"))),
    );
  }

  // The new brain against the one before, on the same islands.

  compare() {
    clearTimeout(this.timer);
    const { teachers } = this;
    this.school.close(); // a phone may not have the room for both
    this.pairs = Array.from({ length: 8 }, () => [{}, {}]);
    this.result = null;
    this.verdict("Both live on the same 8 new islands, for two years with full winters. The brain before is on the left, the new one on the right.");
    this.acts(button("Skip", () => this.settle(true)));
    const seen = ({ island, side, ground, glance, share }) => {
      const one = this.pairs[island][side];
      if (ground) one.land = picture(ground);
      if (glance) one.glance = readGlance(glance);
      if (share !== undefined) one.share = share;
    };
    const lost = () => (this.settle(true), this.say("There was no room to compare. The new brain is kept."));
    this.contest = new Contest(this.wasm, [this.earlier.slice(), this.now.state.slice(0, this.genes)], { seen, over: (lived) => this.judge(lived), lost }, Math.max(1, teachers ?? 1));
  }

  verdict(text, value) {
    $("verdict").replaceChildren(...(value ? [el("b", {}, value)] : []), el("p", {}, text));
  }

  /** Better or worse only if the difference is more than chance would make it: two standard errors. */
  judge(lived) {
    const mean = (all) => all.reduce((a, b) => a + b) / all.length;
    const [was, is] = [0, 1].map((side) => mean(lived.map((pair) => pair[side])));
    const gains = lived.map((pair) => pair[1] - pair[0]);
    const gain = mean(gains);
    const error = Math.sqrt(mean(gains.map((v) => (v - gain) ** 2)) / (gains.length - 1));
    const sure = Math.abs(gain) > 2 * error;
    const of = (v) => Math.round(v * 100);
    const text = !sure ? "Too close to call." : gain > 0 ? "The new brain keeps more people alive." : "The new brain does worse.";
    this.result = { worse: sure && gain < 0 };
    this.verdict(`${text} So many are alive on average over two years, for every 100 who landed.`, `${of(was)} → ${of(is)}`);
    const [go, back] = [() => this.settle(true), () => this.settle(false)];
    this.acts(button("Go back", back, this.result.worse && "main"), button("Keep it, go on", go, !this.result.worse && "main"));
    this.byItself(this.result.worse ? back : go);
  }

  /** Keeps the new brain, or goes back to the one before. Then training goes on from there. */
  settle(keep) {
    clearTimeout(this.timer);
    this.contest?.close();
    this.contest = this.pairs = null;
    if (keep) {
      this.before = this.last.state?.length > this.genes ? this.last : this.before;
      this.mine = this.now;
      this.keepsake.write("before", this.before);
      this.keepsake.write("mine", this.mine);
      this.last = this.now;
      this.from = "mine";
    } else {
      this.now = { ...this.last };
      this.from = this.mine ? "mine" : "nothing";
    }
    this.keepsake.write("open", (this.open = null));
    this.fill(this.mine ? this.saved.brains.length : this.stage);
    if (this.settings.auto) this.begin();
    else this.go("setup");
  }

  drawPairs(g, wide, high) {
    const colours = theme();
    const [across, down] = wide > high ? [4, 2] : [2, 4];
    const [w, h] = [wide / across, high / down];
    const side = Math.min((w - 18) / 2, h - 22);
    if (side < 1) return;
    this.pairs.forEach((pair, n) => {
      const x = (n % across) * w + (w - 2 * side - 6) / 2;
      const y = Math.floor(n / across) * h;
      pair.forEach((one, k) => {
        const left = x + k * (side + 6);
        drawSmall(g, left, y, side, { ...one, dim: one.glance?.alive === 0 ? 1 : 0 });
        const better = pair[k].share > pair[1 - k].share;
        const text = one.share === undefined ? `${one.glance?.alive ?? ""}` : `${Math.round(one.share * 100)}`;
        write(g, text, left + side / 2, y + side + 13, { colour: better ? colours.ink : colours.soft, font: better ? "bold" : "", align: "center" });
      });
    });
  }

  // So that nothing is lost.

  store() {
    if (!this.now?.state || this.now.state.length <= this.genes || !this.school.open) return;
    this.stored = performance.now();
    this.keepsake.write("open", this.now);
  }

  /** A phone that locks itself stops the training, so ask it not to while one runs. It may refuse. */
  async stayAwake() {
    try {
      if (this.school.open && !this.school.paused) this.lock = await navigator.wakeLock?.request("screen");
    } catch {
      // Then training waits while the phone is locked, and goes on after that.
    }
  }
}
