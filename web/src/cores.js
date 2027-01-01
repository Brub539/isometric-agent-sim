// The core buildings of a village: granary, charcoal pit, smithy and watchtower. How far each one is, what goes on in it
// and what lies there, for the picture and in words. What they cost and do is up to the engine's table.

import { aboutCenter } from "./parts.js";
import { fullName, lasts } from "./owners.js";

export const [CENTER, GRANARY, PIT, SMITHY, TOWER] = [6, 7, 9, 10, 11]; // by their numbers in the table of sizes
export const CORES = [GRANARY, PIT, SMITHY, TOWER, CENTER];
const NAMES = { [CENTER]: "Village center", [GRANARY]: "Granary", [PIT]: "Charcoal pit", [SMITHY]: "Smithy", [TOWER]: "Watchtower" };
/** The homes that the table is about too. */
const HOMES = { 1: "Hut", 2: "House" };
const WHOLE = 3; // strength of one that lacks nothing
const RACK = 8; // blades that a smithy keeps, as in the engine
const COAL_ROOM = 8;
const SOUNDING = 14; // ticks for which one sees who calls

/** Of the engine's table of what they cost and do: the lines that the picture needs, until the table has been read. */
export const FACTS = { granaryRoom: 120, pitTakes: 4, hornReach: 48, drumReach: 20 };
const LINES = { granaryRoom: 2, pitTakes: 9, hornReach: 22, drumReach: 25 };

/** The table as the engine tells it: for each line the building, what is in force, the usual value, the least and the most. */
export function factsOf(numbers, names) {
  const words = new TextDecoder().decode(Uint8Array.from(names)).split("\n");
  const all = words.map((name, k) => {
    const [of, value, usual, least, most] = numbers.slice(k * 5, k * 5 + 5);
    return { name, of: NAMES[of] ?? HOMES[of], value, usual, least, most };
  });
  for (const [name, k] of Object.entries(LINES)) FACTS[name] = all[k].value;
  return all;
}

/** Which core building home h is, or 0. */
export const core = (now, h) => (h >= 0 && now.strength[h] > 0 ? (now.what?.[h] ?? 0) : 0);

const NOTHING = { wood: 0, coal: 0, blades: 0, points: 0 };
/** What lies in core building h. */
const inside = (now, h) => now.wares?.get(h) ?? NOTHING;

/** Is there a horn on tile t? */
const horn = ({ arms }, t) => arms?.horn?.[arms.tile.indexOf(t)] > 0;

/** All that stand on the island, each as a site for the picture. */
export function cores(now) {
  if (!now.what?.some((what) => what > 0)) return [];
  const all = [];
  now.house.forEach((t, h) => {
    const what = core(now, h);
    if (!what || what === CENTER) return; // that one is drawn part by part: see center.js
    const lit = what === PIT ? now.smolders[h] > 0 : what === SMITHY && now.up[h] > 0 && inside(now, h).coal > 0 && busy(now, h);
    const full = {
      [GRANARY]: (now.pile_look[t] >= 0 ? now.pile[t] : 0) / FACTS.granaryRoom,
      [PIT]: inside(now, h).wood / FACTS.pitTakes,
      [SMITHY]: inside(now, h).blades / RACK,
      [TOWER]: horn(now, t) ? 1 : 0,
    }[what];
    const more = what === TOWER ? now.drum[h] : inside(now, h).coal / COAL_ROOM;
    all.push({ what, corner: now.corner[h], wide: now.wide[h], deep: now.deep[h], way: now.way[h], t, h, done: now.up[h] > 0 ? 1 : now.strength[h] / WHOLE, lit, full, more });
  });
  return all;
}

/** Does anybody who is awake stand in building h? */
function busy(now, h) {
  const width = now.fire.length ** 0.5;
  for (let i = 0; i < now.px.length; i++) if (now.energy[i] > 0 && !now.asleep[i] && now.home[Math.floor(now.py[i]) * width + Math.floor(now.px[i])] === h) return true;
  return false;
}

