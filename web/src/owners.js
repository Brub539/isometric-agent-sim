// Whose things are, and what a family has: read from the engine's numbers, and said in words.

import { family, person } from "./calling.js";
import { HUT } from "./house.js";
import { ADULT, DAY, LIFE_YEAR } from "./names.js";

export const [NOBODY, PERSON, HOUSE, VILLAGE, CRAFT] = Array(5).keys(); // kinds of owner, as in the engine
const GIVEN_UP = DAY; // ticks after which a home that its family doesn't come back to is anybody's
const MEAL_A_DAY = 2.5; // biomass that a grown person eats in a day
const WOODPILE = 10; // loads of firewood, as in the engine
const SOUND = 0.05; // of a weapon: anything less is a scrap

/** An owner as the engine keeps it: a kind and a number. */
export const owner = (code) => ({ kind: code & 7, id: code >> 3 });

/** The family of an owner, or -1. */
export function houseOf(now, code) {
  const { kind, id } = owner(code);
  if (kind === HOUSE) return id;
  if (kind !== PERSON && kind !== CRAFT) return -1;
  const i = now.uid.indexOf(id);
  return i >= 0 && now.energy[i] > 0 ? now.kin[i] : -1;
}

/** The same to read. */
export function named(now, code) {
  const { kind, id } = owner(code);
  if (kind === HOUSE) return `the ${family(id)} family`;
  if (kind === PERSON) return fullName(now, now.uid.indexOf(id)) ?? "nobody";
  if (kind === VILLAGE) return "the village";
  if (kind === CRAFT) return `${fullName(now, now.uid.indexOf(id)) ?? "nobody"} and their helpers, for work`;
  return "nobody";
}

