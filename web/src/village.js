// A village: its store, its people, its planner and the work that it pays for, said in words. And what whoever
// watches can ask of it.

import { person, village } from "./calling.js";
import { fullName } from "./owners.js";
import { ADULT, YEAR } from "./names.js";

export const MEAL_A_DAY = 2.5; // biomass that a grown person eats in a day
const WINTER = [0.6, 0.95]; // of the year, as in the engine
const SETTLE = 16;
/** The jobs by the engine's number of a goal: what they are called on the board, and what somebody at one does. */
const JOBS = { 16: ["A hut", "builds a hut"], 17: ["Stone walls", "sets stone"], 18: ["A wall", "raises a wall"], 14: ["Firewood", "fetches firewood"], 21: ["A barrel", "makes a barrel"], 28: ["A guard", "stands guard"], 29: ["Wood", "brings wood"], 30: ["Stone", "brings stone"], 31: ["Ore", "brings ore"], 33: ["Young trees", "plants trees"] };

/** What can be asked of a village, and what the engine calls it: see `World::ask`. */
export const OFFERS = { Hut: 10, Barrel: 11, Walls: 12, Guard: 13, Trees: 15, "Stop all": 14, "Give food": 16 };
export const WAGES = { Nothing: 20, "Half pay": 21, "Usual pay": 22, "Double pay": 23 };
export const DEDICATE = 6;
export const FOUND = 7;
/** What came of it, to read. */
export const SAYS = {
  Dedicate: ["This hut is the village's store now. Its family moves out.", "Too few people near here trust this family. Try a hut in a bigger group, or press Village."],
  Found: ["The hut that most people would share is the village's store now. Its family moves out.", "No village yet: a store needs a hut and six grown people who know each other. Let the island run until evening."],
  Hut: ["Offered: a hut for a family without one.", "Everybody has a hut, or there is no good ground near the store."],
  Barrel: ["Offered: a barrel. Food keeps longer in it.", "The planner can't offer that now."],
  Walls: ["Offered: better walls for the store.", "The planner can't offer that now."],
  Guard: ["Offered: a guard for the store, paid by the hour until you stop it.", "The planner can't offer that now."],
  Trees: ["Offered: young trees for bare ground near the store.", "There is no good ground for trees near the store."],
  "Give food": ["You put food for 8 days of one person into the store. While it lasts, the planner can pay for work.", "There is no store here."],
  "Stop all": ["All offers are taken back. Whoever is at a piece may finish it. Choose Nothing below to keep the planner from making new ones.", "There are no offers."],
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

const rows = (table) => Array.from(table?.number ?? [], (n, k) => k).filter((k) => table.number[k] >= 0);

/** One line for each job of village v: what it is, what it pays, and who is at it. */
function board(now, v) {
  const { jobs } = now;
  return rows(jobs)
    .filter((k) => jobs.village[k] === v)
    .map((k) => {
      const whom = jobs.goal[k] === SETTLE && jobs.person[k] < 0 ? "Better walls" : JOBS[jobs.goal[k]]?.[0] ?? "Work";
      const forWhom = jobs.person[k] >= 0 ? ` for ${person(jobs.person[k])}` : "";
      const at = now.uid.reduce((all, _, i) => (now.job[i] === k && now.energy[i] > 0 ? [...all, i] : all), []);
      const pay = `food for ${days(at.length ? now.wage[at[0]] : jobs.offers[k])}${jobs.by_day[k] ? ", paid for half a day's work" : ""}`;
      const free = spare(now, v) >= jobs.offers[k] * (jobs.by_day[k] ? 0.25 : 1);
      return `${whom}${forWhom}, ${pay}: ${at.length ? `${at.map((i) => fullName(now, i)).join(" and ")} at work` : free ? "free to take" : "waits until the store can pay"}`;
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

/** What there is to say about the store of village v: a name and some lines, each a label and what stands beside it. */
export function aboutStore(now, v) {
  const { villages } = now;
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
      ["Planner", `${fullName(now, now.uid.indexOf(villages.planner[v])) ?? "nobody"}, whom they trust most`],
      ["Food", `${days(there)} for one person: ${parts.join(", ")}${barrels ? `. ${barrels} ${barrels === 1 ? "barrel" : "barrels"}` : ""}`],
      ["So far", `${days(villages.brought[v])} brought, ${days(villages.shared[v])} shared with the hungry, ${days(villages.paid[v])} paid, ${days(villages.robbed[v])} stolen`],
      ["Work", work.length ? work.join("\n") : "none offered"],
    ],
  };
}

/** What i has to do with its village, to read, or nothing. */
export function forVillage(now, i) {
  const { villages, jobs } = now;
  const v = now.village?.[i] ?? -1;
  if (!villages || (v < 0 && !(now.owed[i] > 0))) return [];
  const parts = [];
  if (v >= 0) parts.push(villages.planner[v] === now.uid[i] ? `the planner of ${village(villages.number[v])}` : `of ${village(villages.number[v])}`);
  const k = now.job[i];
  if (k >= 0 && jobs) parts.push(`${JOBS[jobs.goal[k]]?.[1] ?? "works"}${jobs.person[k] >= 0 ? ` for ${person(jobs.person[k])}` : ""} for ${days(now.wage[i])} of food`);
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
