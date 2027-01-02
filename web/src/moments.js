// Big moments: something happened on the island for the first time. A card offers it for a while, and a tap goes there and
// says who did it. Nobody is taken away from what they look at, and nothing waits for an answer.

import { person, village } from "./calling.js";
import { el } from "./dom.js";
import { ANIMALS, DAY, GROWN_TO } from "./names.js";
import { clanSign } from "./signs.js";
import { WANTS_IT } from "./village.js";

const OFFERS = 9000; // milliseconds for which a card offers a moment
const PAUSE = 60000; // and until the next one may come
const STALE = DAY / 2; // ticks after which a moment is no news any more
const BEFORE = 1.2; // seconds of calm before the first one

/**
 * What counts, by the names in story.js: its `title`, and what it `says` about the three numbers of a line and how the group
 * is called. `each`: what else has to be new, where one kind can happen in several ways.
 * `wide`: it is true of a whole village, and has no place of its own. Whatever a village can come to
 * besides, like something it found out, is one more row here and one in story.js.
 */
export const GREAT = {
  FirstHut: { title: () => "The first hut", says: ([who]) => `${person(who)} built it.` },
  FirstHouse: { title: () => "The first house", says: ([who]) => `${person(who)} finished it.` },
  FirstCrop: { title: () => "The first harvest", says: ([who]) => `${person(who)} brought it in.` },
  FirstIron: { title: () => "The first iron", says: ([who]) => `${person(who)} made it.` },
  FirstWall: { title: () => "The first wall", says: ([who]) => `${person(who)} built it.` },
  FirstBirth: { title: () => "The first child", says: ([who, mother]) => `${person(mother)} named the child ${person(who)}.` },
  Store: { title: () => "A new village", says: ([n]) => `They share a store now and call it ${village(n)}.`, each: ([n]) => n },
  FirstPay: { title: () => "The first paid work", says: ([who]) => `${person(who)} worked for others and was paid.` },
  FirstSaved: { title: () => "Saved from the fire", says: () => "People put a burning home out." },
  FirstBoat: { title: () => "The first boat", says: ([who]) => `${person(who)} finished it.` },
  FirstCatch: { title: () => "The first catch at sea", says: ([who]) => `${person(who)} came back with fish.` },
  FirstIceFish: { title: () => "Fishing through the ice", says: ([who]) => `${person(who)} was the first to try.` },
  FirstLearnt: { title: () => "A trade passed on", says: ([who, master]) => `${person(who)} learned it from ${person(master)}.` },
  Ground: { title: () => "The first graveyard", says: () => "People bury their dead here now." },
  FirstHerd: { title: ([, kind]) => `The first ${ANIMALS[kind]?.[0].toLowerCase() ?? "animal"} at home`, says: ([who]) => `${person(who)} led it here.`, each: ([, kind]) => kind },
  FirstPen: { title: () => "The first pen", says: ([who]) => `${person(who)} built it.` },
  FirstPlowed: { title: () => "The first plowed field", says: ([who]) => `${person(who)} did it with an ox.` },
  PlanWorks: { title: ([, way]) => `Now they have ${WANTS_IT[way]}`, says: ([who]) => `${person(who)} had wanted it for the village.`, each: ([, way]) => way, wide: true },
  MovedOn: { title: ([stage]) => `The first ${GROWN_TO[stage].toLowerCase()}`, says: ([, ,], name) => `No place here was ever as large as ${name}.`, each: ([stage]) => stage, wide: true },
  Erupted: { title: () => "The volcano broke out", says: () => "Nobody here has seen that before." },
};

export class Moments {
  /**
   * `card`: what it writes into, and `light`: what darkens the island around a place. `act`: story, now(), free(), go(tile), left(tile),
   * follow(row), colour(group), when(tick) in words and seen(name).
   */
  constructor({ card, light }, act) {
    Object.assign(this, { card, light, act, on: true });
    this.begin();
  }

  /** Call for every new island, and once it is known what already happened on it. */
  begin() {
    Object.assign(this, { heard: 0, known: new Set(), waits: null, line: null, since: 0, calm: null });
    this.close();
  }

