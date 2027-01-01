// What people have learned: who lands on the island, trained or not, what that changed in how they live, and the way to
// the training. The numbers were counted by `isosim learned` on islands that are the same for every brain.

import { el } from "./dom.js";
import { TRAINED, UNTRAINED } from "./groups.js";
import { DEATHS, MOMENTS } from "./names.js";

const SURE = 2; // standard errors by which two numbers have to differ
const EACH = 24; // numbers for each side, as in `sides` of the engine
/** What is told of each side, and which of its numbers that is. */
const SIDE = { Landed: 0, "Alive now": 1, Born: 2, "Grew up": 3, Died: 4, "Died of thirst": 8 + DEATHS.indexOf("thirst"), "Died of hunger": 5, "Huts built": 6, "Gifts of food": 7 };
const NOBODY = { 0: "", 1: "both", 2: "none" }; // by how many never learned anything

export class Learning {
  /** `training`: who lands now, and the brains there are. `learned`: data/learned.json, or null where it is about other
   * brains. `act`: land() begins the island anew, train() opens the training. */
  constructor(box, training, learned, act) {
    Object.assign(this, { box, training, learned, act, picked: null, both: null });
    this.box.replaceChildren((this.who = el("div")), (this.live = el("div")), (this.found = el("div")), (this.end = el("div")));
  }

  /** Those who can land: a key, a name and what stands under it. */
  get choices() {
    const { saved, mine } = this.training;
    const all = [["none", "Nothing", "never trained"], ...saved.steps.map((steps, k) => [String(k), `${+steps.toFixed(1)} million`, "moments"])];
    if (mine) all.push([String(saved.steps.length), "Yours", `${+(mine.steps / 1e6).toFixed(1)} million`]);
    return [...all, ["both", "Both", "side by side"]];
  }

  /** Who is on the island. */
  get now() {
    const { at, untrained } = this.training.who;
    return NOBODY[untrained] || String(at);
  }

  tell() {
    const picked = (this.picked ??= this.now);
    const pick = (key) => () => ((this.picked = key), this.tell());
    const chips = this.choices.map(([key, name, more]) => el("button", { "aria-pressed": String(key === picked), onclick: pick(key) }, name, el("small", {}, more)));
    this.who.replaceChildren(
      el("h2", {}, "How much they have learned from"),
      el("div", { class: "pick", role: "group", "aria-label": "How much they have learned from" }, ...chips),
      picked === this.now ? el("p", {}, "These are the people on the island now.") : el("button", { class: "main wide", onclick: () => this.land() }, "Let them land on this island"),
    );
    this.sides();
    this.counted(picked);
    this.end.replaceChildren(el("button", { class: "wide", onclick: () => this.act.train() }, "Train them further"));
  }

  land() {
    const { training, picked } = this;
    const at = +picked >= 0 ? +picked : training.who.at;
    training.fill(at, picked === "none" ? 2 : picked === "both" ? 1 : 0);
    this.act.land();
  }

  /** How both sides fare on this island, for as long as they share it. */
  hear(numbers) {
    this.both = numbers && [0, 1].map((side) => numbers.slice(side * EACH, (side + 1) * EACH));
  }

  sides() {
    const { both } = this;
    this.live.hidden = !both || this.now !== "both" || this.picked !== "both";
    if (this.live.hidden) return;
    const row = (cells, tag) => el("tr", {}, ...cells.map((cell, k) => el(k ? tag : "th", {}, cell)));
    const head = (name, colour) => el("span", { class: "dot", style: `--group: ${colour}` }, name);
    this.live.replaceChildren(
      el("h2", {}, "On this island so far"),
      el("table", {}, row(["", head("Trained", TRAINED), head("Never trained", UNTRAINED)], "th"), ...Object.entries(SIDE).map(([name, k]) => row([name, ...both.map((side) => String(side[k]))], "td"))),
      el("p", {}, "A child takes after both its parents, so it can have some of each."),
    );
  }

  /** What was counted for a brain, beside people who never learned anything. */
  counted(picked) {
    const { learned, found, training } = this;
    if (picked === "both") return found.replaceChildren(el("p", {}, "Every other band that lands has never learned anything. The colour of their clothes tells who is who."));
    if (!learned || +picked >= training.saved.steps.length) return found.replaceChildren(el("p", {}, "What this training changed has not been counted. Let them land and watch, or compare them in the training."));
    const at = picked === "none" ? 0 : +picked + 1;
    const plain = (v) => (v >= 10 || v === 0 ? String(Math.round(v)) : v.toFixed(1));
    const row = (name, mean, say, close) => {
      const most = Math.max(...mean, 1e-6);
      const bars = mean.map((v, k) => el("i", { class: k === at ? "on" : undefined, style: `height: ${Math.max(4, (100 * v) / most)}%` }));
      const text = at === 0 ? say(mean[0]) : `${say(mean[0])} → ${say(mean[at])}`;
      return el("li", {}, el("span", {}, name), el("b", {}, text, close && at > 0 && el("small", {}, "too close to call")), el("span", { class: "bars", "aria-hidden": "true" }, ...bars));
    };
    const close = ({ mean, error }) => Math.abs(mean[at] - mean[0]) <= SURE * Math.hypot(error[at], error[0]);
    found.replaceChildren(
      el("h2", {}, at === 0 ? "How people live who never learned anything" : "What learning changed"),
      el("ul", { class: "changed" }, ...learned.counts.map((c) => row(c.name, c.mean, plain, close(c)))),
      el("p", {}, "Few starve who never learned anything, because thirst or other people kill most of them first."),
      el("h2", {}, "What they do in a need"),
      el("ul", { class: "changed" }, ...learned.habits.map(({ moment, after }) => row(`${MOMENTS[moment][0]}: ${MOMENTS[moment][1]}`, after, (v) => `${Math.round(v)}%`))),
      el("p", {}, `Counted on ${learned.islands} islands, the same for every brain, over one year. The bars go from never trained to the longest training.`),
    );
  }
}
