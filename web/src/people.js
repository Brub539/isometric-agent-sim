// The people, each with what its body does at this moment. How they look and move is in figure.js.

import { core } from "./cores.js";
import { HUT } from "./house.js";
import { tread } from "./tread.js";
import { Model, Rows } from "./gl.js";
import { ADULT, FRESH, SEA, TRADES, act } from "./names.js";
import { STOOPS, stature } from "./moves.js";
import { FOOD } from "./food.js";
import { BUILDS, CARRIED, SHAPE, WIDE, dressed, person } from "./figure.js";
import { programs } from "./solids.js";
import { SWITCHES } from "./switches.js";
import { chance, clamp, mix, rgb } from "./theme.js";

const [FINE, PLAIN] = [40, 11]; // pixels to a tile from which on people are drawn with all there is to them, and with most of it
// How many pixels of the screen they take at least, in a crowd or alone. From afar it is the village that one should see, its
// roofs, walls and fields: there people are dots between them. Whoever is alone out there, fights or is followed stays plain to see.
const [DOT, ALONE, FIGHTS, STANDS_OUT] = [2.2, 5, 6, 10];
const CLOSE = 4; // how soon it is a crowd; more is sooner
const SHADES = 60; // the same, from which on what they wear and carry has a shadow
const APPEARS = 14; // how fast somebody comes out of a door; more is faster
const HURT = [214, 60, 60];
const SICK = [138, 168, 72];
const WET = { dark: 0.2, blue: [0, 8, 44] }; // darker and a little blue, but still in the colour of their group
const ASHES = [126, 124, 128];
const DROPPED = [0.02, 0.3]; // where the hands of the dead are
const FULL_HANDS = 1.5; // biomass, as in the engine
const CUT = act("Cut");
const acting = (...names) => new Set(names.map((name) => act(name)));
const WALKS = 8; // the last act that is only a step
const REST = acting("Eat", "Eat held", "Drink", "Sleep", "Board", "Step out");
const HANDLES = new Set([-1, ...acting("Eat", "Eat held", "Give", "Store", "Stow", "Unstow")]); // -1 takes a gift
const [WATERS, PLANTS, ARMED] = [acting("Drink", "Pour", "Set down", "Handle"), acting("Plant"), acting("Hit", "Hunt", "Break in")];
const [CROWD, THINS, CROWDED] = [60, 50, 1.5]; // with more people than that in sight, and until fewer than that are left, one has to be so much nearer before they are drawn with all there is to them
const SETS_OUT = 1.5; // how fast somebody who walks is seen to be on the way somewhere; more is faster
const LINGERS = 1.6; // seconds after an act in which one still sees what was done
const LINEN = [203, 188, 164]; // cloth that nobody dyed
const [WORKS_LOUD, RESTS_LOUD] = [0.85, 0.62]; // how much of the colour of their group they wear
const TURNS = 2; // how fast that changes; more is faster
const NOTHING = [0, 0, 0, 0];
const soak = (colour, wet) => colour.map((c, k) => c * (1 - WET.dark * wet) + WET.blue[k] * wet);

export class People {
  constructor(gl) {
    this.programs = programs(gl, SHAPE);
    const first = new Model(gl, person(0), WIDE);
    this.figures = [first, ...[1, 2].map((fine) => new Model(gl, person(fine), WIDE, first))];
    this.rows = new Rows(WIDE);
    this.carried = CARRIED.map(({ has, large, solid }) => ({ has, large, model: new Model(gl, solid(), WIDE), rows: new Rows(WIDE) }));
    const kind = (solid) => solid && { model: new Model(gl, solid, WIDE), rows: new Rows(WIDE) };
    this.trades = TRADES.map((trade) => (SWITCHES.signs ? kind(dressed(trade)) : null));
    this.clans = BUILDS.map((build) => (SWITCHES.signs ? kind(build?.()) : null));
    this.besides = [...this.trades, ...this.clans].filter(Boolean);
  }

