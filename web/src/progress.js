// How far one village has come, place by place: what stands, what was lost, what could come next and how much of it is there.
// All numbers are read from the engine as the island lives. Nothing here is drawn and nothing is guessed: see skills.js.

import { COMING, EVERY as ALL } from "./advances.js";
import { BRANCHES, PLACES, WAYS, wayOf } from "./branches.js";
import { ADULT, FILLED_FOR, GOODS, LEVELS, MASTER, PRICES, ROOMS_FOR, STEPS_AT_MOST, TRADES } from "./names.js";
import { houseOf, owner } from "./owners.js";
import { CELLAR, HALL, LOFT, OFFICE, STOREROOM, VAULT, WATCH, WORKSHOP } from "./parts.js";
import { isPerson } from "./pieces.js";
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
const ROOMS = { 17: HALL, 18: STOREROOM, 19: WORKSHOP, 20: CELLAR, 21: WATCH, 69: OFFICE, 70: VAULT, 71: LOFT }; // and the rooms of a village center
const [A_HALL, A_STONE_HALL] = [17, 68];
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
    const center = centerOf(now, v);
    const [full, room] = [row.takes.reduce((sum, [, much]) => sum + much, 0), center?.parts.find(({ kind, done }) => kind === ROOMS[k] && done < 1)];
    if (!full) return room ? [100 * room.done, 100, "%"] : null;
    return [full * (room?.done ?? 0), full, row.takes.length > 1 ? "loads" : GOODS[good]];
  }
  return takes ? of(0) : null;
}

/** Has village v chosen this, whether or not it is there by now? */
const chose = ({ villages }, v, way) => v >= 0 && !!villages.ways && ((BigInt(villages.ways[v]) >> BigInt(way)) & 1n) === 1n;

/** What stands of a choice that is no row of the table: a room of the center, its stone, or work that runs. */
function stands(k, now, v) {
  const way = wayOf(k);
  if (v < 0 || !now.villages.places) return 0;
  const parts = centerOf(now, v)?.parts ?? [];
  if (ROOMS[k] !== undefined) return parts.filter(({ kind, done }) => kind === ROOMS[k] && done >= 1).length;
  if (k === A_STONE_HALL) return parts.filter(({ made }) => made === 2).length;
  return +(chose(now, v, way) && now.villages.plan[v] !== way);
}

/** What village v can pay, as far as the engine has points: what it has in hand, what row k costs it, how many upgrades it has and
 * can have, and what it saves for. And what of it waits for its planners. */
function purse(now, v, locks) {
  const { villages } = now;
  const planned = v >= 0 && villages.plan?.[v] >= 0 ? WAYS[villages.plan[v]].opens : [];
  const waits = (k) => v >= 0 && !!locks && !!villages.ways && wayOf(k) >= 0 && !chose(now, v, wayOf(k));
  // Who has no store is a camp, however many they are.
  if (v < 0 && locks && villages?.stage) return { planned, waits, size: 0, asks: [[0, 1, "store"]] };
  if (v < 0 || !locks || !(villages.stage?.[v] >= 0)) return { planned, waits };
  const points = Math.max(0, Math.floor(villages.lore[v] - villages.spent[v]));
  const parts = (centerOf(now, v)?.parts ?? []).filter(({ done }) => done >= 1);
  const used = WAYS.filter(({ from }, way) => from && chose(now, v, way)).length; // what is free from the start takes no place
  return {
    planned,
    waits,
    points,
    size: villages.stage[v],
    // What else the next size asks for: each [how much, of how much, of what].
    asks: [
      [parts.length ? 1 : 0, +(villages.stage[v] > 0), "hall"],
      [Math.max(0, parts.length - 1), ROOMS_FOR[villages.stage[v] + 1], "rooms"],
      [used - (villages.plan[v] >= 0 ? 1 : 0), FILLED_FOR[villages.stage[v] + 1], "upgrades"],
    ].filter(([, of]) => of),
    slots: [used, Math.max(1, villages.places[v])],
    price: (k) => (villages.chose[v] ? PRICES[LEVELS[wayOf(k)] - 1] : 0), // the first is free
    saving: villages.saves_for[v] >= 0 ? WAYS[villages.saves_for[v]].opens.find((k) => !isPerson(k)) : undefined,
  };
}

/** The center of village v, if it has begun one. */
const centerOf = (now, v) => [...(now.centers?.values() ?? [])].find(({ tile }) => now.stores[now.home[tile]] === v);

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
 * `counted`: data/advances.json. `village`: its number, or -1. `locks`: does what planners choose wait until they chose it? */
