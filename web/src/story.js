// The story of the peoples on the island: the first hut, the first store, land won and lost, what a winter took. The engine
// counts it (src/evolution/chronicle.rs). Here it is put into words, and a tap on a line goes to where it was.

import { family, person, village } from "./calling.js";
import { el, ready, theme } from "./dom.js";
import { ANIMALS, DAY, GROWN_TO, TROUBLES, YEAR } from "./names.js";
import { css, rgb } from "./theme.js";
import { WANTS_IT } from "./village.js";

/** Where an illness came from, by the numbers of the engine. */
const CAUGHT = { 4: "a body nearby", 5: "foul ground", 6: "bad food" };
const people = (n) => `${n} ${n === 1 ? "person" : "people"}`;

/** What can happen, in the order of `What` in the engine: how it reads, given the three numbers of a line and what
 * others are called, and whether it is big enough for the line under the island. */
const WHAT = {
  Landed: { big: true, says: ([n]) => `${n} came ashore` },
  FirstHut: { big: true, says: ([who]) => `First hut, by ${person(who)}` },
  FirstHouse: { big: true, says: ([who]) => `First house, by ${person(who)}` },
  FirstCrop: { big: false, says: () => "First harvest" },
  FirstBarrel: { big: true, says: () => "First barrel" },
  FirstIron: { big: true, says: ([who]) => `First iron, by ${person(who)}` },
  FirstWall: { big: false, says: ([who]) => `First wall, by ${person(who)}` },
  FirstPost: { big: false, says: ([who]) => `First border post, by ${person(who)}` },
  FirstBirth: { big: false, says: ([who, mother]) => `First child: ${person(who)}` },
  Store: { big: true, says: ([n]) => `Became a village: ${village(n)}`, again: ([n]) => `New store, new name: ${village(n)}` },
  FirstPay: { big: true, says: ([who]) => `First paid work, by ${person(who)}` },
  Border: { big: true, says: ([other], name) => `Now neighbors of ${name(other)}` },
  LandWon: { big: false, says: ([from, to]) => `Won land: ${from} → ${to}` },
  LandLost: { big: false, says: ([from, to]) => `Lost land: ${from} → ${to}` },
  Raided: { big: true, says: ([by], name) => (by < 0 ? "A home was raided" : `Raided by ${name(by)}`) },
  Winter: { big: true, says: ([died, starved, left]) => (died ? `Winter over: ${died} died, ${left} live` : `Winter over: nobody died`) },
  Famine: { big: true, says: ([starved, of]) => `Famine: ${starved} of ${of} starved` },
  People: { big: true, says: ([n]) => `Now ${n} people` },
  Split: { big: true, says: ([from, n], name) => (from < 0 ? `${people(n)} began a camp` : `${people(n)} left ${name(from)}`) },
  Ended: { big: true, says: ([into, most], name) => (into < 0 ? `Gone. Once they were ${most}` : `Joined ${name(into)}`) },
  StoreLost: { big: true, says: ([stands]) => (stands ? "The village fell apart" : "Lost their store and village") },
  FirstSaved: { big: true, says: ([who]) => `First home saved from fire` },
  FirstBoat: { big: true, says: ([who]) => `First boat, by ${person(who)}` },
  FirstCatch: { big: true, says: ([who]) => `First catch at sea, by ${person(who)}` },
  FirstIceFish: { big: true, says: ([who]) => `First ice fishing, by ${person(who)}` },
  FirstHelper: { big: true, says: ([who, master]) => `${person(who)} learns from ${person(master)}` },
  FirstLearnt: { big: true, says: ([who, master]) => `${person(who)} learned a trade from ${person(master)}` },
  FirstIll: { big: true, says: ([who, from]) => `${person(who)} fell ill: ${CAUGHT[from] ?? "the dead"}` },
  Ground: { big: true, says: ([who, room]) => (room < 0 ? "First burial ground" : "First burial cave") },
  Outbreak: { big: true, says: ([had, died]) => `Illness over: ${had} ill, ${died} died` },
  Shook: { big: true, says: ([cracked]) => (cracked > 0 ? `Earthquake: ${cracked} walls cracked`.replace("1 walls", "1 wall") : "Earthquake nearby") },
  Erupted: { big: true, says: () => "The volcano broke out" },
  Slid: { big: false, says: () => "A landslide nearby" },
  FirstHerd: { big: true, says: ([who, kind]) => `First ${ANIMALS[kind]?.[0].toLowerCase() ?? "animal"} brought home, by ${person(who)}` },
  FirstPen: { big: true, says: ([who]) => `First pen, by ${person(who)}` },
  FirstPlowed: { big: true, says: ([who]) => `First plowed field, by ${person(who)}` },
  PlansNow: { big: false, says: ([who]) => `${person(who)} plans now` },
  Chose: { big: true, says: ([who, way, why]) => `${person(who)} chose ${WANTS_IT[way]}: ${TROUBLES[why % 100]}` },
  PlanWorks: { big: true, says: ([who, way]) => `Now they have ${WANTS_IT[way]}` },
  LostSeat: { big: false, says: ([who]) => `${person(who)} lost their seat: too little done` },
  MovedOn: { big: true, says: ([stage]) => `Became a ${GROWN_TO[stage].toLowerCase()}` },
  FellBack: { big: true, says: ([stage]) => `Shrank to a ${GROWN_TO[stage].toLowerCase()}` },
};
const KINDS = Object.entries(WHAT);
const LINE = 7; // numbers
const STANDING = ["group", "family", "village", "stage", "people", "grown", "families", "huts", "houses", "patches", "neighbours", "walls", "gates", "walled", "x", "y"];

