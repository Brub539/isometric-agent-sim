// A village: its store, its people, its steward and the work that it pays for, said in words. And what whoever
// watches can ask of it.

import { person, village } from "./calling.js";
import { fullName } from "./owners.js";
import { ADULT, GOODS, KNOWS_FOR, MASTER, OPENINGS, PLANNERS, TRADES, TROUBLES, YEAR, goal } from "./names.js";

export const MEAL_A_DAY = 2.5; // biomass that a grown person eats in a day
const WINTER = [0.6, 0.95]; // of the year, as in the engine
const [SETTLE, GUARD, CARRY, PEN] = [16, 28, 29, goal("Make a pen")];
/** The jobs by the engine's number of a goal: what they are called on the board, and what somebody at one does. */
const JOBS = { 16: ["Huts to build", "builds a hut"], 17: ["Stone walls", "sets stone"], 18: ["A wall", "raises a wall"], 14: ["Firewood", "fetches firewood"], 15: ["Fields to tend", "tends the fields"], 21: ["Barrels to make", "makes a barrel"], 25: ["Water to bring", "brings water"], 28: ["A guard", "stands guard"], 29: ["Wood", "brings wood"], 30: ["Stone", "brings stone"], 31: ["Ore", "brings ore"], 33: ["Young trees", "plants trees"], 40: ["A fire to put out", "puts out a fire"], 42: ["Ore to dig", "digs for ore"], 43: ["A tunnel to prop up", "props up a tunnel"], 44: ["Rails to lay", "lays rails"], 46: ["A burial in an animal's body", "buries somebody"], 48: ["A village building", "works on a village building"], 49: ["Charcoal", "burns charcoal"], 51: ["A log drum", "makes a log drum"] };

/** What can be asked of a village, and what the engine calls it: see `World::ask`. */
export const OFFERS = { Hut: 10, Barrel: 11, Walls: 12, Guard: 13, Trees: 15, "Stop all": 14, "Give food": 16 };
export const DEDICATE = 6;
export const FOUND = 7;
/** What came of it, to read. */
export const SAYS = {
  Dedicate: ["This hut is the village's store now. Its family moves out.", "Too few people near here trust this family. Try a hut in a bigger group."],
  Found: ["The hut that most people would share is the village's store now. Its family moves out.", "No village yet: a store needs a hut and six grown people who know each other. Let the island run until evening."],
  Hut: ["Offered: a hut for a family without one.", "Everybody has a hut, or there is no good ground near the store."],
  Barrel: ["Offered: a barrel. Food keeps longer in it.", "The steward can't offer that now."],
  Walls: ["Offered: better walls for the store.", "The steward can't offer that now."],
  Guard: ["Offered: a guard for the store, paid by the hour until you stop it.", "The steward can't offer that now."],
  Trees: ["Offered: young trees for bare ground near the store.", "There is no good ground for trees near the store."],
  "Give food": ["You put food for 8 days of one person into the store. While it lasts, the steward can pay for work.", "There is no store here."],
  "Stop all": ["All offers are taken back. Whoever is at a piece may finish it. The steward may make new ones; its pay stands under World.", "There are no offers."],
};

/** Food as days that it feeds one grown person. */
export function days(biomass) {
  const n = biomass / MEAL_A_DAY;
  const round = n < 10 ? Math.round(n * 10) / 10 : Math.round(n);
  return `${round} ${round === 1 ? "day" : "days"}`;
}

/** The row of the village whose store stands on tile t, or -1. */
export function storeAt(now, t) {
  const h = t >= 0 ? now.home[t] : -1;
  return h >= 0 && now.villages ? now.stores[h] : -1;
}

/** Could the family of home h give it to the village? */
export function canGive(now, h, hut) {
  const i = now.uid.indexOf(now.owner[h]);
  return now.strength[h] >= hut && now.owner[h] >= 0 && now.stores[h] < 0 && i >= 0 && now.village[i] < 0;
}

