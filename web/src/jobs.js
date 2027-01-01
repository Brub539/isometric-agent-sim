// Who does what in a village: which trades its people have and what they are at, which trades nobody has, and the work that the
// village wants done, in the order in which its steward looks for it.

import { el } from "./dom.js";
import { fullName } from "./owners.js";
import { ADULT, GOALS, TRADES, goal } from "./names.js";
import { planOf, trade } from "./village.js";

const FOOD = 0; // the number of a good
const [HOME, GUARD, CARRY] = [goal("Build a home"), goal("Stand guard"), goal("Carry goods")];
const kinds = (...names) => names.map(goal);
const MINING = kinds("Mine", "Prop up", "Lay rails");

/** The work of maintainers, which has the goals of other work. */
const CHORE = () => false;

/** What a steward looks for, the most pressing first, as in `see_to_village` in the engine's council.rs. For each: what it is
 * called, why it has this place, and whether a piece of work is of it, by its goal, whom it is for and what is carried.
 * Some are sent without an offer: then whether somebody is at it, by its goal and its job. */
const WANTED = [
  ["Put out a fire", "It can't wait for its turn.", (what) => kinds("Put out a fire").includes(what)],
  ["Keep the store", "From there the steward sees what is missing.", (what) => what === GUARD],
  ["Bury the dead", "The dead make others ill.", (what) => kinds("Bury in an animal", "Bury the dead").includes(what)],
  ["Tend fields, bring food in", "Food comes before buildings.", (what, whom, good) => what === goal("Tend plants") || (what === CARRY && good === FOOD)],
  ["Mend doors and homes, put things away", "The maintainers see to it, broken doors first.", CHORE],
  ["Mend the store", "Without its store there is no village.", (what, whom) => what === HOME && whom < 0],
  ["Make barrels for food", "Food that is left over would spoil.", (what) => what === goal("Barrel")],
  ["Build huts for those without", "Some families have no roof.", (what, whom) => what === HOME && whom >= 0],
  ["Village buildings, charcoal, iron", "Only while people are well fed.", (what) => kinds("Raise a village building", "Burn charcoal", "Log drum", "Iron edge").includes(what)],
  ["Bring wood, stone and the like", "Somebody near has run short of it.", (what, whom, good) => (what === CARRY && good !== FOOD) || kinds("Firewood", "Bring stone", "Bring ore").includes(what)],
  ["Put water by the walls", "To have it there when something burns.", (what) => what === goal("Bring water")],
  ["Plant trees", "Wood near the store is running out.", (what) => what === goal("Plant trees")],
  ["Build in stone, raise walls", "Once nothing above is missing.", (what) => kinds("Set stone", "Raise a wall").includes(what)],
  ["Mine ore", "While people are well fed, one in ten is sent.", (what) => MINING.includes(what), (what) => MINING.includes(what)],
  ["Guard the miners", "Only after trouble on the way to a mine: one goes along with up to three of them.", () => false, (what, job) => what === GUARD && job < 0],
];

const IDLE = "No trade yet";
const many = (word, n) => (n === 1 || word === IDLE ? word : `${word}s`).replace(/^./, (c) => c.toUpperCase());