export const fullName = (now, i) => (i >= 0 ? `${person(now.uid[i])} ${family(now.kin[i])}` : undefined);
const some = (n, one, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;
const list = (all) => (all.length > 1 ? `${all.slice(0, -1).join(", ")} and ${all.at(-1)}` : all[0]);

/** How long food lasts one grown person, to read. */
export function lasts(biomass) {
  const days = biomass / MEAL_A_DAY;
  if (days >= 1.75) return `food for ${Math.round(days)} days`;
  if (days >= 0.75) return "food for a day";
  return days >= 0.3 ? "food for half a day" : "a bite of food";
}

/** The weapons in some rows of those that lie about. */
export function weapons({ spear, bow, shield, arrows }, ...rows) {
  const sound = (kind) => rows.filter((k) => kind[k] > SOUND).length;
  const flies = rows.reduce((n, k) => n + Math.floor(arrows[k]), 0);
  const all = [[sound(spear), "spear"], [sound(bow), "bow"], [sound(shield), "shield"], [flies, "arrow"]].filter(([n]) => n > 0);
  return all.length ? list(all.map(([n, one]) => some(n, one))) : null;
}

/** All that belongs to one family: rows of people, homes, walls and weapons, tiles with food, and whoever carries what
 * was taken from it. */
export function belongings(now, house) {
  const rows = (n, fits) => Array.from({ length: n }, (_, k) => k).filter(fits);
  const { works, arms } = now;
  return {
    people: rows(now.uid.length, (i) => now.energy[i] > 0 && now.kin[i] === house),
    homes: rows(now.house.length, (h) => now.strength[h] > 0 && now.owner[h] >= 0 && now.housed[h] === house),
    heaps: now.places.pile.filter((t) => houseOf(now, now.pile_whose[t]) === house),
    walls: works ? rows(works.tile.length, (k) => works.wood[k] + works.stone[k] > 0 && works.house[k] === house) : [],
    arms: arms ? rows(arms.tile.length, (k) => arms.whose[k] && houseOf(now, arms.whose[k]) === house && weapons(arms, k)) : [],
    thieves: rows(now.uid.length, (i) => now.energy[i] > 0 && now.held[i] > 0 && now.loot[i] && now.kin[i] !== house && houseOf(now, now.loot[i]) === house),
  };
}

/** Who may come in, to read. */
function door(now, h) {
  if (now.strength[h] < HUT) return "No door: anyone can walk in.";
  if (now.door[h] <= 0) return "The door is broken: anyone can walk in.";
  return "The door is shut to strangers.";
}

/** What there is to say about home h: a name and some lines, each a label and what stands beside it. */
export function aboutHome(now, h, hour) {
  const t = now.house[h];
  if (now.owner[h] < 0) return { name: "Empty home", house: -1, lines: [["Owner", "Nobody. Whoever moves in has it."]] };
  const house = now.housed[h];
  const theirs = belongings(now, house);
  const lives = theirs.people.filter((i) => now.dwells[i] === t);
  const grown = lives.filter((i) => now.age[i] >= ADULT);
  const small = lives.length - grown.length;
  const people = [...grown.map((i) => `${person(now.uid[i])} (${Math.floor(now.age[i] / LIFE_YEAR)})`), ...(small ? [some(small, "child", "children")] : [])];
  const lines = [["Lives here", people.length ? list(people) : "nobody right now"]];
  const inside = [];
  if (now.pile_look[t] >= 0) inside.push(lasts(now.pile[t]));
  if (now.wood?.[h] >= 1) inside.push(`${Math.floor(now.wood[h])} of ${WOODPILE} loads of firewood`);
  if (now.barrels?.[h] >= 1) inside.push(some(Math.floor(now.barrels[h]), "barrel"));
  const k = now.arms ? now.arms.tile.findIndex((at, row) => at === t && weapons(now.arms, row)) : -1;
  if (k >= 0) inside.push(weapons(now.arms, k));
  lines.push(["Inside", inside.length ? list(inside) : "no stores"]);
  const more = [];
  if (theirs.homes.length > 1) more.push(some(theirs.homes.length - 1, "home"));
  if (theirs.walls.length) more.push(some(theirs.walls.length, "piece of wall", "pieces of wall"));
  const outside = theirs.heaps.filter((at) => now.home[at] < 0);
  if (outside.length) more.push(some(outside.length, "heap of food", "heaps of food"));
  const lying = theirs.arms.filter((row) => now.home[now.arms.tile[row]] < 0);
  if (lying.length) more.push(`${weapons(now.arms, ...lying)} on the ground`);
  if (more.length) lines.push(["Also theirs", list(more)]);
  if (theirs.thieves.length) lines.push(["Stolen", `${list(theirs.thieves.map((i) => fullName(now, i)))} ${theirs.thieves.length > 1 ? "have" : "has"} some of their food`]);
  const away = now.tick - now.kept[h];
  const left = Math.ceil((24 * (GIVEN_UP - away)) / DAY);
  if (away > DAY / 8) lines.push(["Left alone", left > 0 ? `since ${hour(now.kept[h])}. If nobody comes back in ${left} h, anyone can have it.` : "for a day. Anyone can have it now."]);
  lines.push(["Door", door(now, h)]);
  return { name: `The ${family(house)} family`, house, lines };
}

/** What lies or stands on a tile and whose it is, as lines to read, or null. */
export function aboutTile(now, t) {
  const whose = (code) => `Belongs to ${named(now, code)}`;
  if (now.arms) {
    const k = now.arms.tile.findIndex((at, row) => at === t && weapons(now.arms, row));
    if (k >= 0) return [capital(weapons(now.arms, k)), whose(now.arms.whose[k])];
  }
  if (now.pile_look[t] >= 0) return [capital(lasts(now.pile[t])), whose(now.pile_whose[t])];
  const k = now.works ? now.works.tile.findIndex((at, row) => at === t && now.works.wood[row] + now.works.stone[row] > 0) : -1;
  if (k < 0) return null;
  const { wood, stone, gate, house } = now.works;
  return [`${gate[k] ? "Fence with a door" : "Wall"}, ${some(Math.ceil(wood[k] + stone[k]), "load")}`, house[k] >= 0 ? `Raised by the ${family(house[k])} family` : "Nobody's"];
}

const capital = (text) => text[0].toUpperCase() + text.slice(1);

/** The middle of all that a family has, and how far the farthest of it lies from there, in tiles. */
export function spread(now, land, house) {
  const all = belongings(now, house);
  const places = [...all.people.map((i) => [now.px[i], now.py[i]]), ...[...all.homes.map((h) => now.house[h]), ...all.heaps, ...all.walls.map((k) => now.works.tile[k])].map((t) => land.centre(t))];
  const [x, y] = [0, 1].map((k) => (Math.min(...places.map((p) => p[k])) + Math.max(...places.map((p) => p[k]))) / 2);
  return { x, y, reach: Math.max(...places.map((p) => Math.hypot(p[0] - x, p[1] - y))) };
}

/** One line about i: its family and home, and whom it robbed. */
export function aboutPerson(now, i) {
  const with_ = now.uid.reduce((n, _, j) => n + (j !== i && now.energy[j] > 0 && now.kin[j] === now.kin[i]), 0);
  const parts = [with_ ? `${some(with_, "relative")} at home` : "On their own"];
  const h = now.dwells[i] >= 0 ? now.home[now.dwells[i]] : -1;
  if (h < 0 || now.strength[h] <= 0) parts.push("no home");
  if (now.held[i] > 0 && now.loot[i]) parts.push(`carries food taken from ${named(now, now.loot[i])}`);
  return parts.join(", ");
}
