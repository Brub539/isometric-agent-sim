// What somebody does through the day, in words: one line for each new thing, with the hour.

import { DAWN_TO_DUSK, DAY, FOREST, MARSH, PROP, act } from "./names.js";

const KEPT = 6; // lines
const IDLE = 10; // ticks from which on a walk or a rest is worth a line
const DAWN = 6; // the hour at which a day begins
const SHARP = 1; // of the cut of a stone: blocks from here on
const names = ["Eat", "Drink", "Take", "Give", "Hit", "Make", "Fire", "Farm", "Build", "Child", "Store", "Hunt", "Break in", "Hew", "Pour", "Dig", "Put down", "Set down", "Eat held", "Lift", "Wrap", "Inter"];
const ACT = Object.fromEntries(names.map((name) => [name, act(name)]));

/** The hour of a tick as people read it. The light goes at eight in the evening. */
export function clock(tick) {
  const minutes = Math.floor((DAWN + (24 * (tick % DAY)) / DAY) * 60) % 1440;
  return `${String(Math.floor(minutes / 60)).padStart(2, "0")}:${String(minutes % 60).padStart(2, "0")}`;
}

/** How long it is until dark, or until light by night, in hours to read. */
export function untilTurn(tick) {
  const at = (tick % DAY) / DAY;
  const [what, left] = at < DAWN_TO_DUSK ? ["dark", DAWN_TO_DUSK - at] : ["light", 1 - at];
  const hours = Math.round(24 * left);
  return hours ? `${what} in ${hours} h` : `${what} soon`;
}

/** What i has on its shoulder, or null. */
export function carries({ load, rock, ore, cut, earth, bears }, i) {
  if (bears?.[i] >= 0) return "a body";
  if (!(load?.[i] > 0)) return null;
  if (earth?.[i]) return "earth";
  if (!rock[i]) return "wood";
  return ore?.[i] ? "iron ore" : cut?.[i] >= SHARP ? "stone blocks" : "stone";
}

/** What i is doing: a line to read, and whether it is only passing the time or on its way. */
export function doing(now, i, tile, kind) {
  if (now.asleep[i] > 0) return ["Sleeps", false];
  const what = carries(now, i);
  const last = now.last_action[i];
  if (now.climbed?.[i] > 0) return ["Climbs", false];
  if (last >= 1 && last <= 8) {
    if (what) return [`Carries ${what}`, false];
    return now.held_look[i] >= 0 && now.held[i] > 0 ? ["Carries food", false] : ["Walks", true];
  }
  if (last === ACT.Make) {
    if (now.rungs_at?.[i] >= 0) return ["Makes a ladder", false];
    if (what === "iron ore") return ["Smelts iron at a fire", false];
    if (what === "stone") return ["Cuts stone into blocks", false];
    if (what === "wood") return [now.home[tile] >= 0 ? "Makes a barrel" : "Makes a bow and arrows", false];
    return [kind === MARSH ? "Weaves a pail from reeds" : kind === FOREST ? "Carves a spear" : "Makes a stone tool", false];
  }
  if (last === ACT.Take && now.loot?.[i]) return ["Takes food that belongs to others", false];
  if (last === ACT.Hew) return [what ? `Wins ${what}` : "Works at rock or trees", false];
  if (last === ACT.Build) return [what ? `Builds with ${what}` : "Builds", false];
  const said = {
    [ACT.Eat]: "Eats", [ACT["Eat held"]]: "Eats", [ACT["Set down"]]: "Puts its load down", [ACT.Drink]: "Drinks", [ACT.Take]: "Picks up food", [ACT.Give]: "Gives food away", [ACT.Hit]: "Strikes somebody",
    [ACT.Fire]: "Feeds a fire", [ACT.Farm]: "Works in a field", [ACT.Child]: "Is with a partner", [ACT.Store]: "Stores food",
    [ACT.Hunt]: "Hunts", [ACT["Break in"]]: "Breaks a door or wall", [ACT.Pour]: "Pours water", [ACT["Put down"]]: "Puts up a fence or wall", [ACT.Dig]: "Digs", [PROP]: "Sets a pillar", [ACT.Plant]: "Sets young trees",
    [ACT.Lift]: "Takes up a body", [ACT.Wrap]: "Lays somebody into an animal's body", [ACT.Inter]: "Digs a grave",
  };
  return said[last] ? [said[last], false] : ["Rests", true];
}

export class Diary {
  constructor() {
    this.lines = [];
    this.now = null;
  }

  /** After every tick, while somebody is followed. True if there is something new to read. */
  read(now, i, land) {
    const at = land.tile(now.px[i], now.py[i]);
    const [text, idle] = doing(now, i, at, land.kind[at]);
    if (this.now?.text !== text) this.now = { text, idle, tick: now.tick, told: false };
    const it = this.now;
    if (it.told || (it.idle && now.tick - it.tick < IDLE)) return false;
    it.told = true;
    // Back at the same thing after a short break: no new line.
    if (this.lines.at(-1)?.text === text) return false;
    this.lines.push({ text, hour: clock(it.tick) });
    if (this.lines.length > KEPT) this.lines.shift();
    return true;
  }
}