/** What work k is called on the board, and what somebody at it does. */
function named(jobs, k) {
  if (jobs.upkeep?.[k]) {
    if (jobs.goal[k] === CARRY) return ["Things to put away", `puts away ${GOODS[jobs.good[k]]}`];
    if (jobs.goal[k] === SETTLE) return jobs.person[k] < 0 ? ["The store to mend", "mends the store"] : ["Homes to mend", "mends a home"];
    return jobs.goal[k] === PEN ? ["Fences to close", "closes a fence"] : ["A village building to mend", "mends a village building"];
  }
  if (jobs.goal[k] === CARRY) return [`${GOODS[jobs.good[k]]} to bring`.replace(/^./, (c) => c.toUpperCase()), `brings ${GOODS[jobs.good[k]]}`];
  if (jobs.goal[k] === GUARD && jobs.person[k] >= 0) return ["Keeping the store", "keeps the store"];
  if (jobs.goal[k] === SETTLE && jobs.person[k] < 0) return ["Better walls", "mends the store"];
  return JOBS[jobs.goal[k]] ?? ["Work", "works"];
}

/** What the trade of i is, to read, or nothing. */
export function trade(now, i) {
  const t = now.trade?.[i] ?? -1;
  if (t < 0) return "";
  const skill = now.practice[i * TRADES.length + t];
  return skill >= MASTER ? `master ${TRADES[t]}` : TRADES[t];
}

/** The trades of village v, the most common first: "4 builders, 3 carriers (1 master)". */
function trades(now, members) {
  const all = TRADES.map((name, t) => {
    const of = members.filter((i) => now.trade?.[i] === t);
    const masters = of.filter((i) => trade(now, i).startsWith("master")).length;
    return [of.length, `${of.length} ${of.length === 1 ? name : `${name}s`}${masters ? ` (${masters} ${masters === 1 ? "master" : "masters"})` : ""}`];
  });
  return all.filter(([n]) => n).sort(([a], [b]) => b - a).map(([, words]) => words).join(", ");
}

const rows = (table) => Array.from(table?.number ?? [], (n, k) => k).filter((k) => table.number[k] >= 0);

/** The work that village v offers, one line for each kind: who is at it, what it pays, and how much is left to take. */
function board(now, v) {
  const { jobs } = now;
  const kinds = new Map();
  for (const k of jobs ? Array.from(jobs.number, (_, k) => k) : []) {
    if (jobs.number[k] < 0 || jobs.village[k] !== v) continue;
    const [what] = named(jobs, k);
    const pay = jobs.turns[k] ? "" : `, ${days(jobs.offers[k])} of food${jobs.by_day[k] ? " for half a day" : ""}`;
    const kind = kinds.get(what + pay) ?? { what, pay, at: [], free: 0, waits: 0 };
    const at = now.uid.reduce((all, _, i) => (now.job[i] === k && now.energy[i] > 0 ? [...all, i] : all), []);
    const pays = jobs.turns[k] || spare(now, v) >= jobs.offers[k] * (jobs.by_day[k] ? 0.25 : 1);
    kind.at.push(...at);
    if (!at.length) kind[pays ? "free" : "waits"] += 1;
    kinds.set(what + pay, kind);
  }
  return [...kinds.values()].map(({ what, pay, at, free, waits }) => {
    const names = at.length > 3 ? `${at.length} people` : at.map((i) => fullName(now, i)).join(" and ");
    const parts = [at.length && `${names} at work`, free && `${free} to take`, waits && `${waits} until the store can pay`].filter(Boolean);
    return `${what}${pay}: ${parts.join(", ")}`;
  });
}

/** What village v keeps back for the winter by now. */
function kept(now, v) {
  const { villages } = now;
  const year = (now.tick % YEAR) / YEAR;
  const share = year < WINTER[0] ? year / WINTER[0] : Math.max(0, (WINTER[1] - year) / (WINTER[1] - WINTER[0]));
  return Math.min(villages.keep[v] * villages.people[v] * share, now.pile[villages.tile[v]] / 2);
}

