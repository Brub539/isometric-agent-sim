// How far one village has come, place by place: what stands, what was lost, what could come next and how much of it is there.
// All numbers are read from the engine as the island lives. Nothing here is drawn and nothing is guessed: see skills.js.

import { ALL, COMING } from "./advances.js";
import { BRANCHES, PLACES } from "./branches.js";
import { ADULT, GOODS, MASTER, TRADES } from "./names.js";
import { houseOf, owner } from "./owners.js";
import { CELLAR, HALL, STOREROOM, WATCH, WORKSHOP } from "./parts.js";
import { BUILDINGS } from "./pieces.js";
import { lacksOf, limits } from "./village.js";

/** How a place stands: nobody has it in this world yet, something it needs is missing, it can be begun, some of it stands, it was
 * there once, it is there. And what a village can no longer choose, once the engine knows of that. */
export const [LATER, LOCKED, OPEN, BEGUN, LOST, HAS, CLOSED] = Array(7).keys();
/** Grown people that each stage of a village asks for, as in the engine's constants/rise.rs. */
export const SIZES = [0, 8, 12, 25, 50, 100];
const TAKES_UP = 0.3; // practice from which on somebody can have it for a trade, as BY_THE_WAY in the engine
const TRIED = 0.05; // and from which on somebody is a beginner
const [HUT, HOUSE, SETTLED] = [2, 3, 2.25]; // strength of a hut, of a house and of a hut that is just finished
const OF_WALL = 6; // pieces of a wall, as A_WALL in the engine
const FAMILIES = 3; // around a store
const [A_HUT, A_HOUSE, A_PEN, A_PLOW, A_BOAT, A_WALL, A_STORE] = [0, 1, 4, 5, 6, 8, 11]; // rows of the table
const CORE = { 12: 7, 13: 9, 14: 10, 15: 11 }; // core buildings, and their numbers in the table of sizes
const ROOMS = { 17: HALL, 18: STOREROOM, 19: WORKSHOP, 20: CELLAR, 21: WATCH }; // and the rooms of a village center
/** What planners choose, as in the engine's constants/planners.rs: the rows that each choice opens. */
const OPENS = [[12], [13, 14, 32], [7, 38], [15, 41], [5, 39], [1, 31], [], [54], [], [], [], []];
const KINDS = 5; // parts of a boat

/** The trade of row k by its number in the engine, or -1 where nobody can have it for one. */
export const tradeOf = (k) => TRADES.indexOf(ALL[k].name.toLowerCase());

/** At which stage a village is, from 0, how many grown people the next one asks for, what else it lacks for that, and how much of
 * each kind it may have. Without a store people are a camp. */
function stage(now, v) {
  const size = v >= 0 ? (now.villages.stage?.[v] ?? 0) : 0;
  return { size, grows: SIZES[size + 1], lacks: v >= 0 && now.villages.lacks && size + 1 < SIZES.length ? lacksOf(now, v) : [], limits: v >= 0 && now.villages.has ? limits(now, v) : [] };
}

/** Who belongs to a group, and what they have begun. */
function theirs(now, group, village) {
  const all = Array.from(now.uid, (_, i) => i).filter((i) => now.energy[i] > 0 && now.group?.[i] === group);
  return {
    all,
    grown: all.filter((i) => now.age[i] >= ADULT),
    uids: new Set(all.map((i) => now.uid[i])),
    houses: new Set(all.map((i) => now.kin[i])),
    v: village >= 0 ? Array.from(now.villages?.number ?? []).indexOf(village) : -1,
  };
}

const most = (all) => all.reduce((a, b) => Math.max(a, b), 0);

