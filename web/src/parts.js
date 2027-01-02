// The center of a village as the page speaks of it: which parts it has, in which bays, and who is in which room. The
// engine's table of parts is src/constants/center.rs. How they look is in center.js.

import { goal } from "./names.js";
import { fullName } from "./owners.js";

export const [HALL, OFFICE, STOREROOM, WORKSHOP, CELLAR, LOFT, WATCH, VAULT] = Array(8).keys();
const PARTS = [["Hall", 2], ["Stewards' room", 1], ["Storeroom", 1], ["Workshop", 1], ["Cellar", 1], ["Sleeping loft", 1], ["Tower", 1], ["Vault", 1]]; // with the bays that each takes
export const BAY = 2; // squares along a bay
export const BAYS = [3, 2]; // across and deep
const HEAD = 10; // numbers of a center before those of its parts
const EACH = 6;

/** What the engine tells about all centers, by the tile of their hall. */
export function centersOf(numbers) {
  const all = new Map();
  for (let at = 0; numbers && at < numbers.length; ) {
    const [tile, corner, way, homes, allowed, ...more] = numbers.slice(at, at + HEAD);
    const n = more.pop();
    const core = more.pop(); // the part in which the village core lies, or -1
    const parts = Array.from({ length: n }, (_, k) => {
      const [kind, x, y, floor, done, made] = numbers.slice(at + HEAD + k * EACH, at + HEAD + (k + 1) * EACH);
      // As seen by whoever stands before the door: from left to right, and 1 for the row in front.
      const [u, v] = way === 0 ? [x, y] : [BAYS[0] - x - PARTS[kind][1], BAYS[1] - 1 - y];
      return { kind, u, v, wide: PARTS[kind][1], floor, done, made };
    });
    all.set(tile, { tile, corner, way, homes, allowed, runs: more.filter((uid) => uid >= 0), parts, core: parts[core] });
    at += HEAD + n * EACH;
  }
  return all;
}

/** Lines about the center whose hall stands on tile t, each a label and what stands beside it. */
export function aboutCenter(now, t) {
  const center = now.centers?.get(t);
  if (!center) return [];
  const names = (all) => all.map(({ kind }) => PARTS[kind][0].toLowerCase()).join(", ");
  const [stand, begun] = [center.parts.filter((p) => p.done >= 1), center.parts.filter((p) => p.done < 1)];
  const lines = [["Homes", `${center.homes} of ${center.allowed} that the village may have`]];
  if (stand.length) lines.push(["Rooms", names(stand)]);
  const [stone, turning] = [2, 1].map((made) => center.parts.filter((p) => p.made === made));
  if (stone.length) lines.push(["Of stone", names(stone)]);
  if (turning.length) lines.push(["Stone for", names(turning)]);
  if (begun.length) lines.push(["Being built", `${names(begun)}, ${Math.round(100 * begun[0].done)} of 100 parts`]);
  if (center.core) lines.push(["Village core", `hidden in the ${PARTS[center.core.kind][0].toLowerCase()}`]);
  const runs = center.runs.map((uid) => fullName(now, now.uid.indexOf(uid))).filter(Boolean);
  if (runs.length) lines.push(["Runs the village", runs.join(", ")]);
  return lines;
}

/** From a place in the building, counted from its middle as seen from before the door, to one on the island. */
export function placed({ corner, way }, land, x, z) {
  const [cx, cy] = [(corner % land.width) + (BAYS[0] * BAY) / 2, ((corner / land.width) | 0) + (BAYS[1] * BAY) / 2];
  return way === 0 ? [cx + x, cy + z] : [cx - x, cy - z];
}
/** The middle of a part, counted from the middle of the building. */
export const middle = ({ u, v, wide }) => [(u + wide / 2 - BAYS[0] / 2) * BAY, (v + 0.5 - BAYS[1] / 2) * BAY];

export const DEEP = 1; // tiles from the floor of a cellar up to the ground
export const ROOM = 1.02; // and from the floor of a room to the boards over it
/** How high the floor of a part lies over the ground. */
export const floorOf = ({ floor }) => (floor < 0 ? floor * DEEP : floor * ROOM);
/** The part right over this one, or under it with `step` -1. */
export const next = (center, p, step = 1) => center.parts.find((q) => q.done >= 1 && q.floor === p.floor + step && q.u === p.u && q.v === p.v);

// Where one sits or stands in each room, from its middle, and which way one looks: 0 is towards the door.
const turnTo = (x, z, [a, b]) => Math.atan2(a - x, b - z);
const SEATS = {
  [OFFICE]: [[0, -0.52, 0], [-0.55, 0.12, Math.PI / 2], [0.55, 0.12, -Math.PI / 2]],
  [STOREROOM]: [[0, 0.3, Math.PI], [0.45, 0.45, Math.PI], [-0.45, 0.45, Math.PI]],
  [WORKSHOP]: [[-0.15, 0.1, Math.PI], [0.4, 0.45, -0.6], [-0.5, 0.5, 0.5]],
  [LOFT]: [[-0.5, -0.3, 0], [0.5, -0.3, 0], [0, -0.3, 0]],
  [WATCH]: [[0, 0.3, 0], [0.3, -0.2, 2.2], [-0.3, -0.2, -2.2]],
};
const RING = Array.from({ length: 12 }, (_, k) => {
  const angle = ((k * 5) % 12) * (Math.PI / 6) + 0.26;
  const [x, z] = [1.12 * Math.sin(angle), 0.52 * Math.cos(angle)];
  return [x, z, turnTo(x, z, [0, 0])];
});
const AT_BENCH = new Set(["Stone tool", "Iron edge", "Barrel", "Spear", "Bow", "Handiwork", "Log drum"].map(goal));
const GUARDS = goal("Stand guard");
const WITH_GOODS = new Set(["Put things by", "Carry goods", "Fetch its due"].map(goal));

/** The room in which forager i has something to do. */
export function roomFor(center, now, i) {
  const has = (kind) => center.parts.find((p) => p.kind === kind && p.done >= 1);
  if (now.asleep[i] > 0) return has(LOFT);
  if (center.runs.includes(now.uid[i])) return has(OFFICE);
  if (now.aim[i] === GUARDS) return has(WATCH);
  if (AT_BENCH.has(now.aim[i])) return has(WORKSHOP);
  return WITH_GOODS.has(now.aim[i]) ? has(STOREROOM) : undefined;
}

/** Where forager i is drawn who is in this center, among those who are in there, and which way it looks. */
export function seatIn(center, land, now, i, inside) {
  const hall = center.parts[0];
  const room = roomFor(center, now, i) ?? hall;
  const k = inside.filter((j) => (roomFor(center, now, j) ?? hall) === room).indexOf(i);
  const seats = SEATS[room.kind] ?? RING;
  const [x, z, looks] = seats[Math.max(0, k) % seats.length];
  const [mx, mz] = middle(room);
  const [px, py] = placed(center, land, mx + x, mz + z);
  return { x: px, y: py, high: floorOf(room), looks: looks + (center.way * Math.PI) / 2 };
}
