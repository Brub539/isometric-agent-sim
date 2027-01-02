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
  [1 << 0]: ["Great lake", "Too wide to swim."],
  [1 << 1]: ["Broad river", "Cross at the fords."],
  [1 << 3]: ["Mountain pass", "The only way across."],
  [1 << 4]: ["Sea current", "Carries what floats."],
  [HERD]: ["Great herd", "Passes in spring and autumn."],
  [1 << 7]: ["Salt flat", "Salt keeps food all winter."],
  [1 << 8]: ["Waterfall", "No boat gets past."],
  [1 << 9]: ["Canyon", "Too steep to climb."],
  [1 << 10]: ["River delta", "Best soil, first to flood."],
  [DESERT]: ["Desert", "Hardly any rain."],
  [1 << 14]: ["Oasis", "Never runs dry."],
  [1 << 16]: ["Swamp", "Slow, and makes people ill."],
  [FOG]: ["Fog", "Hides whoever is in it."],
  [1 << 18]: ["Low-tide path", "Dry twice a day."],
  [1 << 19]: ["Hot spring", "Warm all winter."],
  [VOLCANO]: ["Volcano", "Rich soil, until it breaks out."],
  [QUAKE]: ["Earthquake", "The ground rose here."],
  [FISH]: ["Fish run", "Full of fish in autumn."],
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
    if (kind === VOLCANO && stirs(now)) place.about = stirs(now) < 2 ? "Smoking." : "Breaking out!";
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
