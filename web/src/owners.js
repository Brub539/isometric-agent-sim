// Whose things are, and what a family has: read from the engine's numbers, and said in words.

import { ROCKS } from "./below.js";
import { family, person } from "./calling.js";
import { HUT } from "./house.js";
import { ADULT, ANIMALS, DAY, LIFE_YEAR, SNAKE, WOLF, goal } from "./names.js";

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
  if (days >= 1.75) return `${Math.round(days)} days of food`;
  if (days >= 0.75) return "a day of food";
  return days >= 0.3 ? "half a day of food" : "a bite of food";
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
  if (now.strength[h] < HUT) return "none";
  if (now.door[h] <= 0) return "broken";
  return "shut";
}

/** How many people have set out to put out a fire somewhere on the island, to read. */
function helpers(now) {
  const all = now.uid.reduce((n, _, i) => n + (now.energy[i] > 0 && now.aim[i] === goal("Put out a fire")), 0);
  return all ? `${all} on the way` : "nobody is coming";
}

/** What there is to say about home h: a name and some lines, each a label and what stands beside it. */
export function aboutHome(now, h, hour) {
  const t = now.house[h];
  if (now.owner[h] < 0) return { name: "Empty home", house: -1, lines: [["Owner", "nobody"]] };
  const house = now.housed[h];
  const theirs = belongings(now, house);
  const lives = theirs.people.filter((i) => now.dwells[i] === t);
  const grown = lives.filter((i) => now.age[i] >= ADULT);
  const small = lives.length - grown.length;
  const people = [...grown.map((i) => `${person(now.uid[i])} (${Math.floor(now.age[i] / LIFE_YEAR)})`), ...(small ? [some(small, "child", "children")] : [])];
  const lines = now.blaze[t] > 0 ? [["On fire", helpers(now)]] : [];
  lines.push(["Lives here", people.length ? list(people) : "nobody now"]);
  const inside = [];
  if (now.pile_look[t] >= 0) inside.push(lasts(now.pile[t]));
  if (now.wood?.[h] >= 1) inside.push(`${Math.floor(now.wood[h])} firewood`);
  if (now.barrels?.[h] >= 1) inside.push(some(Math.floor(now.barrels[h]), "barrel"));
  if (now.kettle?.[h] > 0) inside.push("a copper kettle that boils the poison out of food");
  else if (now.pot?.[h] > 0) inside.push("a cooking pot");
  if (now.herbs_kept?.[h] >= 1) inside.push("healing herbs");
  const ore = now.lying?.filter(([at, , loads]) => at === t && loads >= 1) ?? [];
  for (const [, rock, loads] of ore) inside.push(some(Math.floor(loads), `load of ${ROCKS[rock][0].toLowerCase()}`, `loads of ${ROCKS[rock][0].toLowerCase()}`));
  const k = now.arms ? now.arms.tile.findIndex((at, row) => at === t && weapons(now.arms, row)) : -1;
  if (k >= 0) inside.push(weapons(now.arms, k));
  lines.push(["Inside", inside.length ? list(inside) : "nothing"]);
  const more = [];
  if (theirs.homes.length > 1) more.push(some(theirs.homes.length - 1, "home"));
  if (theirs.walls.length) more.push(some(theirs.walls.length, "piece of wall", "pieces of wall"));
  const outside = theirs.heaps.filter((at) => now.home[at] < 0);
  if (outside.length) more.push(some(outside.length, "heap of food", "heaps of food"));
  const lying = theirs.arms.filter((row) => now.home[now.arms.tile[row]] < 0);
  if (lying.length) more.push(`${weapons(now.arms, ...lying)} on the ground`);
  if (more.length) lines.push(["Also theirs", list(more)]);
  if (theirs.thieves.length) lines.push(["Stolen", `food, by ${list(theirs.thieves.map((i) => person(now.uid[i])))}`]);
  const away = now.tick - now.kept[h];
  const left = Math.ceil((24 * (GIVEN_UP - away)) / DAY);
  if (away > DAY / 8) lines.push(["Left alone", left > 0 ? `since ${hour(now.kept[h])}, free in ${left} h` : "free to take"]);
  lines.push(["Door", door(now, h)]);
  return { name: `The ${family(house)} family`, house, lines };
}

