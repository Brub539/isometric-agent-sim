// The story of the peoples on the island: the first hut, the first store, land won and lost, what a winter took. The engine
// counts it (src/evolution/chronicle.rs). Here it is put into words, and a tap on a line goes to where it was.

import { family, person, village } from "./calling.js";
import { clock } from "./diary.js";
import { el, ready, theme } from "./dom.js";
import { ANIMALS, DAY, YEAR } from "./names.js";
import { css, rgb } from "./theme.js";
import { WANTS_IT, reason } from "./village.js";

const patches = (n) => `${n} ${n === 1 ? "patch" : "patches"}`;
/** Where an illness came from, by the numbers of the engine. */
const CAUGHT = { 4: "the smell of a body", 5: "ground over a plain grave", 6: "spoiled food" };
const people = (n) => `${n} ${n === 1 ? "person" : "people"}`;

/** What can happen, in the order of `What` in the engine: how it reads, given the three numbers of a line and what
 * others are called, and whether it is big enough for the line under the island. */
const WHAT = {
  Landed: { big: true, says: ([n]) => `${n} people came ashore` },
  FirstHut: { big: true, says: ([who]) => `First hut, built by ${person(who)}` },
  FirstHouse: { big: true, says: ([who]) => `First house, built by ${person(who)}` },
  FirstCrop: { big: false, says: () => "First food from plants they tended" },
  FirstBarrel: { big: true, says: () => "First barrel to keep food in" },
  FirstIron: { big: true, says: ([who]) => `First iron, smelted by ${person(who)}` },
  FirstWall: { big: false, says: ([who]) => `First piece of wall, by ${person(who)}` },
  FirstPost: { big: false, says: ([who]) => `First post to mark their land, by ${person(who)}` },
  FirstBirth: { big: false, says: ([who, mother]) => `First child born here: ${person(who)}, to ${person(mother)}` },
  Store: { big: true, says: ([n]) => `First store: from now on they are ${village(n)}, a village`, again: ([n]) => `A new store, and a new name: ${village(n)}` },
  FirstPay: { big: true, says: ([who]) => `First job done for pay, by ${person(who)}` },
  Border: { big: true, says: ([other], name) => `Their land meets that of ${name(other)}` },
  LandWon: { big: false, says: ([from, to]) => `Won land: from ${from} to ${patches(to)}` },
  LandLost: { big: false, says: ([from, to]) => `Lost land: from ${from} to ${patches(to)}` },
  Raided: { big: true, says: ([by], name) => (by < 0 ? "A home of theirs was raided" : `A home of theirs was raided by ${name(by)}`) },
  Winter: { big: true, says: ([died, starved, left]) => (died ? `Winter over: ${died} died, ${starved} of them of hunger. ${left} live` : `Winter over: nobody died. ${left} live`) },
  Famine: { big: true, says: ([starved, of]) => `Hunger: ${starved} of ${of} starved in a day` },
  People: { big: true, says: ([n]) => `They are ${n} now` },
  Split: { big: true, says: ([from, n], name) => (from < 0 ? `${people(n)} began a camp of their own` : `${people(n)} left ${name(from)}`) },
  Ended: { big: true, says: ([into, most], name) => (into < 0 ? `They are gone. Once they were ${most}` : `They went over to ${name(into)}`) },
  StoreLost: { big: true, says: ([stands]) => (stands ? "The village fell apart: nobody keeps its store any more" : "Their store is gone, and the village with it") },
  FirstSaved: { big: true, says: ([who]) => `First home saved from fire: ${person(who)} poured the last water` },
  FirstBoat: { big: true, says: ([who]) => `First boat, launched by ${person(who)}` },
  FirstCatch: { big: true, says: ([who]) => `First fish caught from a boat, by ${person(who)}` },
  FirstIceFish: { big: true, says: ([who]) => `First fish caught through the ice, by ${person(who)}` },
  FirstHelper: { big: true, says: ([who, master]) => `First helper of a master: ${person(who)} learns from ${person(master)}` },
  FirstLearnt: { big: true, says: ([who, master]) => `First to learn a trade from a master: ${person(who)}, from ${person(master)}` },
  FirstIll: { big: true, says: ([who, from]) => `First fell ill from ${CAUGHT[from] ?? "the dead"}: ${person(who)}` },
  Ground: { big: true, says: ([who, room]) => (room < 0 ? `Ground set aside for their dead, chosen by ${person(who)}` : `${person(who)} chose a cave for their dead`) },
  Outbreak: { big: true, says: ([had, died]) => `An illness is over: ${had} had it, ${died ? died : "nobody"} died` },
  Shook: { big: true, says: ([cracked]) => (cracked > 0 ? `The earth shook, and ${cracked} ${cracked === 1 ? "wall of stone" : "walls of stone"} cracked` : "The earth shook near them") },
  Erupted: { big: true, says: () => "The volcano near them broke out" },
  Slid: { big: false, says: () => "A slope slid down near them, where no trees hold it any more" },
  FirstHerd: { big: true, says: ([who, kind]) => `First animal kept: ${person(who)} brought a ${ANIMALS[kind]?.[0].toLowerCase() ?? "wild animal"} home` },
  FirstPen: { big: true, says: ([who]) => `First pen for animals, closed by ${person(who)}` },
  FirstPlowed: { big: true, says: ([who]) => `First field plowed with an animal, that of ${person(who)}` },
  PlansNow: { big: false, says: ([who]) => `${person(who)} plans for them now: they trust nobody more` },
  Chose: { big: true, says: ([who, way, why]) => `${person(who)}, who plans for them, chose ${WANTS_IT[way]}: ${reason(why % 100, Math.floor(why / 100), who)}` },
  PlanWorks: { big: true, says: ([who, way]) => `They have ${WANTS_IT[way]} now, as ${person(who)} planned` },
};
const KINDS = Object.entries(WHAT);
const LINE = 7; // numbers
const STANDING = ["group", "family", "village", "stage", "people", "grown", "families", "huts", "houses", "patches", "neighbours", "walls", "gates", "walled", "x", "y"];