const spare = (now, v) => now.pile[now.villages.tile[v]] - kept(now, v) - now.villages.debts[v];

export const WANTS_IT = ["a granary", "ironworks", "a mine", "a watchtower", "oxen", "stone houses"];
/** What tipped the choice of a planner, by the engine's number, with 10 more where it was having little of it. */
const ADVISED = 6;
const TIPPED = { 1: "takes risks", 11: "avoids risks", 2: "is patient", 12: "can't wait", 3: "is careful", 13: "worries little", 4: "has been through it", 5: "knows that trade" };

/** Does village v have planners, and which of them is somebody, by uid? */
const plans = ({ villages }, v) => v >= 0 && villages?.seats?.[PLANNERS.length * v] >= 0;
const seat = ({ villages }, v, uid) => PLANNERS.findIndex((_, k) => villages.seats[PLANNERS.length * v + k] === uid);
const opened = ({ villages }, v) => OPENINGS.filter((_, k) => (villages.ways[v] >> k) & 1 && k !== villages.plan[v]);

/** Why somebody chose: for what, and what tipped it. */
export function reason(trouble, made, who) {
  const why = made === ADVISED ? "others advised it" : TIPPED[made] && `${person(who)} ${TIPPED[made]}`;
  return [TROUBLES[trouble], why].filter(Boolean).join(", and ");
}

/** Why village v is at what it is at. */
function because(now, v) {
  return reason(...now.villages.why.subarray(3 * v, 3 * v + 3));
}

/** What village v is setting up, who chose it and why, to read, or nothing. */
export const planOf = (now, v) => (plans(now, v) && now.villages.plan[v] >= 0 ? `${OPENINGS[now.villages.plan[v]].toLowerCase()}. ${person(now.villages.why[3 * v + 2])} chose it: ${because(now, v)}` : "");

/** What the planners of village v do, in lines. */
function planned(now, v) {
  const { villages } = now;
  const lore = Math.floor(villages.lore[v]);
  const level = KNOWS_FOR.filter((from) => lore >= from).length;
  const others = PLANNERS.map((name, k) => [name, villages.seats[PLANNERS.length * v + k]]).filter(([, uid], k) => k && uid >= 0);
  const named = others.map(([name, uid]) => [name, fullName(now, now.uid.indexOf(uid))]).filter(([, who]) => who);
  const heir = fullName(now, now.uid.indexOf(villages.heir[v]));
  return [
    ["Level", `${level}${level < KNOWS_FOR.length ? `. They learn from their work: ${lore} of ${KNOWS_FOR[level]} for level ${level + 1}` : ", the last"}`],
    ["Chose", opened(now, v).join(", ").toLowerCase() || "nothing that is finished yet"],
    ["Plans", planOf(now, v) || (level > villages.chose[v] ? "weighing what comes next" : "nothing new until the next level")],
    ["Planners", [...named.map(([name, who]) => `${name}: ${who}`), heir && `${heir} learns from the head planner`].filter(Boolean).join("\n") || "only the head planner, until the village grows"],
  ];
}