/** How much of building k is there by now, of what it takes: [how much, of how much, of what]. */
function part(k, row, now, { uids, houses, all, v }, village, grown) {
  const own = now.strength ? Array.from(now.strength, (_, h) => h).filter((h) => now.strength[h] > 0 && !now.what?.[h] && uids.has(now.owner[h])) : [];
  const [good, takes] = row.takes[0] ?? [];
  const of = (have, full = takes, what = GOODS[good]) => [Math.min(have, full), full, what];
  if (k === A_HUT) return of((most(own.map((h) => (now.strength[h] < HUT ? now.strength[h] : 0))) / HUT) * takes);
  if (k === A_HOUSE) return of((most(own.map((h) => (now.strength[h] < HOUSE ? now.strength[h] - SETTLED : 0))) / (HOUSE - SETTLED)) * takes);
  if (k === A_STORE) {
    if (grown < row.grown) return [grown, row.grown, "adults"];
    const families = new Set(all.map((i) => now.kin[i])).size;
    return families < FAMILIES ? [families, FAMILIES, "families"] : [0, 1, "free hut"];
  }
  const { works, boats, teams } = now;
  const pieces = works ? Array.from(works.tile, (_, n) => n).filter((n) => works.wood[n] + works.stone[n] > 0 && houses.has(works.house[n])) : [];
  if (k === A_WALL) return of(pieces.filter((n) => !works.rails[n]).length, OF_WALL, "pieces");
  if (k === A_PEN) return of(pieces.reduce((sum, n) => sum + (works.rails[n] ? works.wood[n] : 0), 0));
  if (k === A_BOAT && boats) {
    const building = Array.from(boats.number, (_, b) => b).filter((b) => boats.number[b] >= 0 && boats.parts[b * KINDS] < 1 && (houses.has(houseOf(now, boats.whose[b])) || (village >= 0 && owner(boats.whose[b]).kind === 3 && owner(boats.whose[b]).id === village)));
    return of(most(building.map((b) => boats.begun[b])) * takes);
  }
  if (k === A_PLOW && teams?.house && Array.from(teams.house).some((house, n) => houses.has(house) && teams.plow[n] > 0)) return [0, 1, "field plowed"];
  if (CORE[k] && v >= 0) {
    const h = Array.from(now.what).findIndex((what, h) => what === CORE[k] && now.stores[h] === v && now.strength[h] > 0);
    const [have, full] = [[now.beams, now.blocks].reduce((sum, loads) => sum + (h < 0 ? 0 : loads[h]), 0), row.takes.reduce((sum, [, much]) => sum + much, 0)];
    return [Math.min(have, full), full, row.takes.length > 1 ? "loads" : GOODS[good]];
  }
  if (ROOMS[k] !== undefined && v >= 0) {
    const center = [...(now.centers?.values() ?? [])].find(({ tile }) => now.stores[now.home[tile]] === v);
    const [full, room] = [row.takes.reduce((sum, [, much]) => sum + much, 0), center?.parts.find(({ kind, done }) => kind === ROOMS[k] && done < 1)];
    return [full * (room?.done ?? 0), full, row.takes.length > 1 ? "loads" : GOODS[good]];
  }
  return takes ? of(0) : null;
}

/** What its planners are at: the rows of their plan, and those that they have not chosen and that wait for it. */
function chosen(now, v, locks) {
  const { villages } = now;
  const has = (way) => !villages.ways || (villages.ways[v] >> way) & 1;
  const planned = v >= 0 && villages.plan?.[v] >= 0 ? OPENS[villages.plan[v]] : [];
  // A family may build in stone by itself. Everything else is begun only once it was chosen.
  return { planned, waits: new Set(v >= 0 && locks ? OPENS.filter((_, way) => !has(way)).flat().filter((k) => k !== A_HOUSE) : []) };
}

/** The people at trade t, rank by rank, and how far the best of each rank is on the way to the next. */
function ranks(t, now, { grown }) {
  const each = TRADES.length;
  const knows = (i) => now.practice[i * each + t];
  const own = grown.filter((i) => now.trade[i] === t);
  const masters = own.filter((i) => knows(i) >= MASTER);
  const tries = grown.filter((i) => now.trade[i] !== t && knows(i) >= TRIED);
  const taught = grown.filter((i) => now.learns?.[i] === t && now.master[i] >= 0).length;
  const counts = [tries.length, own.length - masters.length, masters.length];
  const level = counts.findLastIndex((n) => n > 0) + 1;
  const share = level === 3 ? 1 : level === 2 ? most(own.map(knows)) / MASTER : most(tries.map(knows)) / TAKES_UP;
  return { counts, level, share: Math.min(share, 0.99), taught };
}