  gather(view, dt) {
    const { now, moves, press } = view;
    this.rows.clear();
    this.besides.forEach(({ rows }) => rows.clear());
    const { camera } = view;
    const near = view.spares / (camera.pixel * camera.now.far);
    for (let i = 0; i < now.px.length; i++) {
      if (now.energy[i] <= 0) continue;
      const body = moves.bodies[i];
      const beneath = view.beneath(i);
      const [x, y] = moves.place(i);
      if (beneath ? !beneath.seen : !view.camera.sees(x, y)) continue;
      if (body.floor && view.storeys[body.floor > 1.5 ? 0 : 1] > 0.5 && view.openness(view.land.tile(x, y)) > 0.5) continue; // that floor is lifted off
      const own = stature(now.age[i], now.size[i]) * this.shown(view, body, x, y, dt) * (body.small ?? 1);
      if (own < 0.05) continue;
      const far = camera.pixel * Math.hypot(camera.eye[0] - x, camera.eye[1] - view.land.at(x, y), camera.eye[2] - y); // tiles to a pixel there
      const crowd = Math.min(1, CLOSE * press.at(x, y) + (now.home[view.land.tile(x, y)] >= 0 ? 1 : 0));
      const tall = Math.max(own, far * (body.seen ?? 1) * (i === view.selected ? STANDS_OUT : moves.shock(body) > 0 ? FIGHTS : ALONE + (DOT - ALONE) * crowd));
      // In a crowd nobody is drawn with all that hangs on them, but for whoever is followed or has a weapon up.
      body.light = press.at(x, y) > (body.light ? 0.1 : 0.2);
      const picked = i === view.selected;
      const asleep = body.lies > 0.3; // what they had in their hands is put away
      const light = (body.light || asleep) && !picked && body.aims < 0.1;
      const group = rgb(view.lens?.of(now, i) ?? view.groups.of(now, i, view.selected));
      // The eye goes to whoever is followed, fights or is hurt, then to whoever is at work. All others wear plain cloth with a tint.
      const does = moves.time - body.since < LINGERS && !REST.has(body.act) && body.act > WALKS;
      const loud = view.lens || picked || body.aims > 0.3 || moves.shock(body) > 0 ? 1 : does && !asleep ? WORKS_LOUD : RESTS_LOUD;
      body.loud = (body.loud ?? loud) + (loud - (body.loud ?? loud)) * (1 - Math.exp(-dt * TURNS));
      const well = view.lens ? group : soak(mix(LINEN, group, body.loud), now.soaked[i]);
      const colour = mix(now.sick?.[i] > 0 && !view.lens ? mix(well, SICK, 0.55) : well, HURT, 0.6 * moves.shock(body)).map((c) => c / 255);
      const { crouch } = body.pose;
      // Arms swing against the legs, unless they have something to do.
      const swings = body.aims > 0.1 || body.pose.lean > 0.05 ? 0 : 0.6 * body.reach * Math.cos(2 * Math.PI * (body.steps - (body.stands - 0.5) / 2));
      // What they have about them shows while it matters: on the way somewhere, at work with it, or in a fight.
      const acts = (kinds) => picked || (moves.time - body.since < LINGERS && kinds.has(body.act));
      body.travels = (body.travels ?? 0) + ((body.walks > 0.5 ? 1 : 0) - (body.travels ?? 0)) * (1 - Math.exp(-dt * SETS_OUT));
      body.goesOn = body.travels > (body.goesOn ? 0.3 : 0.7);
      const pours = moves.time - body.did < LINGERS || moves.time - body.pours < LINGERS;
      const things = {
        pail: !asleep && (body.goesOn || pours || acts(WATERS)),
        tree: !asleep && acts(PLANTS),
        arms: picked || body.aims > 0.1 || acts(ARMED),
        pack: picked || body.goesOn,
      };
      const bears = !asleep && ((now.bucket?.[i] && things.pail) || now.load?.[i] > 0);
      // Food shows while something is done with it, not for as long as somebody has some.
      const shows = (picked && !asleep) || (moves.time - body.since < LINGERS && HANDLES.has(body.act));
      body.hands = (body.hands ?? 0) + ((shows ? 1 : 0) - (body.hands ?? 0)) * (1 - Math.exp(-dt * APPEARS));
      const [left, right] = [[body.pose.left[0] + swings, body.pose.left[1] + 0.06 * body.runs], [body.pose.right[0] - (bears ? 0 : swings), body.pose.right[1] + (bears ? 0 : 0.06 * body.runs)]];
      const lean = (body.tight ? STOOPS : 1) * body.pose.lean + 0.14 * body.runs + (now.sick?.[i] > 0 && !body.lies ? 0.2 + 0.05 * Math.sin(moves.time * 1.6 + i) : 0); // the sick hang their heads
      const ground = beneath?.high ?? this.feet(view, x, y, tall, now.carried[i] ? (body.rides ?? 0) : undefined);
      const falls = moves.falling(body);
      if (falls !== undefined) body.feet = { x, y, high: falls };
      const stands = body.deck ?? falls ?? (body.hangs > 0.05 && body.over !== undefined ? this.hangs(moves, body, ground, x, y) : beneath ? ground : tread(body, view.land, x, y, ground, now.carried[i] ? 0 : body.walks, dt));
      const spot = [x, stands + (body.up ?? 0) + moves.flight(body), y, tall];
      const pose = [body.steps, lean, crouch, body.lies];
      const trade = now.age[i] >= ADULT ? this.trades[now.trade?.[i]] : null;
      const clan = SWITCHES.signs ? Math.max(0, now.clan?.[i] ?? 0) : 0; // settlers look like everybody in a camp
      const busy = !trade || !does || light || bears || body.aims > 0.1 || body.lies > 0.5 || (now.held_look[i] >= 0 && body.hands > 0.1) || now.pick?.[i] > 0.1;
      this.rows.add(...spot, ...colour, body.heading + body.shivers, ...pose, ...left, ...right, ...holds(now, i, light, asleep ? 0 : body.hands), ...(light || !things.arms ? [0, 0, 0, body.aims] : gear(now, i, body)), ...(asleep ? NOTHING : burden(now, i, things)), body.calls === 2 ? 2 : now.horn?.[i] > 0 ? 1 : 0, ...(light || !things.pack ? [0, 0] : onTheBack(now, i)), 0.001 + 0.998 * chance(now.uid[i], 9) + (busy ? 0 : 2) + (body.in ? 8 : trade ? 4 : 0), body.reach, body.stands, body.runs, 0.99 * heavy(now, i) + 2 * clan);
      if (near < PLAIN) continue;
      const at = this.rows.length - 1;
      if (trade) trade.rows.copy(this.rows.numbers, at, at + 1);
      if (this.clans[clan]) this.clans[clan].rows.copy(this.rows.numbers, at, at + 1);
    }
    for (const dead of view.past.fallen) this.lay(view, dead);
    this.crowded = this.rows.length > (this.crowded ? THINS : CROWD);
    Object.assign(this, { model: this.figures[near > (this.crowded ? CROWDED : 1) * FINE ? 2 : near > PLAIN ? 1 : 0], shadow: this.figures[near > FINE ? 1 : 0] });
    this.figures[0].load(this.rows, camera);
    this.pack(near > PLAIN);
    for (const { model, rows } of this.besides) model.load(rows, camera);
  }