const TAME = 0.5; // how calm an animal is that is used to people, as in the engine
const LIVES = { [WOLF]: "Hunts boars, cattle and people", [SNAKE]: "Eats mice, and kills wolf cubs" };
const GROWN = 400; // ticks after which an animal is grown, as in the engine

/** What animal stands on a tile, or close by, and whose it is, or null. `at`: in tiles. */
export function aboutAnimal(now, [x, y]) {
  let [best, near] = [-1, 0.8];
  for (let a = 0; a < now.ax.length; a++) {
    const far = now.afood[a] > 0 && !now.ahid?.[a] ? Math.hypot(now.ax[a] - x, now.ay[a] - y) : Infinity;
    if (far < near) [best, near] = [a, far];
  }
  if (best < 0) return null;
  const name = `${now.aage[best] < GROWN ? "Young " : ""}${ANIMALS[now.akind[best]][0]}`;
  const whose = now.aowner?.[best] >= 0 ? `of the ${family(now.aowner[best])} family` : "wild";
  if (now.taught?.[best] >= 0.99 && now.aowner[best] >= 0) return [`Ox, ${whose}`, atWork(now, now.aowner[best])];
  return [`${capital(name.toLowerCase())}, ${whose}`, LIVES[now.akind[best]] ?? (now.acalm?.[best] >= TAME ? "Tame" : now.acalm?.[best] < 0 ? "Very wary of people" : "Afraid of people")];
}

/** What an ox of that family does for it. */
function atWork(now, house) {
  const p = now.teams ? now.teams.house.indexOf(house) : -1;
  const has = p < 0 ? [] : [now.teams.plow[p] > SOUND && "a plow", now.teams.sledge[p] > SOUND && "a sledge"].filter(Boolean);
  if (!has.length) return "Trained, nothing to pull yet";
  const beds = Math.round(now.teams.plowed[p]);
  return `Pulls ${list(has)}${beds ? `, ${some(beds, "bed")} plowed` : ""}`;
}

/** What lies or stands on a tile and whose it is, as lines to read, or null. */
export function aboutTile(now, t) {
  const whose = (code) => `Of ${named(now, code)}`;
  if (now.arms) {
    const k = now.arms.tile.findIndex((at, row) => at === t && weapons(now.arms, row));
    if (k >= 0) return [capital(weapons(now.arms, k)), whose(now.arms.whose[k])];
  }
  if (now.blaze[t] > 0) return ["Fire", capital(helpers(now))];
  const b = now.buckets ? now.buckets.tile.findIndex((at, row) => at === t && now.buckets.sound[row] > 0) : -1;
  if (b >= 0) return [now.buckets.water[b] > 0.05 ? `Bucket, ${Math.round((100 * now.buckets.water[b]) / now.buckets.sound[b])}% full` : "Empty bucket", whose(now.buckets.whose[b])];
  if (now.pile_look[t] >= 0) return [capital(lasts(now.pile[t])), whose(now.pile_whose[t])];
  if (now.hay?.[t] >= 12) return [now.hay[t] >= 60 ? "Stack of hay" : "Hay", "Winter feed for animals"];
  const line = now.lines?.find(({ mouth, path }) => mouth === t || path.some((at) => at.t === t));
  if (line) return aboutLine(now, line);
  const k = now.works ? now.works.tile.findIndex((at, row) => at === t && now.works.wood[row] + now.works.stone[row] > 0) : -1;
  if (k < 0) return null;
  const { wood, stone, gate, house, rails, village } = now.works;
  if (rails?.[k]) return [gate[k] ? "Gate of a pen" : "Fence of a pen", house[k] >= 0 ? `Of the ${family(house[k])} family` : "Nobody's"];
  if (village?.[k] >= 0) return [gate[k] ? "Gate of the village" : "Wall of the village", gate[k] ? "Lets its own people through" : `${some(Math.ceil(wood[k] + stone[k]), "load")}, strangers have to climb`];
  return [`${gate[k] ? "Fence with a door" : "Wall"}, ${some(Math.ceil(wood[k] + stone[k]), "load")}`, house[k] >= 0 ? `Of the ${family(house[k])} family` : "Nobody's"];
}

