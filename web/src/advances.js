// What a village can come to, buildings and specialists, in words. The table and the counts are the engine's
// (constants/advances.rs, evolution/advances.rs). Where each is on the development map: branches.js. Its model: pieces.js.
// The averages are counted on many test islands beforehand: data/advances.json.

import { DAY } from "./names.js";

export const [MADE, NO_TRADE, COMING, PLANNED] = Array(4).keys(); // how far the world has it, in the order of the engine
const MARK = ["open", "begun", "first", "now", "most", "offered", "taken", "tried", "known", "know"];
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

/** In the order of the engine, each with what it gives, in ten words at most. */
export const ALL = [
  ["Hut", "A roof, a bed and a little food."],
  ["House", "Warm, with room for twelve."],
  ["Field", "Grain in autumn."],
  ["Barrel", "Keeps food for longer."],
  ["Pen", "Keeps animals in and wolves out."],
  ["Ox and plow", "Plows the fields and brings the grain home."],
  ["Boat", "Crosses water and brings fish."],
  ["Mine", "Iron, coal, copper and salt."],
  ["Wall", "Keeps animals and robbers out."],
  ["Gate", "Lets their own people through the wall."],
  ["Burial ground", "Fewer fall ill."],
  ["Village store", "One store for all. It makes them a village."],
  ["Granary", "Room for 120 meals. Hardly any of it rots."],
  ["Charcoal pit", "Turns wood into fuel for the smithy."],
  ["Smithy", "Makes iron tools. Iron from a mine needs one."],
  ["Watchtower", "Sees robbers and wolves from 20 tiles away."],
  ["Drum or horn", "Wakes the village at night."],
  ["Village hall", "Hands out work, and makes room for more homes."],
  ["Storeroom", "More room for food."],
  ["Workshop", "Crafts are learned faster here."],
  ["Cellar", "Food keeps longer below ground."],
  ["Hall tower", "A lookout in the middle of the village."],
  ["Castle", "Stone in place of wood, with walls around it."],
  ["Well", "Water without a river."],
  ["Smokehouse", "Meat that lasts through the winter."],
  ["Mill", "More food from the same grain."],
  ["Kennel", "Tame wolves hear the quiet robber."],
  ["Outpost", "A bed and a lookout, far from home."],
  ["Signal fire", "Warns the next village."],
  ["Market", "Villages trade what they have too much of."],
  ["Builder", "Puts up homes, walls and village buildings."],
  ["Mason", "Breaks stone and builds with it."],
  ["Smith", "Makes iron, and the charcoal for it."],
  ["Farmer", "Keeps the fields."],
  ["Hunter", "Brings home meat."],
  ["Carrier", "Brings grain, wood and water."],
  ["Steward", "Keeps the store and hands out work."],
  ["Maintainer", "Mends what is broken."],
  ["Miner", "Breaks ore and props up tunnels."],
  ["Herder", "Tames cattle and keeps the pen."],
  ["Fisher", "Builds boats and fishes."],
  ["Guard", "Keeps watch."],
  ["Master", "Knows a trade well enough to teach it."],
  ["Helper", "Learns a trade beside a master."],
  ["Planner", "Decides what the village builds next."],
  ["Storekeeper", "Counts what runs low."],
  ["Mayor", "Splits the food between pay and winter."],
  ["Forester", "Picks which trees to cut and where to plant."],
  ["Farm keeper", "Says what to plant where."],
  ["Carpenter", "Makes barrels, gates and carts."],
  ["Wall keeper", "Says where walls and gates go."],
  ["Watch leader", "Places the lookouts."],
  ["Fighter", "Trains the others to fight."],
  ["Scout", "Explores far places."],
  ["Healer", "Treats the sick and the poisoned with herbs."],
  ["Cook", "Brings warm food to people at work."],
  ["Miller", "Runs the mill."],
  ["Wolf tamer", "Raises wolves that guard homes."],
  ["Trader", "Carries goods between villages."],
  ["Water carrier", "Brings water to people at work."],
  ["Gravedigger", "Buries the dead of the village."],
].map(([name, gives]) => ({ name, gives }));

/** Upgrades that a village can choose and that are no row of the engine's table: behind it, in the order of the choices. */
const MORE = [
  ["Cooking pots", "Boil the poison out of food."],
  ["Herbs at home", "Help whoever falls ill at night."],
  ["Dunged fields", "Dung from homes and herds, so beds bear more."],
  ["Watered fields", "Buckets of water for dry beds."],
  ["Ditches", "River water runs to the fields by itself."],
  ["Tracks", "Rails, so that ore comes home faster."],
  ["Guards", "Three times as many keep watch."],
  ["Hall in stone", "Stone walls, and room for more homes."],
  ["Stewards' room", "Here the planners meet."],
  ["Vault", "The safest place for the village core."],
  ["Sleeping loft", "Beds under the roof, and room for more homes."],
  ["Protected fields", "Stone walls and straw mats, so beds bear greens in winter."],
].map(([name, gives]) => ({ name, gives }));
/** All that is on the development map. */
export const EVERY = [...ALL, ...MORE];

const plural = (n, one, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;
const day = (tick) => `day ${Math.floor(tick / DAY) + 1}`;

/** The engine's table: how far each is made, what it needs, from which level on it may be chosen and who looks after it. */
export function table(numbers) {
  let at = 0;
  const next = (n) => Array.from({ length: n }, () => numbers[at++]);
  return ALL.map(() => {
    const [made, trade, grown, level, planner, needs] = next(6);
    return { made, trade, grown, level, planner, needs: next(needs), takes: Array.from({ length: next(1)[0] }, () => next(2)) };
  });
}

/** How every group stands, the largest first: how many grown people, and for each row of the table its marks. What is new since
 * `before` is fresh. */
export function standing(numbers, before) {
  const each = MARK.length + ENDS.length;
  const groups = [];
  for (let at = 0; at < numbers.length; at += 2 + each * ALL.length) {
    const marks = ALL.map((_, k) => {
      const from = at + 2 + k * each;
      return { ...Object.fromEntries(MARK.map((name, n) => [name, numbers[from + n]])), ends: [...numbers.slice(from + MARK.length, from + each)] };
    });
    const was = before.get(numbers[at]);
    marks.forEach((mark, k) => (mark.fresh = !!was && mark.now > 0 && !(was.marks[k].now > 0)));
    groups.push([numbers[at], { grown: numbers[at + 1], marks }]);
  }
  return new Map(groups.sort(([, a], [, b]) => b.grown - a.grown));
}

/** How one village stands with it. */
export function here({ open, begun, first, now, most, ends, offered, taken, tried, know }, made, trade, name) {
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
export function reach({ reached, day: when, still, tried = 0, known = 0 }, trade) {
  const more = trade ? ` In ${Math.round(tried)} somebody gives at least two days to it.${known >= 0.5 ? ` In ${Math.round(known)} somebody has it for a trade, and gets better at it.` : ""}` : "";
  if (!reached) return `None gets there.${more}`;
  const end = reached >= 1 ? ` At the end ${Math.round((reached * still) / 100)} have it.` : "";
  return `${reached < 1 ? "Fewer than 1" : Math.round(reached)} get there${when ? `, half of them by day ${Math.ceil(when)}` : ""}.${end}${more}`;
}

/** What was counted that holds it back, the most telling first. */
export function hinders({ reached, open, begun, tries, ends, offered, taken }) {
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
