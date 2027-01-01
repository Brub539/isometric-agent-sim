// The wonders of nature on a large map: what each is called there, and what it means for people.

import { swims } from "./fish.js";
import { thickness } from "./fog.js";
import { stirs } from "./plumes.js";

const HERD = 1 << 6;
const FISH = 1 << 12;
const FOG = 1 << 17;
export const DESERT = 1 << 13;
export const VOLCANO = 1 << 21;
const QUAKE = 1 << 22;
const TALKED_OF = 300; // ticks for which the map shows where the earth shook
const RUN = 60; // tiles with fish from which on they are worth a name
/** By the bits of the engine, see src/constants/wonders.rs: its name, and a word about it. */
const KINDS = {
  [1 << 0]: ["Great lake", "Nobody can swim across. In a hard winter it freezes, and people walk over."],
  [1 << 1]: ["Broad river", "Too much water to swim with a load. People cross at the fords."],
  [1 << 3]: ["Mountain pass", "The range is all cliffs. On foot one gets across only here."],
  [1 << 4]: ["Sea current", "Takes along whatever floats, always the same way."],
  [HERD]: ["Great herd", "Crosses the land in spring and in autumn, always by this trail."],
  [1 << 7]: ["Salt flat", "Nothing grows here. Grazers come to lick, and salt keeps food all winter."],
  [1 << 8]: ["Waterfall", "No boat gets up here. Goods have to be carried around."],
  [1 << 9]: ["Canyon", "Its walls are too tall to climb. People go round, or make a ladder."],
  [1 << 10]: ["River delta", "The best soil there is, and the first to be flooded."],
  [DESERT]: ["Desert", "Hardly any rain falls here. The way across leads from spring to spring."],
  [1 << 14]: ["Oasis", "Never runs dry, not even when the lakes shrink. Whoever holds it holds the desert."],
  [1 << 16]: ["Swamp", "Slow to cross, and people fall ill here. But nobody sees far into the reeds."],
  [FOG]: ["Fog", "Hides whoever is in it, until the sun stands high."],
  [1 << 18]: ["Low-tide path", "Twice a day the sea bares it, for as long as it takes to cross."],
  [1 << 19]: ["Hot spring", "Warm all winter, and never frozen. Whoever has no fire can sleep here."],
  [VOLCANO]: ["Volcano", "The best soil lies around it, until it breaks out again."],
  [QUAKE]: ["Earthquake", "Stone walls crack, wooden ones sway. Here the ground has risen by a step."],
  [FISH]: ["Fish run", "Every autumn the rivers fill with fish, up to the first waterfall."],
};
/** Seen from close by, and from below. */
const FALLS = 1 << 8;
const CLOSER = 1.5; // times its size: how much of the land around it one sees there

/** All there are now: { x, y, name, about, wide }. Herds are where most of their animals are. */
export function sights({ land, now }) {
  const all = [];
  const { sights: laid = [] } = land;
  for (let k = 0; k < laid.length; k += 4) {
    const [kind, x, y, wide] = laid.subarray(k, k + 4);
    if (!KINDS[kind]) continue;
    const place = sight(kind, x + 0.5, y + 0.5, wide);
    const t = y * land.width + x;
    if (kind === VOLCANO && stirs(now)) place.about = stirs(now) < 2 ? "It smokes. Soon it will break out." : "It breaks out: lava runs down its sides, and ash falls all around.";
    if (kind === FALLS) Object.assign(place, { wide: 11, turn: Math.atan2(land.flowx[t], land.flowy[t]) });
    all.push(place);
  }
  if (now.fogs && thickness(now.tick) > 0.3)
    for (let k = 0; k < now.fogs.length; k += 3) all.push(sight(FOG, now.fogs[k], now.fogs[k + 1], now.fogs[k + 2]));
  if (now.shakes && now.tick - now.shakes[0] < TALKED_OF) all.push(sight(QUAKE, now.shakes[1], now.shakes[2], 20));
  const herds = new Map();
  now.adrove.forEach((herd, a) => {
    if (herd < 0 || now.afood[a] <= 0) return;
    if (!herds.has(herd)) herds.set(herd, []);
    herds.get(herd).push(a);
  });
  for (const herd of herds.values()) {
    if (herd.length < 8) continue;
    const middle = (list) => herd.map((a) => list[a]).sort((a, b) => a - b)[herd.length >> 1];
    all.push(sight(HERD, middle(now.ax), middle(now.ay), 16));
  }
  const fish = now.places.pile.filter((t) => swims(now, land, t));
  if (fish.length >= RUN) {
    // Where the most are close together, out of some.
    const near = (t) => fish.reduce((n, o) => n + (Math.abs((o % land.width) - (t % land.width)) < 6 && Math.abs(o - t) < 6 * land.width), 0);
    const some = fish.filter((_, k) => k % Math.ceil(fish.length / 24) === 0);
    const best = some.reduce((a, b) => (near(b) > near(a) ? b : a));
    all.push({ ...sight(FISH, ...land.centre(best), 6), wide: 9 });
  }
  return all;
}

const sight = (kind, x, y, wide) => ({ x, y, name: KINDS[kind][0], about: KINDS[kind][1], wide: Math.max(18, CLOSER * wide) });