/** The stages by which a camp grows into a realm, and what the next one takes, by the rules of the engine. The last two can't be
 * reached yet. */
const STAGES = [
  ["Camp", (s) => `Held ground comes next: 4 patches of land that are plainly theirs. They have ${s.patches}.`],
  ["Held ground", () => "Borders come next: land that touches that of another group."],
  ["Borders", (s) => `A village comes next: a hut that stands empty, with 8 grown people of 3 families around it, becomes their store. They are ${s.grown} grown in ${s.families} families.`],
  ["Village", (s) => `A stronghold comes next: walls, a gate and a watchtower. They have ${s.walls} pieces of wall and ${s.gates} gates near the store. Nobody can build a watchtower yet.`],
  ["Stronghold", () => ""],
  ["Realm", () => ""],
];
const REACHED = 4; // stages that the world has by now
const SHOWS = 4000; // milliseconds for which a new line stands under the island at least
const KEPT = 80; // lines that are listed

export const dayOf = (tick) => Math.floor(tick / DAY) + 1;

export class Story {
  constructor() {
    this.begin();
  }

  /** Call for every new island. */
  begin() {
    Object.assign(this, { lines: [], names: new Map(), standings: [], group: null, shown: null, since: 0 });
  }

  /** What a look has to ask for so that nothing is missed. */
  get call() {
    return ["annals", this.lines.length];
  }

  /** Takes in the lines that came with a look. `answers`: all that it brought. True if there are new ones. */
  hear(answers) {
    let any = false;
    for (const [call, numbers] of Object.entries(answers)) {
      if (!call.startsWith("annals ") || !numbers) continue;
      // Looks are ordered ahead, so some of it may have been heard already.
      const known = this.lines.length - +call.slice(7);
      for (let k = known * LINE; k < numbers.length; k += LINE, any = true) {
        const [tick, what, group, tile, ...about] = numbers.slice(k, k + LINE);
        const [name, { big, says, again }] = KINDS[what];
        if (name === "Store" && this.lines.some((l) => l.group === group && l.name === "Store")) this.lines.push({ tick, name, big: false, says: again, group, tile, about });
        else this.lines.push({ tick, name, big, says, group, tile, about });
        if (name === "Store") this.names.set(group, village(about[0]));
        if (name === "StoreLost") this.names.delete(group);
      }
    }
    return any;
  }

  /** How all groups stand by now, the largest first. */
  stand(numbers) {
    if (!numbers) return;
    const n = STANDING.length;
    this.standings = Array.from({ length: numbers.length / n }, (_, g) => Object.fromEntries(STANDING.map((name, k) => [name, numbers[g * n + k]])));
    for (const s of this.standings) {
      if (s.village >= 0) this.names.set(s.group, village(s.village));
      else if (!this.names.has(s.group) || !this.names.get(s.group).startsWith("the ")) this.names.set(s.group, `the ${family(s.family)} camp`);
    }
  }

  /** What a group is called: its village, or the family that most of them were of. */
  name = (group) => this.names.get(group) ?? "a small group";

  say({ says, about }) {
    return says(about, this.name);
  }

  /** The line to show under the island: the newest big one, but each for long enough to be read. */
  newest(ms) {
    const next = this.lines.findLast(({ big }) => big);
    if (next !== this.shown && ms - this.since > SHOWS) Object.assign(this, { shown: next, since: ms });
    return this.shown;
  }

  /** Those of one group, or the big ones of all, the newest first. */
  listed(group = this.group) {
    return this.lines.filter((l) => (group === null ? l.big : l.group === group || (l.name === "Raided" && l.about[0] === group))).slice(-KEPT).reverse();
  }
}