  /** Whoever is in a house whose roof is on is not seen: from 0 to 1, for they don't go from one picture to the next. */
  shown(view, body, x, y, dt) {
    const t = view.land.tile(x, y);
    const h = view.now.home[t];
    const closed = h >= 0 && view.now.strength[h] >= HUT && !core(view.now, h) && view.openness(t) < 0.3;
    const goal = closed && view.room.far(x, y) < 0.1 ? 0 : 1;
    body.seen = (body.seen ?? goal) + (goal - (body.seen ?? goal)) * (1 - Math.exp(-dt * APPEARS));
    return body.seen;
  }

  /** What they carry, each for those who have it. Call after the model has been loaded, which puts those in sight first. */
  pack(shows) {
    const { numbers, length } = this.rows;
    for (const { has, model, rows } of this.carried) {
      rows.clear();
      let seen = 0;
      for (let k = 0; shows && k < length; k++) {
        if (!has(numbers, k * WIDE)) continue;
        rows.copy(numbers, k, k + 1);
        if (k < this.figures[0].shown) seen++;
      }
      model.load(rows, null, seen);
    }
  }

  /** On the face of a step: the ground below somebody is no measure for it there. */
  hangs(moves, body, ground, x, y) {
    const high = moves.footing(body, ground);
    body.feet = { x, y, high };
    return high;
  }

