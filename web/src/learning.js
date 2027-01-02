// What people have learned: who lands on the island, trained or not, what that changed in how they live, and the way to
// the training. The numbers were counted by `isosim learned` on islands that are the same for every brain.

import { el } from "./dom.js";
import { TRAINED, UNTRAINED } from "./groups.js";
import { DEATHS, MOMENTS } from "./names.js";

const SURE = 2; // standard errors by which two numbers have to differ
const EACH = 24; // numbers for each side, as in `sides` of the engine
/** What is told of each side, and which of its numbers that is. */
const SIDE = { Landed: 0, "Alive now": 1, Born: 2, "Grew up": 3, Died: 4, "Died of thirst": 8 + DEATHS.indexOf("thirst"), "Died of hunger": 5, "Huts built": 6, "Gifts of food": 7 };
/** What was counted, and what people do in a need, in three words. */
const LIVED = { "People alive for every 100 who landed": "Alive, per 100 landed", "Starved, of every 100 who lived there": "Starved, per 100", "Huts built by every 100": "Huts, per 100", "Children who grew up": "Children raised", "Gifts of food by each person": "Gifts each", "Villages with a store": "Villages" };
/** What would be misread without a word more. */
const NOTES = { "Starved, per 100": "before, thirst came first" };
const REACTS = ["Hungry: eats", "Thirsty: drinks", "Tired: sleeps", "Freezing: seeks fire", "Hungry child: feeds it", "Hungry stranger: shares"];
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
    const all = [["none", "None", ""], ...saved.steps.map((steps, k) => [String(k), `${Math.round(steps)}M`, ""])];
    if (mine) all.push([String(saved.steps.length), "Yours", ""]);
    return [...all, ["both", "Both", ""]];
  }

  /** Who is on the island. */
  get now() {
    const { at, untrained } = this.training.who;
    return NOBODY[untrained] || String(at);
  }

  tell() {
    const picked = (this.picked ??= this.now);
    const pick = (key) => () => ((this.picked = key), this.tell());
    const chips = this.choices.map(([key, name, more]) => el("button", { "aria-pressed": String(key === picked), onclick: pick(key) }, name, more && el("small", {}, more)));
    this.who.replaceChildren(
      el("h2", {}, "Moments of practice"),
      el("div", { class: "pick", role: "group", "aria-label": "How many moments they learned from" }, ...chips),
      picked === this.now ? el("p", {}, "On the island now.") : el("button", { class: "main wide", onclick: () => this.land() }, "Land them here"),
    );
    this.sides();
    this.counted(picked);
    this.end.replaceChildren(el("button", { class: "wide", onclick: () => this.act.train() }, "Train them"));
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
      el("h2", {}, "So far"),
      el("table", {}, row(["", head("Trained", TRAINED), head("Untrained", UNTRAINED)], "th"), ...Object.entries(SIDE).map(([name, k]) => row([name, ...both.map((side) => String(side[k]))], "td"))),
    );
  }

  /** What was counted for a brain, beside people who never learned anything. */
  counted(picked) {
    const { learned, found, training } = this;
    if (picked === "both") return found.replaceChildren(el("p", {}, "Trained and untrained, side by side."));
    if (!learned || +picked >= training.saved.steps.length) return found.replaceChildren(el("p", {}, "Not measured yet. Land them and watch."));
    const at = picked === "none" ? 0 : +picked + 1;
    const plain = (v) => (v >= 10 || v === 0 ? String(Math.round(v)) : v.toFixed(1));
    const row = (name, mean, say, close) => {
      const most = Math.max(...mean, 1e-6);
      const bars = mean.map((v, k) => el("i", { class: k === at ? "on" : undefined, style: `height: ${Math.max(4, (100 * v) / most)}%` }));
      const text = at === 0 ? say(mean[0]) : `${say(mean[0])} → ${say(mean[at])}`;
      return el("li", {}, el("span", {}, name, NOTES[name] && at > 0 && el("small", {}, NOTES[name])), el("b", {}, text, close && at > 0 && el("small", {}, "no clear change")), el("span", { class: "bars", "aria-hidden": "true" }, ...bars));
    };
    const close = ({ mean, error }) => Math.abs(mean[at] - mean[0]) <= SURE * Math.hypot(error[at], error[0]);
    found.replaceChildren(
      el("h2", {}, at === 0 ? "Without practice" : "What practice changed"),
      el("ul", { class: "changed" }, ...learned.counts.map((c) => row(LIVED[c.name] ?? c.name, c.mean, plain, close(c)))),
      el("h2", {}, "How they react"),
      el("ul", { class: "changed" }, ...learned.habits.map(({ moment, after }) => row(REACTS[moment] ?? `${MOMENTS[moment][0]}: ${MOMENTS[moment][1]}`, after, (v) => `${Math.round(v)}%`))),
      el("details", {}, el("summary", {}, "How we know"), el("p", {}, `Counted over a year on the same ${learned.islands} islands. Bars run from no practice to the most. Without practice thirst kills before hunger does.`)),
    );
  }
}