/** The story as a panel: a button for each group, how far it has come, its curves and what happened to it. */
export class StoryView {
  /** `act`: go(tile), colour(group), map() that opens the development map, ask(...calls) that answers with what `Beside.ask` gives. */
  constructor(box, story, act) {
    Object.assign(this, { box, story, act });
    this.who = el("div", { class: "chips", role: "group", "aria-label": "Whose story" });
    this.stage = el("ol", { class: "stages" });
    this.next = el("p", {});
    this.curve = el("canvas", { "aria-label": "People, homes and land, day by day" });
    this.key = el("p", { class: "key" });
    this.list = el("ol", { class: "lines" });
    this.map = el("button", { class: "wide", onclick: () => act.map() }, "Development map");
    box.replaceChildren(this.who, this.stage, this.next, this.map, this.curve, this.key, this.list);
  }

  pick(group) {
    this.story.group = group;
    this.dots = null;
    this.tell();
    if (group === null) return;
    const s = this.story.standings.find((one) => one.group === group);
    if (s) this.act.look(s.x, s.y);
  }

  /** Writes all of it anew. */
  async tell() {
    const { story, act } = this;
    if (story.group !== null && !story.standings.some(({ group }) => group === story.group)) story.group = null;
    const chip = (group, name, count) => el("button", { "aria-pressed": String(story.group === group), style: group === null ? undefined : `--group: ${act.colour(group)}`, onclick: () => this.pick(group) }, name, count && el("small", {}, String(count)));
    this.who.replaceChildren(chip(null, "Everyone"), ...story.standings.map((s) => chip(s.group, short(story.name(s.group)), s.people)));
    const s = story.standings.find(({ group }) => group === story.group) ?? story.standings.toSorted((a, b) => b.stage - a.stage)[0];
    this.stage.hidden = this.next.hidden = !s;
    if (s) {
      this.stage.replaceChildren(...STAGES.map(([name], k) => el("li", { "aria-current": k === s.stage ? "step" : undefined, class: k <= s.stage ? "done" : k >= REACHED ? "later" : undefined }, name)));
      this.next.textContent = `${story.group === null ? `Furthest so far: ${story.name(s.group)}. ` : ""}${STAGES[s.stage][1](s)}`;
    }
    const lines = story.listed();
    this.list.replaceChildren(
      ...lines.map((line) =>
        el("li", {}, el("button", { onclick: () => act.go(line) }, el("time", {}, `Day ${dayOf(line.tick)}`, el("small", {}, clock(line.tick))), el("span", { style: `--group: ${act.colour(line.group)}` }, story.group === null && el("b", {}, sentence(story.name(line.group))), story.say(line)))),
      ),
    );
    this.curve.hidden = this.key.hidden = !s;
    if (!s) return;
    const call = ["curve", s.group];
    this.dots = await act.ask(...call);
    this.draw();
  }

  /** People, homes and land of one group since it was first seen, with the winters behind them. */
  draw() {
    const { dots } = this;
    if (!dots?.length || !this.curve.clientWidth) return;
    const [g, w, h] = ready(this.curve);
    const colours = theme();
    const rows = Array.from({ length: dots.length / 4 }, (_, k) => dots.slice(4 * k, 4 * k + 4));
    const [from, to] = [rows[0][0], Math.max(rows.at(-1)[0], rows[0][0] + DAY)];
    const x = (tick) => ((tick - from) / (to - from)) * w;
    g.fillStyle = css(rgb(colours.series[0]), 0.1);
    for (let year = Math.floor(from / YEAR); year * YEAR < to; year++) g.fillRect(x((year + 0.6) * YEAR), 0, x((year + 0.95) * YEAR) - x((year + 0.6) * YEAR), h);
    const kinds = [["people", 0], ["homes", 1], ["patches of land", 2]];
    kinds.forEach(([, series], k) => {
      const most = Math.max(4, ...rows.map((r) => r[k + 1]));
      g.beginPath();
      rows.forEach((r) => g.lineTo(x(r[0]), h - 3 - ((h - 8) * r[k + 1]) / most));
      Object.assign(g, { strokeStyle: colours.series[series], lineWidth: 2, lineJoin: "round" });
      g.stroke();
    });
    const last = rows.at(-1);
    this.key.replaceChildren(...kinds.map(([name, series], k) => el("span", { style: `--series: ${colours.series[series]}` }, `${last[k + 1]} ${name}`)), el("span", { style: `--series: ${css(rgb(colours.series[0]), 0.25)}` }, "winter"));
  }
}

export const short = (name) => sentence(name.replace(/^the (.*) camp$/, "$1"));
export const sentence = (text) => text[0].toUpperCase() + text.slice(1);