  /** The dead lie where they fell, without colour, and sink into the ground in the end. */
  lay({ now, land, camera, past }, { x, y, tall, colour, heading, killed, since }) {
    if (!camera.sees(x, y)) return;
    const left = 1 - (now.tick - since) / past.lies(killed);
    const sinks = 0.3 * clamp(1 - left * 4);
    const pale = mix(rgb(colour), ASHES, 0.75).map((c) => c / 255);
    const pose = [0, 0, 0, 1, ...DROPPED, ...DROPPED, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -0.5, 0, 0.5, 0, 0];
    this.rows.add(x, land.at(x, y) - sinks, y, tall, ...pale, heading, ...pose);
  }

  /** The height of someone's feet. Of a swimmer only the head is above the water. */
  feet({ land, now, layout }, x, y, tall, carried) {
    const ground = land.at(x, y) + layout.deck(land.tile(x, y));
    if (carried !== undefined) return ground + carried;
    const t = land.tile(x, y);
    const swims = !land.floors.has(t) && !land.bared.has(t) && (land.kind[t] === SEA || (land.kind[t] === FRESH && now.wet[t]));
    return swims ? Math.max(ground, land.surface(x, y) - tall * 0.62) : ground;
  }

  draw(scene) {
    (scene.shading ? this.programs.shade : this.programs.lit).use(scene);
    const { shading } = scene;
    (shading ? this.shadow : this.model).draw({ shading }); // these have levels of their own
    // Nobody misses the shadow of a spoon, or from farther off that of a hat.
    const small = shading && scene.near < SHADES;
    for (const { model, large } of this.carried) if (!small || large) model.draw(scene);
    if (!small) for (const { model } of this.besides) model.draw(scene);
  }
}

/** How much somebody's load weighs them down, from 0 to 1. */
const heavy = (now, i) => Math.min(1, 0.45 * (now.pail?.[i] ?? 0) + (now.load?.[i] > 0 ? 0.4 + 0.6 * Math.min(1, now.load[i]) : 0) + (now.cask?.[i] ? 0.7 : 0));

/** What someone carries to fight with. None of it exists before the engine tells of it. */
const gear = (now, i, body) => [now.spear?.[i] ?? 0, now.bow?.[i] ?? 0, now.shield?.[i] ?? 0, body.aims];

/** What somebody carries that is no food: a bucket and its water, and a load of wood or stone. */
const burden = ({ bucket, pail, load, rock, shoot, ore, cut, earth, coal, cask }, i, shows) => [
  (shows.pail && bucket?.[i]) || 0,
  (shows.pail && pail?.[i]) || 0,
  rock?.[i] || coal?.[i] ? 0 : (load?.[i] ?? 0),
  (rock?.[i] || coal?.[i]) && load[i] > 0 ? Math.min(load[i], 0.99) + (coal?.[i] ? 10 : earth?.[i] ? 6 : ore?.[i] ? 2 : cut?.[i] >= 1 ? 4 : 0) : cask?.[i] ? 8.99 : shoot?.[i] && shows.tree ? -1 : 0,
];

const PACK_FOOD = 1.5; // biomass, and units of water, as in the engine
const PACK_WATER = 40;
const PACK_WORN = 0.25;

/** A pack and the water skin beside it: how large it looks, and how full the skin is. */
const onTheBack = ({ pack, pack_food, skin }, i) => (pack?.[i] >= PACK_WORN ? [0.55 + 0.45 * Math.min(1, pack_food[i] / PACK_FOOD), Math.min(1, skin[i] / PACK_WATER)] : [0, 0]);

/** The same in words, or nothing if there is no pack. */
export function aboutPack({ pack, pack_food, skin }, i) {
  if (!(pack?.[i] >= PACK_WORN)) return [];
  const has = [pack_food[i] > 0.1 && "food", skin[i] > 2 && "water"].filter(Boolean);
  return [has.length ? `a pack with ${has.join(" and ")}` : "an empty pack"];
}

/** What is in someone's hands: food in its colour, or else a tool. */
function holds(now, i, light, hands) {
  const mines = now.pick?.[i] > 0.1 && (now.below?.[i] >= 0 || now.last_action[i] === CUT);
  if ((now.held_look[i] < 0 || hands < 0.03) && mines) return [0, 0, 0, -3];
  if (now.held_look[i] < 0 || hands < 0.03) return [0, 0, 0, !light && now.tool[i] > 0.1 ? (now.iron?.[i] > 0 ? -2 : -1) : 0];
  return [...FOOD[now.held_look[i]], hands * Math.min(1.2, 0.5 + 0.5 * Math.cbrt(now.held[i] / FULL_HANDS))];
}
