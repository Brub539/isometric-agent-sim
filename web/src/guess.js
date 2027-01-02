// A guess before winter: which village keeps most of its people alive. It is offered on the day before, and answered when the
// winter is over. Who is counted is settled with the guess, by name, so that neither births nor whoever moves in change it.
// The island knows nothing of it.

import { village } from "./calling.js";
import { el } from "./dom.js";
import { DAY, DEATHS, LIFE_YEAR, YEAR } from "./names.js";
import { clanSign } from "./signs.js";
import { MEAL_A_DAY } from "./village.js";

const WINTER = [0.625 * YEAR, 0.875 * YEAR]; // ticks of the year, as in the engine
const ASKS = WINTER[0] - DAY + 200; // from when on it is offered: noon of the last day before it
const MOST = 4; // villages to choose from
const OLD = 50; // years: in winter four in ten of them die, and of all others one in seven
const FEWEST = 8; // people that a village needs, so that one death doesn't settle it
const CALLED = { age: "old age", people: "killed by others", animals: "killed by animals" }; // what reads badly alone
const KEEP = "isosim guess"; // under which it is kept how often one was right

/** Which winter it is that comes next, or is there, and how much of its year has passed. */
const winterOf = (tick) => [Math.floor(tick / YEAR), tick % YEAR];

/**
 * The larger villages by now: [{ number, name, tile, people: Set of uids }]. `last`: the village that everybody was of last,
 * which is kept up here, since a camp at the edge of a village belongs to it in one look and not in the next.
 */
function villagesOf(now, last) {
  const all = new Map();
  for (let i = 0; i < now.energy.length; i++) {
    if (now.energy[i] <= 0) continue;
    const uid = now.uid[i];
    if (now.village?.[i] >= 0) last.set(uid, now.village[i]);
    if (last.has(uid)) all.set(last.get(uid), (all.get(last.get(uid)) ?? new Set()).add(uid));
  }
  const tile = (number) => now.villages?.tile[now.villages.number.indexOf(number)];
  return [...all]
    .filter(([number, people]) => people.size >= FEWEST && tile(number) >= 0)
    .sort(([, a], [, b]) => b.size - a.size)
    .slice(0, MOST)
    .map(([number, people]) => ({ number, name: village(number), tile: tile(number), people, ...clues(now, tile(number), people) }));
}

/** What one can go by: days that the food in the store lasts them all, and how many are old. */
function clues(now, tile, people) {
  let old = 0;
  for (let i = 0; i < now.energy.length; i++) old += now.energy[i] > 0 && people.has(now.uid[i]) && now.age[i] >= OLD * LIFE_YEAR;
  return { food: (now.pile?.[tile] ?? 0) / (MEAL_A_DAY * people.size), old };
}

/** What most of these died of: how many, and the number of it, or nothing. */
function mostly(causes) {
  const count = new Map();
  for (const cause of causes) if (DEATHS[cause]) count.set(cause, (count.get(cause) ?? 0) + 1);
  return [...count].reduce((a, b) => (b[1] > a[1] ? b : a), [0, 0]);
}

export class Guess {
  /**
   * `card`: what it writes into. `act`: now(), free(), colour(tile) of a village, clan(number) of one, cause(uid) of a death, over(tiles) to look at all of
   * them, back(words) to where one was, and left() where one stays.
   */
  constructor(card, act) {
    Object.assign(this, { card, act, on: true });
    this.begin();
  }

  /** Call for every new island. `known`: a name for it, so that no winter counts twice. */
  begin(known = null) {
    Object.assign(this, { known, state: null, all: [], mine: null, year: null, done: new Set(), last: new Map() });
    this.hide();
  }

  /** Whether its card is open, and not only offered. */
  get open() {
    return !this.card.hidden && this.card.classList.contains("told");
  }

  step() {
    const now = this.act.now();
    if (now.tick !== this.seen) this.turn(now);
    const wants = this.on && this.state && this.state !== "waits" && this.act.free();
    if (!wants) {
      if (this.open) this.act.left(); // one went on to something else
      return this.hide();
    }
    if (this.card.hidden) this.offer();
  }

  /** What the time of the year makes of it: asks, waits, is told, or nothing. */
  turn(now) {
    this.seen = now.tick;
    const [year, tick] = winterOf(now.tick);
    if (this.mine !== null) {
      if (this.state === "waits" && (year > this.year || tick >= WINTER[1])) this.count(now);
      return;
    }
    const asks = this.on && !this.done.has(year) && tick >= ASKS && tick < WINTER[0];
    if (!asks && this.open && this.state === "asks") this.act.back("Winter has begun.");
    this.state = null;
    if (!asks) return;
    // Who is of which village is settled when one reads the question.
    if (!this.open) this.all = villagesOf(now, this.last).map((one) => ({ ...one, clan: this.act.clan(one.number), colour: this.act.colour(one.tile) }));
    if (this.all.length > 1) Object.assign(this, { year, state: "asks" });
  }