/** The track of a mine, or its entrance: what the cart brought home so far, and what is in it now. */
function aboutLine(now, { step, out, hauled, made, load, lode, by, drawn, path }) {
  const loads = (many) => some(Math.round(many), "load");
  const laid = path.filter(({ sound }) => sound >= 0.25).length;
  const name = step >= 3 ? "Track from mine to store" : path.length ? `Track, ${laid} of ${path.length} laid` : "Mine";
  const ore = load > 0 ? `${loads(load)} of ${ROCKS[lode][0].toLowerCase()} in the cart` : "empty cart";
  const who = by < 0 ? "" : drawn ? `, pulled by an ox` : ", being pushed";
  const cart = made >= 1 ? `${capital(ore)}${who}` : "No cart yet";
  return [name, cart, `${loads(out)} dug, ${Math.round(hauled)} home by cart`];
}

const capital = (text) => text[0].toUpperCase() + text.slice(1);

/** The middle of all that a family has, and how far the farthest of it lies from there, in tiles. */
export function spread(now, land, house) {
  const all = belongings(now, house);
  const places = [...all.people.map((i) => [now.px[i], now.py[i]]), ...[...all.homes.map((h) => now.house[h]), ...all.heaps, ...all.walls.map((k) => now.works.tile[k])].map((t) => land.centre(t))];
  const [x, y] = [0, 1].map((k) => (Math.min(...places.map((p) => p[k])) + Math.max(...places.map((p) => p[k]))) / 2);
  return { x, y, reach: Math.max(...places.map((p) => Math.hypot(p[0] - x, p[1] - y))) };
}

/** What a trade is called for whoever learns it, in the order of the engine. */
const CRAFTS = ["woodwork", "stonework", "ironwork", "fieldwork", "hunting", "carrying", "storekeeping"];
const GIFTED = 0.6; // of 1: from here on a gift is worth telling
const FEELS = 0.12; // liking and fear below which nobody shows any

/** What somebody shows who likes, from -1 to 1, and fears another so much: 0 well, 1 ill, 2 with fear or -1, and how much. */
export function feels(liked, feared) {
  if (feared > Math.max(Math.abs(liked), FEELS)) return [2, feared];
  return Math.abs(liked) > FEELS ? [liked > 0 ? 0 : 1, Math.abs(liked)] : [-1, 0];
}

/** What i has a gift for, whom it learns from or teaches, and by how many it is liked, disliked and feared: `thinks` has two
 * numbers for each, as the engine's `regarded` gives them. */
function standingOf(now, i, thinks) {
  if (!now.practice) return [];
  const parts = [];
  if (now.trade[i] < 0) {
    const gifts = CRAFTS.map((_, t) => now.gift[CRAFTS.length * i + t]);
    const most = gifts.indexOf(Math.max(...gifts));
    if (gifts[most] > GIFTED) parts.push(`gift for ${CRAFTS[most]}`);
  }
  const master = now.master[i] >= 0 ? now.uid.indexOf(now.master[i]) : -1;
  if (master >= 0) parts.push(`learns from ${person(now.master[i])}`);
  const helpers = [...now.master.keys()].filter((j) => now.master[j] === now.uid[i] && now.energy[j] > 0);
  if (helpers.length) parts.push(`teaches ${list(helpers.map((j) => person(now.uid[j])))}`);
  const counts = [0, 0, 0];
  for (let j = 0; j < (thinks?.length ?? 0) / 2; j++) counts[feels(thinks[2 * j], thinks[2 * j + 1])[0]]++;
  ["liked", "disliked", "feared"].forEach((how, k) => counts[k] && parts.push(`${how} by ${counts[k]}`));
  return parts;
}

/** What there is to say about i, in a few short pieces: its family and home, who likes it, and whether it robbed anybody. */
export function aboutPerson(now, i, thinks) {
  const with_ = now.uid.reduce((n, _, j) => n + (j !== i && now.energy[j] > 0 && now.kin[j] === now.kin[i]), 0);
  const parts = [with_ ? `family of ${with_ + 1}` : "on their own"];
  const h = now.dwells[i] >= 0 ? now.home[now.dwells[i]] : -1;
  if (h < 0 || now.strength[h] <= 0) parts.push("no home");
  parts.push(...standingOf(now, i, thinks));
  if (now.held[i] > 0 && now.loot[i]) parts.push("carries stolen food");
  return parts;
}
