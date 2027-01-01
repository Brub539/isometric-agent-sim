// The development map: what a village can come to, buildings and trades, and what each needs first. The table and the counts are
// the engine's (constants/advances.rs, evolution/advances.rs). Here are its places on the map, its pictures and its words.
// The averages are counted on many test islands beforehand: data/advances.json.

import { el } from "./dom.js";
import { aboutJobs, jobsOf } from "./jobs.js";
import { DAY, GOODS } from "./names.js";

const [COLUMNS, ROWS] = [5, 6];
const [WIDE, HIGH, GAP, LANE] = [66, 62, 7, 18]; // a tile, and the room beside and below it
const [MADE, NO_TRADE, COMING, PLANNED] = Array(4).keys(); // how far the world has it, in the order of the engine
const LATER = "Dashed: not in the world yet. Blue: being made.";
/** What counts as being there, for each side. */
const COUNTS = ["", "Somebody counts who did this work most of all for 4 days in a row. Dotted: people do it, but nobody gets better at it. "];
const BOTH = 1180; // pixels of width from which on both sides are seen, as in style.css
const HARDLY = 10; // percent of villages below which something is hardly used
/** Who looks after what, in the order of the planners of the engine. */
const PLANNERS = ["Head", "Food", "Store", "Building", "Craft", "Safety", "Health", "Explorer"];
const MARK = ["open", "begun", "first", "now", "most", "offered", "taken", "tried", "known", "know"];
const WORK = 2; // the third side: who does what
/** How a try ended, in the order of the engine, in the past, and how many of 100 do is written behind it. */
const ENDS = [
  "they finished it",
  "no wood, stone or ore was left near",
  "somebody was quicker or the way was blocked",
  "they got hungry",
  "they got thirsty, cold, tired or hurt",
  "strangers, a hunter, a fire or a blow startled them",
  "a child cried or somebody called them",
  "night fell or a storm began",
  "they thought again and chose something else",
  "they died",
];