/** What i sounds at this moment: 0 for nothing, 1 for a drum, 2 for a horn. */
export function sounds(now, i) {
  if (!(now.sounded?.[i] > now.tick - SOUNDING)) return 0;
  const width = now.fire.length ** 0.5;
  return now.horn[i] > 0 || horn(now, Math.floor(now.py[i]) * width + Math.floor(now.px[i])) ? 2 : 1;
}

const DANGERS = ["something", "strangers", "wild animals", "a fire"];
/** What somebody knows of an alarm, in words, or nothing. */
export function aboutAlarm(now, i) {
  if (!now.alarm) return [];
  if (sounds(now, i)) return [`calls everybody with ${sounds(now, i) === 2 ? "a horn" : "a drum"}`];
  if (now.tick - now.alarm[i] < 120) return [`heard the alarm: ${DANGERS[now.alarm_what[i]]}`];
  if (now.spies[i] >= 0) return [`sees ${DANGERS[now.spies_what[i]]} from up there`];
  return [];
}

/** Who stands in building h. */
function here(now, h) {
  const width = now.fire.length ** 0.5;
  const there = Array.from(now.px, (_, i) => i).filter((i) => now.energy[i] > 0 && now.home[Math.floor(now.py[i]) * width + Math.floor(now.px[i])] === h);
  return there.length ? [["There now", there.map((i) => fullName(now, i)).join(", ")]] : [];
}

const loads = (n, of) => `${Math.round(n * 10) / 10} ${n === 1 ? "load" : "loads"} of ${of}`;
/** What there is to say about core building h: a name and some lines, each a label and what stands beside it. */
export function aboutCore(now, h) {
  const [what, t] = [core(now, h), now.house[h]];
  const v = now.stores?.[h] ?? -1;
  const lines = [["Belongs to", v >= 0 ? "the village" : "nobody"]];
  if (what === CENTER) return { name: NAMES[what], lines: [...lines, ...aboutCenter(now, t), ...here(now, h)] };
  const share = Math.round((100 * now.strength[h]) / WHOLE);
  lines.push(["State", now.up[h] > 0 ? (share > 80 ? "sound" : `${share} of 100 parts left. It needs repairs.`) : `not finished: ${share} of 100 parts stand. It takes ${{ [GRANARY]: "wood and stone", [PIT]: "wood", [SMITHY]: "wood and stone", [TOWER]: "wood" }[what]}.`]);
  lines.push(...here(now, h));
  if (what === GRANARY) lines.push(["Food", now.pile_look[t] >= 0 ? lasts(now.pile[t]) : "none"], ["Mice", now.mice[h] > 0.5 ? "many. Nobody has been in for long." : now.mice[h] > 0.1 ? "some" : "none"]);
  if (what === PIT) lines.push(["Inside", now.smolders[h] > 0 ? "wood that smolders under earth" : inside(now, h).wood > 0 ? `${loads(inside(now, h).wood, "wood")}, not lit yet` : "nothing"], ["Charcoal", loads(inside(now, h).coal, "charcoal")]);
  if (what === SMITHY) lines.push(["Charcoal", loads(inside(now, h).coal, "charcoal")], ["On the rack", `${Math.floor(inside(now, h).blades)} blades, ${Math.floor(inside(now, h).points)} points for arrows`]);
  if (what === TOWER) lines.push(["To warn with", horn(now, t) ? "a horn" : now.drum[h] > 0 ? "a log drum" : "nothing hangs there"]);
  return { name: NAMES[what], lines };
}

const EDGE = 0.05; // tiles that stay free along the border of its squares, as in buildings.js
/** How high the platform of a watchtower of that size lies over the ground. */
export const platform = ({ wide, deep }) => 1.75 + 0.35 * (Math.min(wide, deep) / 2 - EDGE);
