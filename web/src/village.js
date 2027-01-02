// A village: its store, its people, its steward and the work that it pays for, said in words. And what whoever
// watches can ask of it.

import { person, village } from "./calling.js";
import { fullName } from "./owners.js";
import { ADULT, ASKED_BY, GOODS, GROWN_TO, KNOWS_FOR, LEVELS, MASTER, OPENINGS, PLANNERS, PRICES, TRADES, TROUBLES, YEAR, goal } from "./names.js";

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
  Dedicate: ["Now the village's store.", "Too few trust this family."],
  Found: ["The best hut is now a store.", "Too early: it takes a hut and six friends."],
  Hut: ["Offered: a hut.", "Everybody has one, or no room."],
  Barrel: ["Offered: a barrel.", "Not possible now."],
  Walls: ["Offered: better walls.", "Not possible now."],
  Guard: ["Offered: a guard.", "Not possible now."],
  Trees: ["Offered: young trees.", "No good ground near."],
  "Give food": ["8 days of food added.", "No store here."],
  "Stop all": ["All offers taken back.", "No offers."],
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
    const pay = jobs.turns[k] ? "" : `, ${days(jobs.offers[k])}`;
    const kind = kinds.get(what + pay) ?? { what, pay, at: [], free: 0, waits: 0 };
    const at = now.uid.reduce((all, _, i) => (now.job[i] === k && now.energy[i] > 0 ? [...all, i] : all), []);
    const pays = jobs.turns[k] || spare(now, v) >= jobs.offers[k] * (jobs.by_day[k] ? 0.25 : 1);
    kind.at.push(...at);
    if (!at.length) kind[pays ? "free" : "waits"] += 1;
    kinds.set(what + pay, kind);
  }
  return [...kinds.values()].map(({ what, pay, at, free, waits }) => {
    const names = at.length > 3 ? `${at.length} people` : at.map((i) => fullName(now, i)).join(" and ");
    const parts = [at.length && `${names} at work`, free && `${free} free`, waits && `${waits} unpaid`].filter(Boolean);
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

export const WANTS_IT = ["a granary", "ironworks", "a mine", "a watchtower", "oxen", "stone houses", "cooking pots", "a healer", "herbs at home", "dung on the fields", "water on the fields", "ditches", "a storeroom", "a workshop", "rails in the mine", "more guards", "a hall of stone", "a stewards' room", "a cellar", "a vault", "a sleeping loft", "fields that bear in winter"];
/** What somebody was called for: the work of an opening, or everyday work. */
const CALLED_TO = ["carry for the granary", "work iron", "mine", "keep watch", "teach oxen", "build in stone", "bake pots", "look after the sick", "bring herbs home", "look after the beds", "water the beds", "dig a ditch", "build the storeroom", "build the workshop", "lay rails", "keep watch", "build in stone", "build the stewards' room", "dig the cellar", "dig the vault", "build the loft", "wall in a field", "build homes", "carry goods"];
/** What tipped the choice of a planner, by the engine's number, with 10 more where it was having little of it. */
const ADVISED = 6;
const TIPPED = { 1: "takes risks", 11: "avoids risks", 2: "is patient", 12: "can't wait", 3: "is careful", 13: "worries little", 4: "has been through it", 5: "knows that trade", 7: "broke into the savings" };

/** Does village v have planners, and which of them is somebody, by uid? */
const plans = ({ villages }, v) => v >= 0 && villages?.seats?.[PLANNERS.length * v] >= 0;
const seat = ({ villages }, v, uid) => PLANNERS.findIndex((_, k) => villages.seats[PLANNERS.length * v + k] === uid);
const FREE = OPENINGS.indexOf("Cooking pots"); // nobody has to choose it
const opened = ({ villages }, v) => OPENINGS.filter((_, k) => k !== FREE && Number((villages.ways[v] >> BigInt(k)) & 1n) && k !== villages.plan[v]);

/** Why somebody chose: for what, and what tipped it. */
export function reason(trouble, made, who) {
  const why = made === ADVISED ? "others advised it" : TIPPED[made] && `${person(who)} ${TIPPED[made]}`;
  return [TROUBLES[trouble], why].filter(Boolean).join(", and ");
}

/** Why village v is at what it is at. */
function because(now, v) {
  return reason(...now.villages.why.subarray(3 * v, 3 * v + 3));
}

/** The same for whoever asks about the plan alone: "by Ada, since food spoils". */
export const chosenBy = (now, v) => byWhom(now.villages.why.subarray(3 * v, 3 * v + 3));
const byWhom = (why) => `by ${person(why[2])}, since ${reason(...why)}`;

/** What village v is setting up, who chose it and why, to read, or nothing. */
export const planOf = (now, v) => (plans(now, v) && now.villages.plan[v] >= 0 ? `${OPENINGS[now.villages.plan[v]].toLowerCase()}. ${person(now.villages.why[3 * v + 2])} chose it, since ${because(now, v)}` : "");

/** Points that village v has in hand. */
export const pointsOf = ({ villages }, v) => Math.max(0, Math.floor(villages.lore[v] - villages.spent[v]));

/** What village v has, what it can pay, and what it saves for and why, in lines. */
function paid(now, v) {
  const { villages } = now;
  const k = villages.saves_for[v];
  const most = Math.max(1, villages.places[v]);
  const has = opened(now, v);
  const goal = k >= 0 ? `${OPENINGS[k].toLowerCase()}, ${PRICES[LEVELS[k] - 1]} points` : "";
  return [
    ["Upgrades", `${has.length + (villages.plan[v] >= 0 ? 1 : 0)} of ${most}${has.length ? `: ${has.join(", ").toLowerCase()}` : ""}`],
    ["Points", String(pointsOf(now, v))],
    ...(goal ? [["Saves for", goal]] : []),
  ];
}

/** What village v saves for: "by Ada, since food spoils". */
export const savesBy = (now, v) => byWhom(now.villages.saves_why.subarray(3 * v, 3 * v + 3));

const several = (n, one, more) => `${n} more ${n === 1 ? one : more}`;

/** What village v lacks for its next stage, each in a few words. */
export function lacksOf({ villages, centers }, v) {
  const [grown, rooms, stone, open] = villages.lacks.subarray(4 * v, 4 * v + 4);
  const hall = [...(centers?.values() ?? [])].some((c) => c.runs.includes(villages.planner[v]) && c.parts.some((p) => p.done >= 1));
  const more = rooms && !hall ? rooms - 1 : rooms;
  return [
    grown && several(grown, "adult", "adults"),
    rooms > more && "a hall",
    more && several(more, "room at the hall", "rooms at the hall"),
    stone && several(stone, "room of stone", "rooms of stone"),
    open && several(open, "upgrade", "upgrades"),
  ].filter(Boolean);
}

/** At which stage village v is, and what it still lacks for the next, to read. */
export function stageOf(now, v) {
  const at = now.villages.stage?.[v] ?? 0;
  const lacks = at + 1 < GROWN_TO.length ? lacksOf(now, v) : [];
  return `${GROWN_TO[at]}, ${at + 1} of ${GROWN_TO.length}${lacks.length ? `. Needs ${lacks.join(", ")}` : ""}`;
}

/** What a village has a limit on that shows, in the order of the engine's table: its name, and how many of what is counted make one. */
const LIMITED = [["fields", 6], ["homes", 1], , ["pieces of wall", 1], ["pens", 1]];

/** How much of each village v has, and how much it may have by what it has unlocked, to read. */
export const limits = ({ villages }, v) =>
  LIMITED.map(([name, each], k) => [name, Math.ceil(villages.has[LIMITS * v + k] / each), villages.may_have[LIMITS * v + k]])
    .filter(Boolean)
    .map(([name, has, most]) => `${has} of ${most} ${name}`);
const LIMITS = 9; // kinds in that table

/** What the planners of village v do, in lines. */
function planned(now, v) {
  const { villages } = now;
  const lore = Math.floor(villages.lore[v]);
  const level = KNOWS_FOR.filter((from) => lore >= from).length;
  // Each with the people that work for it, and what came of its work lately.
  const named = PLANNERS.map((name, k) => {
    const who = fullName(now, now.uid.indexOf(villages.seats[PLANNERS.length * v + k]));
    const theirs = Array.from(now.called_for, (c, i) => i).filter((i) => now.village[i] === v && now.energy[i] > 0 && now.called_for[i] >= 0 && ASKED_BY[now.called_for[i]] === k).length;
    const ended = villages.side_ended?.[PLANNERS.length * v + k] ?? 0;
    const done = ended >= 2 ? `, ${Math.round((100 * villages.side_done[PLANNERS.length * v + k]) / ended)}% done` : "";
    return [name, who && `${who}${theirs ? `, ${theirs} ${theirs === 1 ? "person" : "people"}` : ""}${done}`];
  }).filter(([, who], k) => k && who);
  const heir = fullName(now, now.uid.indexOf(villages.heir[v]));
  const known = [
    ["Level", `${level}${level < KNOWS_FOR.length ? `, ${lore}/${KNOWS_FOR[level]} to level ${level + 1}` : ", the last"}`],
    ["Chose", opened(now, v).join(", ").toLowerCase() || "nothing finished yet"],
  ];
  return [
    ...(villages.places?.[v] > 0 ? paid(now, v) : known),
    ["Planners", [...named.map(([name, who]) => `${name}: ${who}`), heir && `Learns from the head: ${heir}`].filter(Boolean).join("\n") || "only the head"],
  ];
}

/** How healthy the people of a village are, in a few words. */
function health(now, members) {
  if (!now.pot || !now.sick) return [];
  const homes = [...new Set(members.map((i) => now.home[now.dwells[i]]).filter((h) => h >= 0))];
  const pots = homes.filter((h) => now.pot[h] > 0 || now.kettle?.[h] > 0).length;
  const healers = members.filter((i) => TRADES[now.trade?.[i]] === "healer").length;
  return [["Health", [`${members.filter((i) => now.sick[i] > 0).length} sick`, healers && `${healers} ${healers === 1 ? "healer" : "healers"}`, `pots in ${pots} of ${homes.length} homes`].filter(Boolean).join(", ")]];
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
  const parts = [owed > 0.12 && `${days(owed)} owed`, winter > 0.12 && `${days(winter)} for winter`, `${days(there - owed - winter)} to spend`].filter(Boolean);
  const barrels = Math.floor(now.barrels?.[h] ?? 0);
  const work = board(now, v);
  return {
    name: village(villages.number[v]),
    lines: [
      ["People", `${members.length}, ${grown} grown`],
      [plans(now, v) ? "Head planner" : "Steward", fullName(now, now.uid.indexOf(villages.planner[v])) ?? "nobody"],
      ...(plans(now, v) ? [["Next", planOf(now, v) || "nothing chosen"]] : []),
      ...(villages.stage ? [["Stage", stageOf(now, v)]] : []),
      ["Trades", trades(now, members) || "none yet"],
      ["Food", `${there > 0.12 ? days(there) : "none"}${barrels ? `, ${barrels} ${barrels === 1 ? "barrel" : "barrels"}` : ""}${now.kettle?.[h] > 0 ? ", a copper kettle" : ""}`],
    ],
    more: [
      ["Families", String(families)],
      ...(villages.stage ? [["Limits", limits(now, v).join(", ")]] : []),
      ...(plans(now, v) ? planned(now, v) : []),
      ...health(now, members),
      ["Food goes to", there > 0.12 ? parts.join(", ") : "nobody"],
      ["Feeds", `${Math.min(100, Math.round((100 * villages.feeds[v]) / (MEAL_A_DAY * Math.max(members.length, 1))))}% of what they eat`],
      ["So far", `${days(villages.brought[v])} brought, ${days(villages.shared[v])} given, ${days(villages.paid[v])} paid, ${days(villages.robbed[v])} stolen`],
      ["Pay", jobs?.number.some((n, k) => n >= 0 && jobs.village[k] === v && jobs.turns[k]) ? "help in return" : "food"],
      ["Work", work.length ? work.join("\n") : "none"],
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
    if (now.called_for[i] >= 0) parts.push(`called to ${CALLED_TO[now.called_for[i]]}`);
    if (villages.heir[v] === now.uid[i]) parts.push("learns from the head planner");
  } else if (v >= 0) parts.push(leads ? `${does.startsWith("master s") ? "master steward" : "steward"} of ${village(villages.number[v])}` : `of ${village(villages.number[v])}`);
  const k = now.job[i];
  if (k >= 0 && jobs) {
    const whom = jobs.person[k] >= 0 && jobs.goal[k] !== GUARD ? ` for ${person(jobs.person[k])}` : "";
    parts.push(`${named(jobs, k)[1]}${whom}, ${jobs.turns[k] ? "for help" : `for ${days(now.wage[i])}`}`);
  }
  if (now.owed[i] > 0.12) parts.push(`owed ${days(now.owed[i])}`);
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