  /** Reads on in the story. Only what never happened before on the whole island counts. */
  hear() {
    const { lines } = this.act.story;
    for (; this.heard < lines.length; this.heard++) {
      const line = lines[this.heard];
      const great = GREAT[line.name];
      const key = great && `${line.name} ${great.each?.(line.about) ?? ""}`;
      if (!great || this.known.has(key)) continue;
      this.known.add(key);
      // What has a place of its own is better to look at than what is true of a whole village.
      if (!this.waits || !great.wide || GREAT[this.waits.name].wide) this.waits = line;
    }
  }

  /** Offers what waits, where the time is right, and takes an offer back that nobody took. */
  step(ms) {
    if (this.line && !this.told && (ms - this.since > OFFERS || !this.act.free())) this.close();
    if (!this.on || this.line || !this.waits) return;
    if (!this.act.free()) return void (this.calm = null);
    this.calm ??= ms;
    if (ms - this.calm < 1000 * BEFORE || (this.since && ms - this.since < PAUSE)) return;
    const line = this.waits;
    this.waits = null;
    if (this.since && this.act.now().tick - line.tick > STALE) return;
    this.since = ms;
    this.offer(line);
  }

  sign({ group }, size) {
    const now = this.act.now();
    const one = now.group.indexOf(group);
    const box = el("i", { class: "banner" });
    box.innerHTML = clanSign(Math.max(0, now.clan?.[one] ?? 0), this.act.colour(group), size);
    return box;
  }

  where(line) {
    return `${this.act.story.name(line.group)}, ${this.act.when(line.tick)}`.replace(/^./, (c) => c.toUpperCase());
  }

  offer(line) {
    Object.assign(this, { line, told: false });
    this.card.className = "offer";
    this.card.replaceChildren(el("button", { onclick: () => this.tell() }, this.sign(line, 34), el("span", {}, el("b", {}, GREAT[line.name].title(line.about)), el("small", {}, this.where(line))), el("i", { class: "go", "aria-hidden": "true" }, "›")));
    this.card.hidden = false;
    document.body.classList.add("offered");
  }

  /** Goes there, and says what it was. */
  tell(line = this.line) {
    Object.assign(this, { line, told: true });
    const { title, says } = GREAT[line.name];
    const now = this.act.now();
    const [uid] = line.about;
    const i = /^(First|PlanWorks)/.test(line.name) ? now.uid.findIndex((of, k) => of === uid && now.energy[k] > 0) : -1;
    this.card.className = "panel told";
    this.card.replaceChildren(
      el("header", {}, this.sign(line, 52), el("p", {}, this.where(line))),
      el("h1", {}, title(line.about)),
      el("p", {}, says(line.about, this.act.story.name(line.group))),
      el("div", { class: "pair" }, i >= 0 && el("button", { class: "main", onclick: () => (this.close(), this.act.follow(i)) }, `Follow ${person(uid)}`), el("button", { class: i >= 0 ? "" : "main", onclick: () => this.close() }, "Go on")),
    );
    this.card.hidden = this.light.hidden = false;
    document.body.classList.add("offered");
    this.act.go(line.tile);
    this.act.seen(line.name);
  }

  /** Somebody who was followed has died: what they leave, and who one can go on with. `end`: see farewell in life.js. */
  part({ title, says, heir, heirs }) {
    Object.assign(this, { line: { tile: -1 }, told: true });
    this.card.className = "panel told";
    this.card.replaceChildren(
      el("h1", {}, title),
      el("p", {}, says),
      el("div", { class: "pair" }, heir >= 0 && el("button", { class: "main", onclick: () => (this.close(), this.act.follow(heir)) }, `Go on with ${heirs}`), el("button", { class: heir >= 0 ? "" : "main", onclick: () => this.close() }, "Let go")),
    );
    this.card.hidden = false;
    document.body.classList.add("offered");
  }

  close() {
    if (this.told && this.line) this.act.left(this.line.tile);
    this.line = null;
    this.card.hidden = this.light.hidden = true;
    document.body.classList.remove("offered");
  }
}