export function progress({ rows, marks, grown, now, group, village, counted, locks }) {
  const people = theirs(now, group, village);
  const { v } = people;
  const { planned, waits, points, price, slots, saving, size, asks = [] } = purse(now, v, locks);
  const pays = points !== undefined;
  const has = (k) => (marks[k] ? marks[k].now > 0 : stands(k, now, v) > 0);
  const real = (k) => {
    if (!rows[k]) return !!now.villages?.places; // an upgrade that is no row of the table
    // Where rooms are paid for, one that nobody can choose is not to be had.
    return !(pays && ROOMS[k] !== undefined && ROOMS[k] !== HALL && wayOf(k) < 0) && (rows[k].made < COMING || marks[k].first >= 0 || counted[k]?.reached > 0);
  };
  // What row k costs with all that has to be chosen before it.
  const dues = (k) => WAYS[wayOf(k)].after.map((w) => WAYS[w].opens[0]).filter((n) => !chose(now, v, wayOf(n))).reduce((sum, n) => sum + dues(n), price(k));
  const all = ALL.map((_, k) => {
    const row = rows[k] ?? { needs: k === A_STONE_HALL || ROOMS[k] !== undefined ? [A_HALL] : [], takes: [], grown: 0 };
    const mark = marks[k];
    const lost = mark?.first >= 0 && !has(k);
    if (isPerson(k)) {
      const t = tradeOf(k);
      if (!real(k)) return { state: LATER, n: 0 };
      if (t < 0 || !now.practice) return { state: has(k) ? HAS : lost ? LOST : OPEN, n: mark.now };
      const of = ranks(t, now, people);
      return { state: of.level > 1 ? HAS : of.level ? BEGUN : OPEN, share: of.level / 3, n: of.counts[1] + of.counts[2], ranks: of };
    }
    if (has(k)) return { state: HAS, n: mark?.now ?? stands(k, now, v) };
    if (!real(k)) return { state: LATER, n: 0 };
    const waiting = waits(k) && k !== (pays ? -1 : A_HOUSE); // without prices a family may build in stone by itself
    const way = WAYS[wayOf(k)];
    const before = pays && waiting ? way.after.map((w) => WAYS[w].opens[0]).filter((n) => !chose(now, v, wayOf(n))) : [];
    const missing = [...new Set([...before, ...row.needs.filter((n) => !has(n))])];
    const few = !missing.length && grown < row.grown;
    const small = pays && waiting && size < way.from ? way.from : undefined;
    const full = pays && waiting && slots[0] >= slots[1];
    const cost = pays && waiting ? price(k) : undefined;
    // One price opens all that a choice opens: it stands at the first of them.
    const along = pays && waiting && way.opens[0] !== k ? way.opens[0] : undefined;
    let amount = k === saving ? [Math.min(points, dues(k)), dues(k), "points"] : along !== undefined || missing.length || small || full ? null : few ? [grown, row.grown, "adults"] : cost ? [Math.min(points, cost), cost, "points"] : waiting ? null : part(k, row, now, people, village, grown);
    const at = !waiting && building(k, amount);
    const affords = cost !== undefined && points >= cost;
    // All of it seems to be there and the engine doesn't count it yet: then there is no number to show.
    if (!cost && k !== saving && amount?.[0] >= amount?.[1]) amount = null;
    const share = amount ? amount[0] / amount[1] : +at;
    const shut = missing.length || few || small || full || along !== undefined || (waiting && !affords);
    const state = lost ? LOST : full && slots[1] >= STEPS_AT_MOST.at(-1) ? CLOSED : shut ? LOCKED : at ? BEGUN : OPEN;
    return { state, n: 0, missing, amount, share, small, full, cost, along, unchosen: waiting, ready: !shut && !waiting, at };
  });
  const branches = BRANCHES.map(({ steps }) => {
    const places = steps.map(({ on }) => on[0]).filter((k) => all[k].state !== LATER);
    return { places, has: places.filter((k) => all[k].state === HAS).length, next: next(places, all, counted) };
  });
  // First what its planners are at, then what they save for, and only then what could come next by itself.
  const plan = planned.find((k) => !isPerson(k) && ![HAS, LATER].includes(all[k].state));
  const said = plan ?? saving;
  const wanted = said ?? next(branches.flatMap(({ places }) => places), all, counted);
  if (said !== undefined) branches[PLACES[said].b].next = said;
  const { size: reached, lacks, limits: may } = stage(now, v);
  const at = size ?? reached;
  const grows = SIZES[at + 1];
  const short = grows === undefined ? [] : [[grown, grows, "adults"], ...asks].filter(([have, of]) => have < of);
  return { all, branches, next: wanted, planned: plan, saving: plan === undefined ? saving : undefined, size: at, grows, short, lacks, limits: may, asks: grows === undefined ? [] : asks, grown, points, slots };
}

/** Does some of building k stand? People around a store are no part of it. */
const building = (k, amount) => amount?.[0] >= 0.5 && k !== A_STORE;

/** What comes next of these: what is begun and furthest, or else what most others wait for, or else what most villages come to of all
 * that can be begun. */
function next(places, all, counted) {
  const worth = (k) => (all[k].at ? 100 + all[k].share : all.filter(({ missing }) => missing?.includes(k)).length + (counted[k]?.reached ?? 0) / 1000);
  const open = places.filter((k) => !isPerson(k) && all[k].ready);
  return open.length ? open.reduce((a, b) => (worth(b) > worth(a) ? b : a)) : undefined;
}