/** What there is to say about the store of village v: a name and some lines, each a label and what stands beside it. */
export function aboutStore(now, v) {
  const { villages, jobs } = now;
  const h = now.home[villages.tile[v]];
  const members = Array.from(now.village, (of, i) => i).filter((i) => now.village[i] === v && now.energy[i] > 0);
  const families = new Set(members.map((i) => now.kin[i])).size;
  const grown = members.filter((i) => now.age[i] >= ADULT).length;
  const there = now.pile_look[villages.tile[v]] >= 0 ? now.pile[villages.tile[v]] : 0;
  const owed = Math.min(there, villages.debts[v]);
  const winter = Math.min(there - owed, kept(now, v));
  const parts = [owed > 0.12 && `${days(owed)} owed for work`, winter > 0.12 && `${days(winter)} kept for winter`, `${days(there - owed - winter)} to pay with`].filter(Boolean);
  const barrels = Math.floor(now.barrels?.[h] ?? 0);
  const work = board(now, v);
  return {
    name: `${village(villages.number[v])}, the store`,
    lines: [
      ["People", `${members.length} in ${families} ${families === 1 ? "family" : "families"}, ${grown} grown`],
      [plans(now, v) ? "Head planner" : "Steward", `${fullName(now, now.uid.indexOf(villages.planner[v])) ?? "nobody"}, whom they trust most`],
      ...(plans(now, v) ? planned(now, v) : []),
      ["Trades", trades(now, members) || "nobody has one yet"],
      ["Food", `${there > 0.12 ? `${days(there)} for one person: ${parts.join(", ")}` : "none"}${barrels ? `. ${barrels} ${barrels === 1 ? "barrel" : "barrels"}` : ""}${now.kettle?.[h] > 0 ? ". A copper kettle boils the poison out of it" : ""}`],
      ["Lives off it", `about ${Math.min(100, Math.round((100 * villages.feeds[v]) / (MEAL_A_DAY * Math.max(members.length, 1))))}% of what its people eat came from here in the last day`],
      ["So far", `${days(villages.brought[v])} brought, ${days(villages.shared[v])} shared with the hungry, ${days(villages.paid[v])} fetched by those who earned or brought it, ${days(villages.robbed[v])} stolen`],
      ["Pay", jobs?.number.some((n, k) => n >= 0 && jobs.village[k] === v && jobs.turns[k]) ? "help when they need it, for as long as the store has no food to spare" : "food from the store"],
      ["Work", work.length ? work.join("\n") : "none offered"],
    ],
  };
}

/** What i has to do with its village, to read, or nothing. */
export function forVillage(now, i) {
  const { villages, jobs } = now;
  const v = now.village?.[i] ?? -1;
  const parts = [];
  const does = trade(now, i);
  const leads = v >= 0 && villages?.planner[v] === now.uid[i];
  if (does && !(leads && does.endsWith("steward"))) parts.push(does);
  if (!villages || (v < 0 && !(now.owed[i] > 0))) return parts;
  if (plans(now, v)) {
    const k = seat(now, v, now.uid[i]);
    const at = villages.plan[v];
    parts.push(k >= 0 ? `${PLANNERS[k].toLowerCase()} of ${village(villages.number[v])}` : `of ${village(villages.number[v])}`);
    if (at >= 0 && villages.why[3 * v + 2] === now.uid[i]) parts.push(`wants ${WANTS_IT[at]}: ${because(now, v)}`);
    if (now.called_for[i] >= 0) parts.push(`called to work for ${WANTS_IT[now.called_for[i]]}`);
    if (villages.heir[v] === now.uid[i]) parts.push("learns from the head planner");
  } else if (v >= 0) parts.push(leads ? `${does.startsWith("master s") ? "master steward" : "steward"} of ${village(villages.number[v])}` : `of ${village(villages.number[v])}`);
  const k = now.job[i];
  if (k >= 0 && jobs) {
    const whom = jobs.person[k] >= 0 && jobs.goal[k] !== GUARD ? ` for ${person(jobs.person[k])}` : "";
    parts.push(`${named(jobs, k)[1]}${whom}, ${jobs.turns[k] ? "to be helped in turn" : `for ${days(now.wage[i])} of food`}`);
  }
  if (now.owed[i] > 0.12) parts.push(`has ${days(now.owed[i])} of food to fetch from the store`);
  return parts;
}

/** Everybody who works for village v, and the tiles of its jobs. */
export function atWork(now, v) {
  const { jobs } = now;
  const all = rows(jobs).filter((k) => jobs.village[k] === v);
  return { people: Array.from(now.job, (_, i) => i).filter((i) => all.includes(now.job[i]) && now.energy[i] > 0), tiles: all.map((k) => jobs.tile[k]) };
}

/** The tiles of all stores. */
export const stores = ({ villages }) => rows(villages).map((v) => villages.tile[v]);