/** Everything about one village that the map shows. `rows`: the table. `marks`: how it stands with each row, as the engine counts it.
 * `counted`: data/advances.json. `village`: its number, or -1. `more`: what the engine may know some day, see `plans` in skills.js. */
export function progress({ rows, marks, grown, now, group, village, counted, more = {} }) {
  const people = theirs(now, group, village);
  const { planned, waits } = chosen(now, people.v, more.locks);
  const has = (k) => marks[k].now > 0;
  const real = (k) => rows[k].made < COMING || marks[k].first >= 0 || counted[k]?.reached > 0;
  const all = rows.map((row, k) => {
    const mark = marks[k];
    const lost = mark.first >= 0 && !has(k);
    if (k >= BUILDINGS) {
      const t = tradeOf(k);
      if (!real(k)) return { state: LATER, n: 0 };
      if (t < 0 || !now.practice) return { state: has(k) ? HAS : lost ? LOST : OPEN, n: mark.now };
      const of = ranks(t, now, people);
      return { state: of.level > 1 ? HAS : of.level ? BEGUN : OPEN, share: of.level / 3, n: of.counts[1] + of.counts[2], ranks: of };
    }
    if (has(k)) return { state: HAS, n: mark.now };
    if (!real(k)) return { state: LATER, n: 0 };
    if (more.closed?.has(k)) return { state: CLOSED, n: 0 };
    const missing = row.needs.filter((n) => !has(n));
    const few = !missing.length && grown < row.grown;
    let amount = few ? [grown, row.grown, "adults"] : missing.length ? null : (more.price?.(k) ?? part(k, row, now, people, village, grown));
    const at = building(k, amount);
    const unchosen = !missing.length && !few && !at && waits.has(k);
    // All of it seems to be there and the engine doesn't count it yet: then there is no number to show.
    if (amount?.[0] >= amount?.[1]) amount = null;
    const share = amount ? amount[0] / amount[1] : +at;
    return { state: lost ? LOST : missing.length || few || unchosen ? LOCKED : at ? BEGUN : OPEN, n: 0, missing, amount, share, unchosen, ready: !missing.length && !few && !unchosen, at };
  });
  const branches = BRANCHES.map(({ steps }) => {
    const places = steps.map(({ on }) => on[0]).filter((k) => all[k].state !== LATER);
    return { places, has: places.filter((k) => all[k].state === HAS).length, next: next(places, all, counted) };
  });
  const plan = planned.find((k) => k < BUILDINGS && ![HAS, LATER].includes(all[k].state));
  const wanted = more.saving ?? plan ?? next(branches.flatMap(({ places }) => places), all, counted);
  if (plan !== undefined) branches[PLACES[plan].b].next = plan;
  return { all, branches, next: wanted, planned: wanted === plan ? plan : undefined, ...stage(now, people.v), grown, points: more.points, slots: more.slots };
}

/** Does some of building k stand? People around a store are no part of it. */
const building = (k, amount) => amount?.[0] >= 0.5 && k !== A_STORE;

/** What comes next of these: what is begun and furthest, or else what most others wait for, or else what most villages come to of all
 * that can be begun. */
function next(places, all, counted) {
  const worth = (k) => (all[k].at ? 100 + all[k].share : all.filter(({ missing }) => missing?.includes(k)).length + (counted[k]?.reached ?? 0) / 1000);
  const open = places.filter((k) => k < BUILDINGS && all[k].ready);
  return open.length ? open.reduce((a, b) => (worth(b) > worth(a) ? b : a)) : undefined;
}