/** The stages by which a camp grows into a realm, and what the next one takes, by the rules of the engine. The last two can't be
 * reached yet. */
const STAGES = [
  ["Camp", (s) => `Next: 4 patches of land. Has ${s.patches}.`],
  ["Held ground", () => "Next: land that touches a neighbor's."],
  ["Borders", (s) => `Next: a store, for 8 grown-ups of 3 families. Has ${s.grown} of ${s.families}.`],
  ["Village", (s) => `Next: a walled village with a watchtower. Has ${s.walls} ${s.walls === 1 ? "wall" : "walls"}.`],
  ["Stronghold", () => ""],
  ["Realm", () => ""],
];
const REACHED = 4; // stages that the world has by now
const SHOWS = 4000; // milliseconds for which a new line stands under the island at least
const KEPT = 80; // lines that can be listed
const FIRST = 8; // and how many are at first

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
  /** `act`: go(tile), colour(group), ask(...calls) that answers with what `Beside.ask` gives. */
  constructor(box, story, act) {
    Object.assign(this, { box, story, act });
    this.who = el("div", { class: "chips", role: "group", "aria-label": "Whose story" });
    this.stage = el("ol", { class: "stages" });
    this.next = el("p", {});
    this.curve = el("canvas", { "aria-label": "People, homes and land, day by day" });
    this.key = el("p", { class: "key" });
    this.list = el("ol", { class: "lines" });
    this.more = el("button", { class: "wide", onclick: () => ((this.long = true), this.tell()) }, "Show more");
    box.replaceChildren(this.who, this.stage, this.next, this.curve, this.key, this.list, this.more);
  }

  pick(group) {
    this.story.group = group;
    this.long = false;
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
      this.next.textContent = `${story.group === null ? `${short(story.name(s.group))} leads. ` : ""}${STAGES[s.stage][1](s)}`;
    }
    const all = story.listed();
    const lines = this.long ? all : all.slice(0, FIRST);
    this.more.hidden = lines.length === all.length;
    this.list.replaceChildren(
      ...lines.map((line) =>
        el("li", {}, el("button", { onclick: () => act.go(line) }, el("time", {}, `Day ${dayOf(line.tick)}`), el("span", { style: `--group: ${act.colour(line.group)}` }, story.group === null && el("b", {}, short(story.name(line.group))), story.say(line)))),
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
    const kinds = [["people", 0], ["homes", 1], ["land", 2]];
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