/** How work stands in the group with this number. `number`: that of its village, or -1. */
export function jobsOf(now, group, number) {
  const grown = Array.from(now.uid, (_, i) => i).filter((i) => now.energy[i] > 0 && now.age[i] >= ADULT && now.group?.[i] === group);
  const by = new Map();
  for (const i of grown) {
    const t = now.trade?.[i] ?? -1;
    by.set(t, [...(by.get(t) ?? []), i]);
  }
  const people = [...by].sort(([a, p], [b, q]) => (a < 0) - (b < 0) || q.length - p.length).map(([t, all]) => {
    const doing = new Map();
    for (const i of all) {
      const does = now.asleep?.[i] > 0 ? "Sleeps" : (GOALS[now.aim[i]]?.[1] ?? "Looks around");
      doing.set(does, [...(doing.get(does) ?? []), i]);
    }
    return { trade: t, all, doing: [...doing].sort(([, p], [, q]) => q.length - p.length) };
  });
  const v = number >= 0 ? Array.from(now.villages?.number ?? []).indexOf(number) : -1;
  const { jobs } = now;
  const board = v >= 0 && jobs ? Array.from(jobs.number, (_, k) => k).filter((k) => jobs.number[k] >= 0 && jobs.village[k] === v) : [];
  const wanted = WANTED.map(([name, why, is, sent]) => {
    const of = board.filter((k) => (jobs.upkeep[k] ? is === CHORE : is(jobs.goal[k], jobs.person[k], jobs.good[k])));
    const at = of.map((k) => grown.filter((i) => now.job[i] === k).length);
    const without = sent ? grown.filter((i) => now.job[i] < 0 && sent(now.aim[i], now.job[i])).length : 0;
    return { name, why, offers: of.length + without, at: at.reduce((a, b) => a + b, without), free: of.filter((k, n) => !at[n] && !(jobs.goal[k] === GUARD && jobs.person[k] >= 0)).length };
  });
  return { grown: grown.length, people, missing: TRADES.filter((_, t) => !by.has(t)), village: v >= 0, wanted, plan: planOf(now, v) };
}

/** The same as parts of a page. `open`: the trades that are folded out. `follow`: goes to somebody, by row. */
export function aboutJobs(now, { grown, people, missing, village, wanted, plan }, open, follow) {
  const fold = ({ trade: t, all, doing }) => {
    const masters = all.filter((i) => trade(now, i).startsWith("master")).length;
    const name = t < 0 ? IDLE : TRADES[t];
    const box = el(
      "details",
      { open: open.has(t) ? "" : undefined, ontoggle: () => (box.open ? open.add(t) : open.delete(t)) },
      el("summary", {}, `${all.length} ${t < 0 ? "without a trade" : many(name, all.length).toLowerCase()}`, masters && el("i", {}, `${masters} ${masters === 1 ? "master" : "masters"}`),
        el("small", {}, doing.slice(0, 3).map(([does, who]) => `${who.length} ${ofMany(does)}`).join(", ") + (doing.length > 3 ? " and more" : ""))),
      el("ul", {}, ...doing.flatMap(([does, who]) => who.map((i) => el("li", {}, el("button", { onclick: () => follow(i) }, fullName(now, i), el("small", {}, does)))))),
    );
    return box;
  };
  const stands = ({ offers, at, free }) => (offers ? [at && `${at} at work`, free && `${free} to take`].filter(Boolean).join(", ") || "the steward is away" : "nothing now");
  return [
    el("h2", {}, `Who does what, of ${grown} grown`),
    ...people.map(fold),
    missing.length > 0 && el("p", { class: "missing" }, el("b", {}, "Nobody is a: "), missing.join(", ")),
    el("h2", {}, "What the village wants done, first things first"),
    plan && el("p", {}, el("b", {}, "It is setting up: "), plan),
    village
      ? el("ol", { class: "wanted" }, ...wanted.map((one) => el("li", { class: one.offers ? undefined : "none" }, el("span", {}, one.name, el("i", {}, one.why)), el("small", {}, stands(one)))))
      : el("p", {}, "No store yet, so nobody hands out work. Everybody does what seems best to them."),
  ].filter(Boolean);
}

/** "Gathers food" as it reads after a number: "gathering food" is what people are at. */
function ofMany(does) {
  const [verb, ...rest] = does.toLowerCase().split(" ");
  const stem = verb.endsWith("ies") ? `${verb.slice(0, -3)}y` : /(sh|ch|ss|x|oe)es$/.test(verb) ? verb.slice(0, -2) : verb.slice(0, -1);
  const said = /(^|[^e])e$/.test(stem) ? `${stem.slice(0, -1)}ing` : /^(put|get|cut|set|prop)$/.test(stem) ? `${stem}${stem.at(-1)}ing` : `${stem}ing`;
  return [said, ...rest].join(" ").replace(" its ", " their ");
}