  /** Winter is over: who of those who lived then is alive. */
  count(now) {
    const alive = new Set();
    for (let i = 0; i < now.energy.length; i++) if (now.energy[i] > 0) alive.add(now.uid[i]);
    for (const one of this.all) one.live = [...one.people].filter((uid) => alive.has(uid)).length;
    for (const one of this.all) one.took = mostly([...one.people].filter((uid) => !alive.has(uid)).map(this.act.cause));
    const share = (one) => one.live / one.people.size;
    const best = Math.max(...this.all.map(share));
    this.all.sort((a, b) => share(b) - share(a));
    for (const one of this.all) one.best = share(one) === best;
    Object.assign(this, { state: "over", right: this.all.find(({ number }) => number === this.mine).best });
    this.score = this.keep(this.right);
  }

  /** Counts a winter of an island once. How often one was right, of how many, or null where nothing can be kept. */
  keep(right) {
    try {
      const all = JSON.parse(localStorage.getItem(KEEP)) ?? {};
      all[`${this.known} ${this.year}`] ??= right ? 1 : 0;
      localStorage.setItem(KEEP, JSON.stringify(all));
      const won = Object.values(all);
      return [won.reduce((a, b) => a + b, 0), won.length];
    } catch {
      return null;
    }
  }

  banner({ clan, colour }, size) {
    const box = el("i", { class: "banner" });
    box.innerHTML = clanSign(clan, colour, size);
    return box;
  }

  offer() {
    const over = this.state === "over";
    const [title, about] = over ? ["Winter is over", "See if you were right"] : ["Guess before winter", "Which village comes through best?"];
    const first = over ? this.all.find(({ number }) => number === this.mine) : this.all[0];
    this.put("offer", el("button", { onclick: () => this.show() }, this.banner(first, 34), el("span", {}, el("b", {}, title), el("small", {}, about)), el("i", { class: "go", "aria-hidden": "true" }, "›")));
  }

  /** The question, or what came of it. */
  show() {
    this.act.over(this.all.map(({ tile }) => tile));
    if (this.state === "over") return this.tell();
    this.put(
      "panel told",
      el("h1", {}, "Which village will keep most of its people?"),
      el("p", {}, "Winter begins tonight. It goes by share, so small ones can win."),
      el("div", { class: "villages" }, ...this.all.map((one) => el("button", { onclick: () => this.choose(one) }, this.banner(one, 30), el("b", {}, one.name), el("small", {}, `${one.people.size} people`), el("p", {}, `Food for ${one.food.toFixed(1)} days, ${one.old || "nobody"} over ${OLD}`)))),
      el("button", { class: "later", onclick: () => this.skip() }, "Not now"),
      el("p", { class: "note" }, "Your guess changes nothing on the island."),
    );
  }

  choose({ number, name }) {
    Object.assign(this, { mine: number, state: "waits" });
    this.hide();
    this.act.back(`You guessed ${name}. Winter begins tonight.`);
  }

  skip() {
    this.done.add(this.year);
    this.state = null;
    this.hide();
    this.act.back();
  }

  tell() {
    const mine = this.all.find((one) => one.number === this.mine);
    const winner = this.all[0];
    this.put(
      "panel told",
      el("h1", {}, this.right ? `You were right: ${mine.name}` : `${winner.name} did best`),
      el("p", {}, this.right ? "No village kept a larger share of its people." : `You had guessed ${mine.name}.`),
      el("div", { class: "villages" }, ...this.all.map((one) => this.line(one))),
      this.score && el("p", { class: "note" }, `${this.score[0]} of ${this.score[1]} ${this.score[1] === 1 ? "guess" : "guesses"} right so far`),
      el("div", { class: "pair" }, el("button", { class: "main", onclick: () => this.end() }, "Go on")),
    );
  }

  line(one) {
    const bar = el("i");
    bar.style.width = `${(100 * one.live) / one.people.size}%`;
    return el("div", { class: one.number === this.mine ? "line mine" : "line" }, this.banner(one, 30), el("b", {}, one.name), el("small", {}, `${one.live} of ${one.people.size} lived`), el("div", { class: "share" }, bar), one.took[1] > 1 && el("p", {}, `Most deaths: ${CALLED[DEATHS[one.took[0]]] ?? DEATHS[one.took[0]]} (${one.took[1]})`));
  }

  end() {
    this.done.add(this.year);
    Object.assign(this, { state: null, mine: null, all: [] });
    this.hide();
    this.act.back();
  }

  put(kind, ...inside) {
    this.card.className = kind;
    this.card.replaceChildren(...inside.filter(Boolean));
    this.card.hidden = false;
    document.body.classList.add("guessing");
    document.body.classList.toggle("asking", kind !== "offer");
  }

  hide() {
    if (this.card.hidden) return;
    this.card.hidden = true;
    document.body.classList.remove("guessing", "asking");
  }
}