/** In the order of the engine: where it is on the map, its picture as lines in a square of 24, and what it gives. */
const ALL = [
  ["Hut", 2, 0, "M3 12 12 4l9 8M6 10v10h12V10M10 20v-5h4v5", "A roof against cold and rain, a place to sleep and to keep a little food."],
  ["House", 3, 1, "M3 11 12 4l9 7M5 10v10h14V10M16 6V3h3v6M8 20v-5h3v5M14 14h3", "Warmer than a hut, room for twelve, and food keeps in it. It takes twelve loads on top of a hut."],
  ["Field", 0, 0, "M12 12V5M12 8.5c-2 0-3-1-3-3 2 0 3 1 3 3 0-2 1-3 3-3 0 2-1 3-3 3M3 20c2-5 5-8 9-8s7 3 9 8M8.5 20c.5-4 1.5-7 3.5-8 2 1 3 4 3.5 8", "Grain in autumn, and some food all summer. Here: six beds that somebody keeps up."],
  ["Barrel", 1, 1, "M7 3h10c2 5 2 13 0 18H7C5 16 5 8 7 3zM5.7 8.5h12.6M5.7 15.5h12.6", "Food lasts far longer in it. A salted larder does the same."],
  ["Pen", 0, 1, "M4 8v12M10 6v14M15 6v14M21 8v12M2 11h20M2 16h20", "A closed fence, so that animals stay and wolves don't get in."],
  ["Ox and plow", 0, 2, "M4 5c0 4 2 5 4 5h8c2 0 4-1 4-5M8 10c-1 5 1 10 4 10s5-5 4-10M10 13.5h.01M14 13.5h.01M10.5 17h3", "An ox pulls the plow and brings the grain home, so a field takes less work."],
  ["Boat", 1, 0, "M3 15h18l-3 5H6zM12 15V3l6 9h-6", "A way over water, and fish. It is quicker than walking from some 34 tiles on."],
  ["Mine", 3, 0, "M2 20 9 6l3 4 3-5 7 15zM9 20v-4a3 3 0 0 1 6 0v4", "Rich iron, coal, copper and salt from below ground. It lights up once ore is broken there."],
  ["Wall", 4, 0, "M3 7h18v13H3zM3 11.3h18M3 15.6h18M9 7v4.3M15 7v4.3M6 11.3v4.3M12 11.3v4.3M18 11.3v4.3M9 15.6V20M15 15.6V20", "Keeps animals and robbers out, or slows them. Here: six pieces in one village."],
  ["Gate", 4, 2, "M3 20V6h4v14M17 20V6h4v14M7 9h10M12 9v11M7 20h10M9.7 14.5h.01M14.3 14.5h.01", "A piece of wall with a door, which opens for the family that made it."],
  ["Burial ground", 0, 4, "M6 20V10a4 4 0 0 1 8 0v10M3 20h18M10 9v5M8 11h4M17 20v-6h3v6", "Keeps the dead away from homes and fields, so that fewer fall ill."],
  ["Village store", 2, 1, "M3 11 12 5l9 6v9H3zM8 20v-6h8v6M8 17h8", "One store for all, and with it the village: a steward, paid work, and all buildings further down."],
  ["Granary", 1, 2, "M5 9.5 12 3l7 6.5M6 9v7h12V9M8 16v5M16 16v5M9 12.5h6", "Room for 120 meals' worth of food, and hardly any of it rots."],
  ["Charcoal pit", 4, 4, "M3 20c1-6 5-8 9-8s8 2 9 8zM12 9c-2-2 2-3 0-6M16.5 10c-1-2 1-3 0-5", "Turns wood into the fuel that a smithy needs."],
  ["Smithy", 4, 3, "M3 8h13c0 0 1 3 5 3-1 3-5 3-7 3v3h2v3H7v-3h2v-3C6 14 4 12 3 8z", "Two good iron blades out of one load of ore. At an open fire iron turns out half as good."],
  ["Watchtower", 3, 2, "M7 21 9 10M17 21 15 10M8 16h8M6 10h12V6H6zM5 6l7-4 7 4", "A lookout sees robbers and wolves 20 tiles off by day and 12 by night."],
  ["Drum or horn", 4, 1, "M5 8c0-4 14-4 14 0v9c0 4-14 4-14 0zM5 8c0 4 14 4 14 0M8.5 11v8M15.5 11v8", "Wakes the village at night. With it some 65 of 100 know of robbers in time, without it next to nobody."],
  ["Village hall", 2, 2, "M2 12 12 4l10 8M4 11v9h16v-9M9 20v-5h6v5M12 4V1h4", "Where people get work and the village is run. With each part that is added there may be more homes."],
  ["Storeroom", 2, 3, "M3 4h18v16H3zM3 12h18M7 12V8h4v4M14 12V9h3v3M6 20v-4h5v4M14 20v-5h4v5", "More room for the store or the granary."],
  ["Workshop", 2, 4, "M4 5h9v4H4zM8 9v11M14 20h6M17 20v-7M13.5 13h7l-1.5-3h-4z", "Work in wood, stone and iron is learnt faster there. The tannery of the design is part of it."],
  ["Cellar", 1, 5, "M2 7h20M5 7v4h4v4h4v4h8V7M17 11v4M15 13h4", "Food keeps longer below ground, and lasts when a village is shut in."],
  ["Hall tower", 2, 5, "M8 21V8h8v13M7 8V4h2v1.5h2V4h2v1.5h2V4h2v4zM10.5 21v-4h3v4M12 11v2", "The watchtower as a part of the hall: seen and heard from the middle of the village."],
  ["Castle", 3, 5, "M3 21V9h4v2h2V6h6v5h2V9h4v12zM10 21v-4a2 2 0 0 1 4 0v4M9 6V3.5M12 6V3.5M15 6V3.5", "Stone in place of wood, with walls around it."],
  ["Well", 0, 5, "M5 13h14l-1 8H6zM7 13V6M17 13V6M5 6l7-3 7 3M12 6v5", "Water when a river is far or cut off. Anybody can dig one."],
  ["Smokehouse", 1, 4, "M4 12 12 6l8 6v8H4zM8 16h8M9 16v2M12 16v2M15 16v2M12 6c-2-2 2-2 0-4.5", "Meat of autumn for the winter."],
  ["Mill", 1, 3, "M12 4a8 8 0 1 0 0 16 8 8 0 1 0 0-16M12 4v16M4 12h16M6.3 6.3l11.4 11.4M17.7 6.3 6.3 17.7", "More food out of the same grain, by a river that keeps running."],
  ["Kennel", 0, 3, "M5 4l3 4h8l3-4v8l-7 8-7-8zM9.5 12h.01M14.5 12h.01M11 16h2", "A tame wolf hears the quiet robber whom people miss."],
  ["Outpost", 3, 3, "M3 20h18M5 20l7-9 7 9M12 11V3l5 2-5 2", "Early warning and a bed by a mine, a far field or a hill."],
  ["Signal fire", 3, 4, "M6 20h12M8 20l2-5h4l2 5M12 13c-4-3 0-5-1-9 4 2 5 6 1 9", "Warns the next village from the top of a tower."],
  ["Market", 4, 5, "M6 5h12l2 5H4zM5 10v10M19 10v10M5 15h14M4 10c0 3 4 3 4 0 0 3 4 3 4 0 0 3 4 3 4 0 0 3 4 3 4 0", "Villages swap what each has for what it lacks."],
  ["Builder", 1, 0, "M7 21 15.5 7M12.5 4.5c3-1.5 7 0 8 3.5l-4 2-4.5-3z", "Huts, walls, barrels and village buildings, faster and with less waste."],
  ["Mason", 4, 1, "M4 13h9v7H4zM14 11l6-7M11.5 8.5l4 4", "Breaks and sets stone: houses, and the sharp stones of tools."],
  ["Smith", 4, 2, "M4 5h11v5H4zM9 10v11M15 6h3l3 3", "Makes iron, and burns the charcoal for it."],
  ["Farmer", 0, 0, "M12 21V5M12 9c-3 0-4-2-4-4 3 0 4 2 4 4zM12 9c3 0 4-2 4-4-3 0-4 2-4 4zM12 15c-3 0-4-2-4-4 3 0 4 2 4 4zM12 15c3 0 4-2 4-4-3 0-4 2-4 4z", "Keeps the fields up, which feeds the rest."],
  ["Hunter", 3, 0, "M7 3c9 3 9 15 0 18M7 3v18M4 12h17M18 9l3 3-3 3", "Brings home meat."],
  ["Carrier", 1, 3, "M9 6h6l1-3H8zM9 6c-5 4-6 14-2 15h10c4-1 3-11-2-15M10 13h4", "Brings grain, wood and water to where they are needed, so that others can stay at their work."],
  ["Steward", 2, 0, "M6 3h12v18H6zM9 7v5M11 7v5M13 7v5M15 7v5M8 11.5l8-3.5M9 17h6", "Keeps the store, sees what is missing and offers work for it. This is the village's planner so far."],
  ["Miner", 4, 0, "M4 8.5c5-5 11-5 16 0M12 5v16M10 4.8h4", "Breaks ore, props up tunnels and lays rails. The village sends the same people again, and feeds them from its store."],
  ["Herder", 0, 3, "M9 21V8a4 4 0 0 1 8 0c0 2-2 3-3 2", "Brings cattle home, tames them and keeps the pen."],
  ["Fisher", 2, 4, "M3 12c4-6 10-6 14 0-4 6-10 6-14 0zM17 12l4-4v8zM7.5 11h.01", "Builds boats and fishes, also through the ice."],
  ["Guard", 3, 3, "M12 3v18M12 3l6 3-6 3M7 12c-3 3-3 6 0 9M17 12c3 3 3 6 0 9", "When miners were struck or chased off, goes along with the next ones, waits at the entrance, and drives off whoever strikes them. Others keep watch at the store or up the tower."],
  ["Master", 4, 3, "M12 3l2.7 5.8 6.3.7-4.7 4.3 1.3 6.2L12 16.8 6.4 20l1.3-6.2L3 9.5l6.3-.7z", "Knows a trade so well that others learn from them."],
  ["Helper", 4, 4, "M8 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM3 20c0-6 2-8 5-8s5 2 5 8M17 13a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM15 20c0-3 .5-4 2-4 2.5 0 4 1 4 4", "Learns a trade beside a master, several times faster than alone."],
  ["Planner", 2, 1, "M5 21 12 4l7 17M8 14h8M12 4V2", "Marks where homes, lanes and buildings should stand, and decides what the village turns to next."],
  ["Storekeeper", 2, 2, "M8 15a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM12 11h9M18 11v4M15 11v3", "Counts what runs low. The steward does this so far."],
  ["Mayor", 2, 3, "M4 19h16M4 15.5l-1-8.5 5 4 4-6 4 6 5-4-1 8.5z", "Decides how much of the food goes out as pay and how much is kept for winter."],
  ["Forester", 0, 2, "M12 21v-6M12 3 6 10h3l-4 5h14l-4-5h3z", "Says which trees to fell, which to spare and where to plant."],
  ["Farm keeper", 0, 1, "M12 21v-9M12 12C7 12 5 9 5 5c5 0 7 3 7 7zM12 15c4 0 7-2 7-6-4 0-7 2-7 6z", "Says what to plant where, and where the dung goes."],
  ["Carpenter", 1, 1, "M3 8h12l6 8H9zM3 8v5l2-1 1 2.5 2-1 1 2.5", "Barrels, gates and carts. A builder does this so far."],
  ["Wall keeper", 1, 2, "M3 12h18v8H3zM3 16h18M9 12v4M15 12v4M12 16v4M12 12V4l5 2-5 2", "Says where walls and gates go."],
  ["Watch leader", 3, 4, "M4 9v6c8 0 12 2 15 5V4c-3 3-7 5-15 5zM7 15v4", "Places lookouts, and keeps the horn."],
  ["Fighter", 3, 1, "M12 3l7 3v6c0 5-4 8-7 9-3-1-7-4-7-9V6zM12 8v7M9 11h6", "Practices with others and teaches them. The training ground of the design is part of this."],
  ["Scout", 3, 2, "M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2zM9 4v14M15 6v14", "Looks at far places and brings back what is there."],
  ["Healer", 4, 5, "M10 4h4v6h6v4h-6v6h-4v-6H4v-4h6z", "Wounds close twice as fast under their care. No hut of its own is needed."],
  ["Cook", 0, 5, "M4 10h16v5a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5zM2 10h20M9 7c-1-2 1-2 0-4M14 7c-1-2 1-2 0-4", "Smokes meat for the winter."],
  ["Miller", 1, 5, "M4 13c0-5 16-5 16 0v4c0 5-16 5-16 0zM4 13c0 5 16 5 16 0M12 12.5h.01", "Runs the mill."],
  ["Wolf tamer", 0, 4, "M8 16.5c0-3 2-4 4-4s4 1 4 4-2 3-4 3-4 0-4-3zM5.5 11.5v.5M9.5 7v1M14.5 7v1M18.5 11.5v.5", "Raises wolves that guard homes."],
  ["Trader", 1, 4, "M12 3v18M7 21h10M4 7h16M4 7l-2 6h5zM20 7l-3 6h5z", "Carries goods between villages."],
  ["Maintainer", 2, 5, "M14 7.5a4.5 4.5 0 0 1 6-4.2l-3 3 1.2 1.5 3-3a4.5 4.5 0 0 1-6 5.7L7 19.5a2 2 0 0 1-3-3l9-8.3M5.5 18h.01", "Mends what is damaged, brings loose things to their place, finishes what others left and hands builders what they need."],
].map(([name, column, row, lines, gives]) => ({ name, column, row, lines, gives }));

