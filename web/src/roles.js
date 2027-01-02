// What each of those in a building is there for, read from what the engine says that they are at: who works, who waits
// for that, who fetches something from the store, who talks to whom. Where in the room that is done is in rooms.js.

import { ADULT, TRADES, goal } from "./names.js";
import { HALL, OFFICE, STOREROOM, WATCH, WORKSHOP } from "./parts.js";

const goals = (...names) => new Set(names.map(goal));
const MAKES = goals("Stone tool", "Iron edge", "Barrel", "Spear", "Bow", "Handiwork", "Log drum");
const FORGES = goal("Iron edge");
const STORES = goals("Put things by", "Carry goods", "Fetch its due", "Pick up", "Bring stone", "Bring ore");
const TENDS = goals("Light a fire", "Firewood");
const MEALS = goals("Eat", "Drink");
const MEETS = goals("Keep company", "Court");
const [FEEDS, GUARDS] = ["Feed someone", "Stand guard"].map(goal);
const OF_WORK = 4; // what somebody is told: that there is work for them
const TALKS = 20; // ticks after a word for which two still stand together
const SMITH = TRADES.indexOf("smith");

/** What is being made, by its goal: which of the pieces on the bench it is. See PIECE in insides.js. */
export const PIECES = new Map(["Iron edge", "Stone tool", "Spear", "Bow", "Barrel", "Handiwork", "Log drum"].map((name, k) => [goal(name), k]));

/** With whom i talks, and what about: `hires` is whoever gives out work, `hired` whoever is asked. */
function talk(now, i, uids) {
  if (!now.talked_at) return null;
  if (now.tick - now.talked_at[i] <= TALKS && uids.has(now.talks_with[i])) return { role: now.told[i] === OF_WORK ? "hires" : "talks", to: uids.get(now.talks_with[i]) };
  for (const j of uids.values()) if (j !== i && now.talks_with[j] === now.uid[i] && now.tick - now.talked_at[j] <= TALKS) return { role: now.told[j] === OF_WORK ? "hired" : "talks", to: j };
  return null;
}

/**
 * What i does in a room of that kind, and the row of whoever it does it with. `uids`: the rows of all who are in there.
 * The roles: sleeps, forges, makes, waits, learns, teaches, runs, hires, hired, guards, stores, eats, tends, feeds, talks, rests.
 */
export function roleOf(now, i, kind, uids, center) {
  const aim = now.aim[i];
  if (now.asleep[i] > 0) return { role: "sleeps" };
  // An engine that knows who works where says so itself.
  const told = now.works_as?.(i);
  if (told) return { ...told, to: uids.get(told.with) };
  if (MAKES.has(aim)) {
    const master = uids.get(now.master?.[i]);
    if (master !== undefined && MAKES.has(now.aim[master])) return { role: "learns", to: master };
    return { role: kind === "smithy" && aim === FORGES && now.trade?.[i] === SMITH ? "forges" : "makes" };
  }
  const word = talk(now, i, uids);
  if (word && word.role !== "talks") return word;
  if (center?.runs.includes(now.uid[i])) return { role: "runs" };
  if (aim === FEEDS) return { role: "feeds", to: [...uids.values()].find((j) => j !== i && now.age[j] < ADULT) };
  if (STORES.has(aim)) return { role: "stores" };
  if (MEALS.has(aim)) return { role: "eats" };
  if (TENDS.has(aim)) return { role: "tends" };
  if (word) return word;
  if (MEETS.has(aim)) return { role: "talks", to: uids.get(now.mate?.[i]) };
  if (aim === GUARDS) return { role: "guards" };
  // Whoever has nothing else to do in a smithy is there for what is made in it.
  return { role: kind === "smithy" ? "waits" : "rests" };
}

/** In which room of a center that is done, or undefined where it is the hall. */
export const ROOM_FOR = { runs: OFFICE, hires: OFFICE, hired: OFFICE, guards: WATCH, makes: WORKSHOP, forges: WORKSHOP, learns: WORKSHOP, stores: STOREROOM, rests: HALL };
/** What will do where there is no place of its own for it. */
export const LIKE = { forges: "makes", learns: "waits", hired: "waits", hires: "runs", feeds: "talks", tends: "talks", eats: "rests", talks: "rests", guards: "waits", waits: "rests" };