const SEA = { ground: "#0f2730", tile: "#1b3b46", rim: "#3a5f6b", soft: "#9db9c1", ink: "#ffffff", warn: "#ffb08c", coming: "#7fb8ff" };
/** What a tile fills with, what it shines with, and the fill for what they had and lost: buildings, then trades. */
const LIT = [["#a4640d", "#ffcf70", "#55462a"], ["#16786a", "#7fe6d0", "#1f5551"]];

const plural = (n, one, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;
const list = (words) => (words.length < 2 ? words.join("") : `${words.slice(0, -1).join(", ")} and ${words.at(-1)}`);
const day = (tick) => `day ${Math.floor(tick / DAY) + 1}`;

/** The engine's table: how far each is made, what it needs, from which level on it may be chosen and who looks after it. */
function table(numbers) {
  let at = 0;
  const next = (n) => Array.from({ length: n }, () => numbers[at++]);
  return ALL.map(() => {
    const [made, trade, grown, level, planner, needs] = next(6);
    return { made, trade, grown, level, planner, needs: next(needs), takes: Array.from({ length: next(1)[0] }, () => next(2)) };
  });
}

const middle = ({ column, row }) => [column * (WIDE + GAP) + WIDE / 2, row * (HIGH + LANE) + HIGH / 2];

/** A way from one tile to the next that never runs behind a third: along the lanes between them. */
function way(from, to) {
  const [[x, y], [u, v]] = [middle(from), middle(to)];
  if (from.row === to.row && Math.abs(from.column - to.column) === 1) return `M${x} ${y}H${u}`;
  // Those of neighbouring tiles lie a little apart.
  const lane = y + HIGH / 2 + LANE / 2 + 2 * (from.column - 2);
  if (to.row === from.row + 1) return x === u ? `M${x} ${y}V${v}` : `M${x} ${y}V${lane}H${u}V${v}`;
  // Further down: beside the column of the one that it leads to, on the side where that comes from.
  const side = u + (to.column > from.column || (to.column === from.column && to.column === COLUMNS - 1) ? -1 : 1) * (WIDE + GAP) / 2;
  const above = v - HIGH / 2 - LANE / 2;
  return `M${x} ${y}V${lane}H${side}V${above + LANE / 2 + HIGH / 2}H${u}`;
}

/** One side of the map as a picture: `side` 0 for buildings, 1 for trades. `of(k)`: how tile k stands. */
export function picture(side, rows, of, picked) {
  const [fill, shine, lost] = LIT[side];
  const mine = ALL.map((_, k) => k).filter((k) => rows[k].trade === side);
  const lines = mine.flatMap((k) => rows[k].needs.filter((n) => rows[n].trade === side).map((n) => [n, k]));
  const wide = COLUMNS * (WIDE + GAP) - GAP;
  const high = ROWS * (HIGH + LANE) - LANE;
  const order = (a, b) => (of(a[1]).lit ? 1 : 0) - (of(b[1]).lit ? 1 : 0);
  const ways = lines.sort(order).map(([n, k]) => {
    const [from, to] = [of(n), of(k)];
    const near = picked === k || picked === n;
    const colour = near ? SEA.ink : from.lit && to.lit ? shine : to.later ? "#2c4b56" : "#47707d";
    return `<path d="${way(ALL[n], ALL[k])}" fill="none" stroke="${colour}" stroke-width="${near || to.lit ? 2.5 : 2}" stroke-linejoin="round"${to.later ? ' stroke-dasharray="3 4"' : ""}/>`;
  });
  const tiles = mine.map((k) => {
    const { name, column, row, lines: drawn } = ALL[k];
    const { lit, later, loose, share, had = 0, corner = "", faint, hardly, fresh } = of(k);
    const [x, y] = [column * (WIDE + GAP), row * (HIGH + LANE)];
    const round = side ? 22 : 10;
    const filled = (much, colour) => (much > 0 ? `<rect y="${HIGH * (1 - much)}" width="${WIDE}" height="${HIGH * much}" fill="${colour}" clip-path="url(#t${k})"/>` : "");
    const aside = corner.length > 2 ? 11 : 0; // room for the number beside the picture
    const words = name.split(" ").length > 1 ? [name.slice(0, name.lastIndexOf(" ")), name.slice(name.lastIndexOf(" ") + 1)] : [name];
    const ink = faint ? SEA.soft : SEA.ink;
    const rim = picked === k ? SEA.ink : lit ? shine : later === COMING ? SEA.coming : SEA.rim;
    return `<g data-k="${k}" role="button" tabindex="0" aria-pressed="${picked === k}" aria-label="${name}"${fresh ? ' class="fresh"' : ""} transform="translate(${x} ${y})">
<clipPath id="t${k}"><rect width="${WIDE}" height="${HIGH}" rx="${round}"/></clipPath>
<rect width="${WIDE}" height="${HIGH}" rx="${round}" fill="${later ? SEA.ground : SEA.tile}"/>
${filled(had, lost)}${filled(share, fill)}
<rect x="1" y="1" width="${WIDE - 2}" height="${HIGH - 2}" rx="${round - 1}" fill="none" stroke="${rim}" stroke-width="${lit || picked === k ? 2.5 : 1.5}"${later ? ' stroke-dasharray="4 4"' : loose ? ' stroke-dasharray="1.5 3.5" stroke-linecap="round"' : ""}/>
<path d="${drawn}" transform="translate(${WIDE / 2 - 11 - aside} ${words.length > 1 ? 7 : 11}) scale(${22 / 24})" fill="none" stroke="${ink}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>
${words.map((word, n) => `<text x="${WIDE / 2}" y="${HIGH - 9 - 10.5 * (words.length - 1 - n)}" text-anchor="middle" font-size="${word.length > 9 ? 9.6 : 10.5}" font-weight="600" fill="${ink}">${word}</text>`).join("")}
${corner ? `<text x="${WIDE - (side ? 10 : 6)}" y="${side ? 17 : 14}" text-anchor="end" font-size="9.5" font-weight="700" fill="${hardly ? SEA.warn : SEA.ink}">${corner}</text>` : ""}</g>`;
  });
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="-3 -3 ${wide + 6} ${high + 6}" font-family="Inter, system-ui, sans-serif" role="group" aria-label="${side ? "Specialists" : "Buildings"}">${ways.join("")}${tiles.join("")}</svg>`;
}

/** The map as a panel. `act`: name(group), village(group), colour(group), more(...calls), ask(...call), now() and follow(row).
 * `counted`: data/advances.json. */
export class Advancing {
  constructor(box, counted, act) {
    Object.assign(this, { box, counted, act, side: 0, picked: null, group: "all", groups: new Map(), key: "", unfolded: new Set() });
    this.who = el("div", { class: "chips", role: "group", "aria-label": "Whose map" });
    this.sides = el("div", { class: "pick", role: "group", "aria-label": "Which side" }, ...["Buildings", "Specialists", "Who does what"].map((name, k) => el("button", { onclick: () => ((this.side = k), (this.picked = null), this.show()) }, name)));
    this.maps = [0, 1].map(() => el("div", { class: "side" }));
    this.key_ = el("p", { class: "key" });
    this.card = el("div", { class: "card", role: "status" });
    this.jobs = el("div", { class: "jobs" });
    const pick = ({ target }) => {
      const k = target.closest("[data-k]")?.dataset.k;
      if (k === undefined) return;
      this.picked = this.picked === +k ? null : +k;
      this.show();
      // What was tapped stays in sight above the card.
      const tile = box.querySelector(`[data-k="${this.picked}"]`);
      const under = tile && !this.card.hidden ? tile.getBoundingClientRect().bottom + 8 - this.card.getBoundingClientRect().top : 0;
      if (under > 0) box.parentElement.scrollTop += under;
    };
    for (const map of this.maps) Object.assign(map, { onclick: pick, onkeydown: (e) => ["Enter", " "].includes(e.key) && (e.preventDefault(), pick(e)) });
    box.replaceChildren(this.who, this.sides, (this.sea = el("div", { class: "sea" }, ...this.maps)), this.key_, this.jobs, this.card);
  }

  /** Call for every new island. */
  begin() {
    Object.assign(this, { group: "all", groups: new Map(), key: "", picked: null });
  }

  /** Takes in how things stand, and shows it. */
  async look() {
    if (!(await this.act.more(["advances"], ...(this.rows ? [] : [["advance_table"]])))) return;
    this.rows ??= table(this.act.ask("advance_table"));
    const numbers = this.act.ask("advances");
    if (!numbers) return;
    const each = MARK.length + ENDS.length;
    const before = this.groups;
    this.groups = new Map();
    for (let at = 0; at < numbers.length; at += 2 + each * ALL.length) {
      const marks = ALL.map((_, k) => {
        const from = at + 2 + k * each;
        return { ...Object.fromEntries(MARK.map((name, n) => [name, numbers[from + n]])), ends: [...numbers.slice(from + MARK.length, from + each)] };
      });
      const was = before.get(numbers[at]);
      marks.forEach((mark, k) => (mark.fresh = was && mark.now > 0 && !(was.marks[k].now > 0)));
      this.groups.set(numbers[at], { grown: numbers[at + 1], marks });
    }
    this.groups = new Map([...this.groups].sort(([, a], [, b]) => b.grown - a.grown));
    if (!this.groups.has(this.group)) this.group = "all";
    this.show();
  }

  /** How tile k stands: lit, or how full, and what its corner says. */
  state = (k) => {
    const later = this.rows[k].made >= COMING ? this.rows[k].made : 0;
    const counted = this.counted.rows[k];
    const loose = this.rows[k].made === NO_TRADE || (this.rows[k].trade && later === COMING && !!counted?.reached);
    if (this.group === "all") {
      if (later && !counted?.reached) return { later, faint: later === PLANNED, share: 0 };
      const { reached, end } = counted;
      return { loose, share: end / 100, had: reached / 100, lit: end >= 50, corner: `${Math.round(reached)}%`, hardly: end < HARDLY, faint: reached < 1 };
    }
    const mark = this.groups.get(this.group).marks[k];
    if (mark.now > 0) return { loose, share: 1, lit: true, corner: mark.now > 1 ? String(mark.now) : "", fresh: mark.fresh };
    if (later && !(loose && mark.begun >= 0)) return { later, faint: later === PLANNED, share: 0 };
    return { loose, share: 0, had: mark.first >= 0 ? 0.5 : mark.begun >= 0 ? 0.25 : 0, faint: mark.open < 0 && mark.begun < 0 };
  };

  show() {
    if (!this.rows) return;
    const { group, groups, picked } = this;
    if (group === "all" && this.side === WORK) this.side = 0;
    const { side } = this;
    const states = ALL.map((_, k) => this.state(k));
    const key = JSON.stringify([group, side, picked, [...groups].map(([g, { grown }]) => [g, grown]), states, picked !== null && groups.get(group)?.marks[picked], side === WORK && this.act.now().tick]);
    if (key === this.key) return;
    this.key = key;
    const chip = (g, name, count, colour) => el("button", { "aria-pressed": String(group === g), style: colour && `--group: ${colour}`, onclick: () => ((this.group = g), this.show()) }, name, count && el("small", {}, String(count)));
    const scrolled = this.who.scrollLeft;
    this.who.replaceChildren(chip("all", "Average"), ...[...groups].map(([g, { grown }]) => chip(g, this.act.name(g), grown, this.act.colour(g))));
    this.who.scrollLeft = scrolled;
    [...this.sides.children].forEach((b, k) => b.setAttribute("aria-pressed", String(k === side)));
    this.sides.children[WORK].hidden = group === "all";
    this.sea.hidden = this.key_.hidden = side === WORK;
    this.jobs.hidden = side !== WORK;
    this.sides.classList.toggle("work", group !== "all");
    if (side === WORK) {
      const now = this.act.now();
      this.card.hidden = true;
      return this.jobs.replaceChildren(...aboutJobs(now, jobsOf(now, group, this.act.village(group)), this.unfolded, this.act.follow));
    }
    const held = this.sea.contains(document.activeElement) ? document.activeElement.closest("[data-k]")?.dataset.k : undefined;
    this.maps.forEach((map, k) => {
      map.innerHTML = picture(k, this.rows, (n) => states[n], picked);
      map.classList.toggle("other", k !== side);
    });
    if (held !== undefined) this.sea.querySelector(`[data-k="${held}"]`)?.focus();
    const { islands, villages, days } = this.counted.about;
    this.key_.textContent = group === "all"
      ? `Number: of 100 villages, how many get there within ${days} days. Bright: still have it at the end. Orange: fewer than ${HARDLY} still have it. ${COUNTS[innerWidth >= BOTH ? 1 : side]}${LATER} Counted on ${islands} test islands with ${villages} villages.`
      : `Bright: they have it now. Dim: begun, or had once. ${COUNTS[innerWidth >= BOTH ? 1 : side]}${LATER} Tap one to read about it.`;
    this.card.hidden = picked === null;
    if (picked !== null) this.card.replaceChildren(...this.about(picked));
  }

  /** What there is to say about tile k. */
  about(k) {
    const { name, gives } = ALL[k];
    const { made, needs, grown, takes, trade, level, planner } = this.rows[k];
    const counted = this.counted.rows[k];
    const says = [];
    const wants = [...needs.map((n) => ALL[n].name.toLowerCase()), ...(grown ? [`${grown} grown people`] : []), ...takes.map(([good, much]) => `${much} ${much === 1 ? "load" : "loads"} of ${GOODS[good]}`)];
    if (wants.length) says.push(["Needs", sentence(list(wants))]);
    if (level > 1) says.push(["Level", `A village can choose it from level ${level} on.`]);
    if (this.rows.some((row) => row.planner >= 0) && made < PLANNED) says.push(["Looked after by", PLANNERS[planner] ?? "Nobody yet"]);
    if (made === PLANNED) says.push(["Now", "Only planned. Nobody can come to it yet."]);
    if (made === COMING && !counted?.reached) says.push(["Now", "Being made, not in the world yet."]);
    if (this.group !== "all") {
      const words = here(this.groups.get(this.group).marks[k], made, trade, name);
      if (words) says.push(["Here", words]);
    }
    if (counted?.tries !== undefined && (made < COMING || counted.reached)) {
      says.push(["100 villages", reach(counted, trade && !["Master", "Helper"].includes(name))]);
      const holds = [...hinders(counted), ...(this.counted.why?.[name] ?? [])];
      if (holds.length) says.push(["What holds it back", holds]);
    }
    const line = (words) => (Array.isArray(words) ? el("ul", {}, ...words.map((one) => el("li", {}, typeof one === "string" ? one : `${one.guess ? "A guess: " : ""}${one.says}`))) : words);
    return [
      el("header", {}, el("h2", {}, name), el("button", { "aria-label": "Close", onclick: () => ((this.picked = null), this.show()) }, "✕")),
      el("p", {}, gives),
      el("dl", {}, ...says.flatMap(([what, words]) => [el("dt", {}, what), el("dd", {}, line(words))])),
    ];
  }
}

const sentence = (text) => text && text[0].toUpperCase() + text.slice(1);

/** How one village stands with it. */
function here({ open, begun, first, now, most, ends, offered, taken, tried, know }, made, trade, name) {
  if (made === PLANNED || (made === COMING && !trade)) return "";
  const tries = ends.reduce((sum, n) => sum + n, 0);
  const since = first >= 0 ? `first on ${day(first)}` : "";
  if (trade && !["Master", "Helper"].includes(name)) {
    const skilled = know > 0 ? ` ${plural(know, "person has", "people have")} it for a trade.` : "";
    if (now > 0) return `${plural(now, "person lives", "people live")} by it, ${since}.${skilled}`;
    if (first >= 0) return `Somebody lived by it, ${since}. Nobody does now.${skilled}`;
    if (tried >= 0) return `Somebody gave two days to it, but nobody stayed at it.${skilled}`;
    if (skilled) return `${skilled.trim()} Nobody does it most of the day.`;
  }
  if (now > 0) return `They have ${now === 1 ? "one" : now}, ${since}.`;
  if (first >= 0) return `They had ${most === 1 ? "one" : `up to ${most}`}, ${since}, and have none now.`;
  if (begun >= 0) return `Begun on ${day(begun)}, ${plural(tries, "try", "tries")} so far, ${trade ? "but nobody lives by it" : "and none stands yet"}.`;
  if (offered > 0 && !taken) return "The village offered work on it, and nobody came.";
  if (open >= 0) return `They could since ${day(open)}. Nobody has begun.`;
  return made === COMING ? "" : "They lack what it needs first.";
}

/** How many villages get there, and when. */
function reach({ reached, day: when, still, tried = 0, known = 0 }, trade) {
  const more = trade ? ` In ${Math.round(tried)} somebody gives at least two days to it.${known >= 0.5 ? ` In ${Math.round(known)} somebody has it for a trade, and gets better at it.` : ""}` : "";
  if (!reached) return `None gets there.${more}`;
  const end = reached >= 1 ? ` At the end ${Math.round((reached * still) / 100)} have it.` : "";
  return `${reached < 1 ? "Fewer than 1" : Math.round(reached)} get there${when ? `, half of them by day ${Math.ceil(when)}` : ""}.${end}${more}`;
}

/** What was counted that holds it back, the most telling first. */
function hinders({ reached, open, begun, tries, ends, offered, taken }) {
  const all = [];
  if (open < 90 && open >= reached) all.push(`Only ${Math.round(open)} of 100 villages ever have all that it needs.`);
  if (tries === 0 && offered === 0 && reached < 50) all.push("Nobody ever began it.");
  else if (begun < 0.7 * open) all.push(`Of ${Math.round(open)} villages that could, ${Math.round(begun)} begin it.`.replace(", 0 begin", ", none begins"));
  if (tries >= 20 && ends[0] < 60) {
    const worst = ends.map((share, n) => [share, n]).slice(1).sort((a, b) => b[0] - a[0]).filter(([share]) => share >= 8).slice(0, 3);
    all.push(`${Math.round(ends[0])} of 100 tries are finished. Most others stop because ${worst.map(([share, n]) => `${ENDS[n]} (${Math.round(share)})`).join(", or ")}.`);
  }
  if (offered >= 10 && taken < 0.6 * offered) all.push(`Villages offered work on it ${offered} times, and somebody came ${taken} times.`);
  return all;
}
