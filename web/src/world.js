// The living island as the page knows it: what the engine says between two ticks, who is followed and
// which home is open.

import { plansOf } from "./drives.js";
import { CELLAR, centersOf, middle, placed } from "./parts.js";
import { tracksOf } from "./tracks.js";
import { Fleet } from "./boats.js";
import { Camera } from "./camera.js";
import { CENTER, GRANARY, PIT, TOWER, core, cores, platform } from "./cores.js";
import { Chores } from "./chores.js";
import { DAWN_TO_DUSK, DAY, EVENTS, YEAR } from "./names.js";
import { BELONGS, Groups } from "./groups.js";
import { HUT } from "./house.js";
import { Insides } from "./insides.js";
import { SWITCHES } from "./switches.js";
import { clamp } from "./theme.js";
import { Land } from "./land.js";
import { Layout } from "./layout.js";
import { Moves, stature } from "./moves.js";
import { Past } from "./past.js";
import { Fields } from "./plots.js";
import { called, calling } from "./sounds.js";
import { settled } from "./plumes.js";
import { Press } from "./press.js";
import { Room } from "./room.js";
import { Standing, squares } from "./standing.js";
import { Arrows } from "./weapons.js";
import { Burns } from "./wildfire.js";
import { ROOFS, Under } from "./below.js";
import { RISE } from "./land.js";

const SWING = 17; // C between the mean and midsummer, as in the engine
const SEES_IN = SWITCHES.insides ? 9 : 6; // tiles across the screen from which on the building in the middle opens
const CLEARS = [12, 7.5]; // tiles across the screen between which trees before an open building make way
const STAYS = 0.45; // tiles by which another building has to be nearer to the middle before that one opens instead
const SEES_BELOW = [12, 9, 5.2, 3.4]; // tiles across the view at which the second floor of a center goes, the first, the one over its cellar, and that over its vault
const OVER_IT = 1.5; // and how near to the middle of the view that has to be
const INSIDE = 0.975; // tiles from the middle of a cellar to the outside of its walls
const WIDE_VIEW = 2.7; // tiles to each side of the middle of a center that opens: trees before it make way
const SEES_ALL_ROOMS = [15, 4.5]; // the same for a center, which is larger, and how near to the middle it has to be
const NEAR_MIDDLE = 1.4; // tiles
const PUFFS = 0.3; // seconds between two puffs of smoke
const OPENS = 4; // how fast a roof lifts; more is faster
const STALKS_FROM = 9; // tiles from the home of others where intentions begin to show
const REACH = 24; // pixels around a tap
const GENES = 11;
const SIZE_GENE = 4;

/** What is read from the engine after every tick: our name for a list, and the engine's. */
const FOLLOWED = Object.entries({
  px: "agents.x", py: "agents.y", ax: "animals.x", ay: "animals.y", akind: "animals.kind", afood: "animals.food", aage: "animals.age", adrove: "animals.drove",
  plant: "plants.tile", dwells: "agents.home", house: "homes.tile", weather: "weather", climate: "climate", waters: "waters",
  ...table("agents", "energy age uid carried held held_look tool mother_row mother father last_action genes died asleep soaked mate"),
  sown: "plants.from",
  ...table("plants", "look biomass care"),
  ...table("tiles", "wet ice moist fire pile_look pile home"),
  ...table("homes", "strength owner door wood barrels corner wide deep way"),
});
/** What only some worlds have. */
const PERHAPS = Object.entries({
  ...table("agents", "spear bow shield arrows facing nocks drawn climbed climbs_to climbs_for rungs_at bucket pail pack pack_food skin load rock ore cut iron aims shoot earth"),
  ...table("agents", "milked pick cart lode face"),
  below: "agents.below",
  inward: "agents.steps_in",
  ...table("tiles", "blaze doused trees old fallen tilled rich dung worn hay shelter"),
  bundle: "agents.hay",
  leads: "agents.leads", toils: "animals.errand", taught: "animals.taught",
  aim: "agents.goal", stage: "agents.goal_step", ordered: "agents.ordered",
  ajar: "homes.ajar",
  grain: "plants.grain",
  dry: "tiles.pile_dry",
  kin: "agents.house",
  housed: "homes.house",
  kept: "homes.kept",
  quarters: "quarters",
  firm: "map.firm",
  fogs: "fogs",
  molten: "map.molten",
  volcano: "volcano",
  shakes: "shakes",
  ash: "ash",
  dry_year: "dry_year",
  up: "homes.sound",
  ...table("homes", "what smolders mice drum"),
  ...table("agents", "horn sounded alarm alarm_new alarm_what spies spies_what coal"),
  loot: "agents.held_whose",
  ...table("agents", "village job owed wage trade practice"),
  ...table("agents", "named dreaded master learns talks_with talked_at told_of told gift called_for"),
  stores: "homes.village",
  kettle: "homes.kettle",
  pot: "homes.pot",
  herbs_kept: "homes.herbs",
  pile_whose: "tiles.pile_whose",
  beams: "homes.timber",
  ...table("agents", "sick bears cap broth clan"),
  asick: "animals.sick",
  ...table("tiles", "foul reek rest"),
  blocks: "homes.rock",
  boat: "agents.boat",
  cask: "agents.cask",
  wind: "wind",
  aowner: "animals.owner", acalm: "animals.calm", aled: "animals.led", ahid: "animals.hid",
});
/** What changes so slowly that a look now and then is enough. */
const SLOW = new Set("moist wet ice firm trees old fallen tilled rich dung worn hay shelter foul rest ash quarters".split(" "));
const SELDOM = 8; // ticks between two such looks
const SETTLES = 0.2; // seconds between two times that changed ground is taken over, however fast the clock runs
const LONG = 64; // ticks between two looks from which on nobody is followed from one to the other
const ARMS = "tile spear bow shield arrows whose horn".split(" "); // those on the ground
const BUCKETS = "tile sound water whose".split(" "); // those that stand about
const WORKS = "tile wood stone gate door struck house rails village".split(" ");
const VILLAGES = "number tile since planner debts people grown keep brought shared paid robbed feeds ways chose plan lore seats heir why side_ended side_done spent saves_for saves_why stage places lacks has may_have".split(" ");
const JOBS = "number village goal tile person by_day pay offers parts taken done failed turns good upkeep".split(" ");
const BOATS = "number x y bow_x bow_y parts begun sound water tied whose crew rowers speed wood stone ore food look barrels cured whole lots lines_were landed landed_at".split(" ");
const SHOALS = "x y kind fresh fish full".split(" ");
const HOLES = "tile open rods lines_were landed landed_at".split(" ");
const TEAMS = "house plow sledge seed used_by load cuts plowed hauled".split(" ");
const SITES = "what corner wide deep way".split(" ");
const BELOW = "rock left water stains hollows done trod heaps".split(" ");
const BODIES = "what tile x y uid house size ill rot within grave buried below by".split(" ");
const LAND = "level kind warmth flowx flowy pool mines dug props rungs".split(" ");
/** What never changes about the land. */
const LAID = "driftx drifty sights flats bog steam hot".split(" ");
/** The engine's names of what changes slowly, or of all the rest. */
const named = (slow) => [...FOLLOWED, ...PERHAPS].filter(([ours]) => SLOW.has(ours) === slow).map(([, theirs]) => theirs);

/** What few tiles have: a fire, one that got away, food, water that somebody poured. Where they are is found out beside the picture. */
const PLACES = Object.entries({ fire: "tiles.fire", blaze: "tiles.blaze", pile: "tiles.pile", doused: "tiles.doused" });

/** All that a look asks of the engine: lists and calls, and after how many ticks it asks for them again, or
 * which number of the engine has to change before it does. */
export const WANTS = [
  { every: 1, lists: ["tick", "turns", ...named(false), ...columns("works", WORKS), ...columns("arms", ARMS), ...columns("buckets", BUCKETS), ...columns("sites", SITES), ...columns("teams", TEAMS), ...columns("villages", VILLAGES), ...columns("jobs", JOBS), ...columns("bodies", BODIES), ...columns("boats", BOATS), ...columns("shoals", SHOALS), ...columns("holes", HOLES)], calls: ["goals", "events", "wares", "plans", "centers", "tracks"], filled: PLACES.map(([, theirs]) => theirs) },
  { every: SELDOM, lists: [...named(true), "map.kind"], calls: [] },
  { every: BELONGS, lists: [], calls: ["territory"] },
  { when: "below.news", lists: columns("below", BELOW), calls: [] }, // somebody has dug
  { when: "turns", lists: [...columns("map", [...LAND, ...LAID]), "tiles.wet", "tiles.ice"], calls: [] }, // the ground has changed
];

function table(name, columns) {
  return Object.fromEntries(columns.split(" ").map((column) => [column, `${name}.${column}`]));
}

function columns(name, all) {
  return all.map((column) => `${name}.${column}`);
}

const BEAST = -2; // what an event says of an animal is this, less its row

export class WorldView {
  constructor(engine) {
    this.engine = engine;
    this.selected = -1;
  }

  /** Call after the engine has begun a new island. */
  begin() {
    const map = Object.fromEntries([...LAND, ...LAID].map((name) => [name, this.engine.find(`map.${name}`)]));
    const width = map.level.length ** 0.5;
    this.land = new Land({ width, height: width, ...map });
    this.shaped = this.engine.get("turns")[0];
    this.camera = new Camera(this.land);
    this.stack = this.camera.stack = new Under(this.land);
    this.insides = new Insides(this.land);
    this.groups = new Groups(this.engine);
    this.moves = new Moves(this.land);
    this.fleet = new Fleet(this.land);
    Object.assign(this, { now: null, home: -1, family: -1, marked: -1, ringed: -1, open: new Map(), storeys: [0, 0, 0, 0], pit: null, layout: new Layout(this.land) });
    this.past = new Past(this.land, this.layout);
    this.arrows = new Arrows(this.land);
    this.charged = new Map(); // animals that struck of late: whom, and when
    this.fields = new Fields();
    this.standing = new Standing(this.land);
    this.room = new Room(this.land);
    this.press = new Press(this.land);
    this.burns = new Burns();
    this.chores = new Chores();
    this.turned = null;
    this.dust = []; // where something came down: { x, y, reach, much, since }
    Object.assign(this, { inner: [], alarms: [], cores: [], built: null, storm: 0, clear: 0, blend: 1 });
    this.look();
    this.select(-1);
  }

  /** Takes a new look at the world, some ticks after the last. */
  look() {
    const now = { tick: this.engine.get("tick")[0] };
    const last = this.now && now.tick > this.now.tick && Math.floor(now.tick / SELDOM) === Math.floor(this.now.tick / SELDOM) ? this.now : null;
    const read = (ours, theirs) => (last && SLOW.has(ours) ? last[ours] : this.engine.find(theirs));
    for (const [ours, theirs] of FOLLOWED) now[ours] = read(ours, theirs);
    for (const [ours, theirs] of PERHAPS) now[ours] = read(ours, theirs);
    // The tiles that have some of it.
    now.places = Object.fromEntries(PLACES.map(([ours, theirs]) => [ours, [...(this.engine.filled(theirs) ?? [])]]));
    for (const [name, columns] of [["works", WORKS], ["arms", ARMS], ["buckets", BUCKETS], ["villages", VILLAGES], ["jobs", JOBS], ["bodies", BODIES], ["boats", BOATS], ["shoals", SHOALS], ["holes", HOLES], ["teams", TEAMS]]) {
      const table = columns.map((column) => [column, this.engine.find(`${name}.${column}`)]);
      if (table[0][1]?.length) now[name] = Object.fromEntries(table);
    }
    this.readSites(SITES.map((name) => this.engine.find(`sites.${name}`)));
    // The ground and the waters are what people make of them.
    const shaped = this.engine.get("turns")[0];
    if (shaped !== this.shaped) {
      this.shaped = shaped;
      this.turned = Object.fromEntries(LAND.map((name) => [name, this.engine.find(`map.${name}`)]));
      now.wet = this.engine.get("tiles.wet");
      now.ice = this.engine.get("tiles.ice");
    }
    this.reshape();
    this.land.fall(now.firm);
    if (this.engine.find("below.rock")) this.stack.read(Object.fromEntries(BELOW.map((name) => [name, this.engine.get(`below.${name}`)])));
    now.lying = this.stack.exists ? this.stack.piles() : [];
    // Woods that people cut become grass, and grass where trees were planted becomes a wood.
    if (!last) this.land.kind.set(this.engine.get("map.kind"));
    this.land.ice = now.ice;
    this.fields.read(now);
    this.burns.read(now);
    this.standing.read(now, this.sizes);
    this.press.read(now);
    now.wares = new Map();
    const wares = this.engine.ask("wares") ?? [];
    for (let k = 0; k < wares.length; k += 5) now.wares.set(wares[k], { wood: wares[k + 1], coal: wares[k + 2], blades: wares[k + 3], points: wares[k + 4] });
    now.plans = plansOf(this.engine.ask("plans"));
    now.lines = tracksOf(this.engine.ask("tracks"));
    this.cores = cores(now);
    this.room.read(now, this.standing, [...this.sites, ...this.cores]);
    now.centers = centersOf(this.engine.ask("centers"));
    this.towers = new Set(this.cores.filter(({ what, done }) => what === TOWER && done >= 1).flatMap((site) => squares(site, this.land.width)));
    now.goal = this.engine.goals();
    now.size = now.energy.map((_, i) => now.genes[i * GENES + SIZE_GENE]);
    this.before = this.now && now.tick - this.now.tick <= LONG ? this.now : now;
    this.gap = Math.max(1, now.tick - this.before.tick);
    this.now = now;
    this.groups.look(now, this.chores);
    this.layout.read(now, this.moves.time, this.gap, this.chores);
    this.lens?.read(this);
    this.past.look(this.before, now, this.moves.time, this.groups);
    this.dark = now.tick % DAY > DAWN_TO_DUSK * DAY;
    if (this.home >= 0 && !this.shelter(this.home)) this.home = -1;
    const h = this.home >= 0 ? now.home[this.home] : -1;
    this.family = h >= 0 && now.owner[h] >= 0 && !(now.stores?.[h] >= 0) ? now.housed[h] : -1;
    const s = this.selected;
    if (s >= 0 && (now.uid[s] !== this.uid || now.energy[s] <= 0)) this.select(-1);
    const plots = [...this.standing.all.values(), ...this.sites];
    const homes = plots.map(({ corner, wide, deep }) => `${corner} ${wide} ${deep}`).join();
    if (homes === this.built) return;
    this.built = homes;
  }

  /** Looks at the island by one question, or by none: see lens.js. */
  through(lens) {
    this.lens = lens;
    lens?.read(this);
  }

  /** Takes over the ground that people have changed, where that was not done a moment ago. */
  reshape() {
    if (!this.turned || !this.chores.turn("reshape", SETTLES)) return;
    this.land.reshape(this.turned);
    this.turned = null;
  }

  /** Other buildings than homes. The list is the same one until something about them changes. */
  readSites([what, corner, wide, deep, way]) {
    const all = Array.from(what ?? [], (_, k) => ({ what: what[k], corner: corner[k], wide: wide[k], deep: deep[k], way: way[k] })).filter((site) => site.wide > 0);
    const name = JSON.stringify(all);
    if (name === this.sited) return;
    Object.assign(this, { sites: all, sited: name });
  }

  /** Notes what happened between people: see EVENTS in names.js. */
  mark(events) {
    if (!events.length) return;
    const rows = new Map(Array.from(this.now.uid, (uid, i) => [uid, i]));
    this.moves.mark(events, this.now, rows);
    for (const [kind, who, whom, t] of events) this.shake(EVENTS[kind], who, whom, t);
    this.past.poured = [];
    for (const [kind, who, , t] of events) if (EVENTS[kind] === "poured" && rows.has(who)) this.past.pour(t, rows.get(who), this.before, this.now, this.moves.time);
    for (const [i, at] of this.past.poured) this.moves.pour(this.now, i, at);
    const where = (uid) => {
      const i = rows.get(uid);
      return i === undefined ? null : [this.now.px[i], this.now.py[i], i];
    };
    this.past.mark(events, this.now, this.moves.time, where);
    this.arrows.mark(events, this, rows);
    this.charge(events, rows);
    this.alarms = [...this.alarms.filter((call) => calling(call, this.moves.time)), ...called(events, this.now, this.moves.time, where)];
  }

  /** Animals that turned on somebody and struck: each leaps at whoever it was, who staggers, and dust flies up. */
  charge(events, rows) {
    const { now, moves } = this;
    for (const [kind, who, whom] of events) {
      if (EVENTS[kind] !== "charged") continue;
      const [a, i, b] = [BEAST - who, rows.get(whom), BEAST - whom];
      const at = i !== undefined ? [now.px[i], now.py[i]] : whom <= BEAST && b < now.ax.length ? [now.ax[b], now.ay[b]] : null;
      if (!at || !(a < now.ax.length)) continue;
      this.charged.set(a, { at, since: moves.time });
      this.past.cloud(...at, 0.14, 0.34, moves.time, true);
      if (i === undefined) continue;
      const body = moves.body(now, i);
      moves.turn(body, [now.ax[a], now.ay[a]], body.act);
      body.reels = moves.time;
    }
  }

  /** The earth shook, or a slope came down: dust, and a tremble for whoever looks on from near by. */
  shake(name, who, whom, t) {
    if (name === "erupted") this.camera.tremble(Math.max(0, 0.7 - Math.hypot(t % this.land.width - this.camera.now.x, t / this.land.width - this.camera.now.y) / 90));
    if (name !== "shook" && name !== "slid") return;
    const [x, y] = this.land.centre(t);
    const strong = name === "shook" ? who / 100 : 0.3;
    this.dust.push({ x, y, reach: name === "shook" ? 24 * strong : 3, much: name === "shook" ? 420 : 40, since: this.moves.time });
    const far = Math.hypot(x - this.camera.now.x, y - this.camera.now.y);
    this.camera.tremble(strong * Math.max(0, 1 - far / (name === "shook" ? 70 : 14)));
  }

  select(i) {
    this.selected = i;
    this.uid = i >= 0 ? this.now.uid[i] : -1;
    this.follow = i >= 0;
  }

  /** Smoke from every charcoal pit that smolders and every forge at work. */
  smoke(dt) {
    this.puffs = (this.puffs ?? 0) + dt;
    if (this.puffs < PUFFS || this.camera.distant) return;
    this.puffs = 0;
    for (const { what, corner, wide, deep, lit } of this.cores) {
      const { width } = this.land;
      const [x, y] = [(corner % width) + wide / 2, ((corner / width) | 0) + deep / 2];
      if (lit && this.camera.sees(x, y)) this.past.smoke(what === PIT ? x : x - 0.42 * (wide / 2), y, what === PIT ? 0.6 : 1.9, this.moves.time);
    }
  }

  /** One frame on. `blend`, 0 to 1, is how far the clock is from the last look but one to the last. */
  step(blend, dt) {
    this.blend = blend;
    this.fleet.step(this, this.moves.time, dt);
    this.chores.step(dt);
    this.reshape();
    if (this.dust.length) this.dust = settled(this.dust, this.moves.time);
    this.moves.step(this, dt);
    this.arrows.step(this);
    this.smoke(dt);
    this.standing.step(dt);
    const ease = 1 - Math.exp(-dt * OPENS);
    this.storm += ((this.now.weather[0] > 0 ? 1 : 0) - this.storm) * ease * 0.3;
    this.clear += ((this.selected >= 0 || this.home >= 0 ? 1 : 0) - this.clear) * ease;
    const { x, y } = this.camera.now;
    const looks = !this.still;
    const watched = this.selected >= 0 ? this.under(this.land.tile(...this.where(this.selected))) : -1;
    const looked = SWITCHES.insides ? this.looksInto(looks, watched) : null;
    for (const t of this.now.house) {
      const [cx, cy] = this.land.place(t);
      const what = core(this.now, this.now.home[t]);
      const [from, by] = what === CENTER ? SEES_ALL_ROOMS : [SEES_IN, NEAR_MIDDLE];
      const near = looks && this.camera.spans < from && Math.hypot(cx - x, cy - y) < by;
      const goal = SWITCHES.insides ? (t === looked ? 1 : 0) : (!what || what === CENTER) && (t === this.home || t === watched || near) ? 1 : 0;
      const open = this.openness(t);
      this.open.set(t, open + (goal - open) * ease);
    }
    // Other buildings than homes go by their place in the list.
    this.inner = !SWITCHES.insides ? [] : [...this.sites, ...this.cores].map((site, k) => {
      if (site.t !== undefined) return this.openness(site.t);
      const open = this.inner[k] ?? 0;
      return open + ((looked === site ? 1 : 0) - open) * ease;
    });
    this.descend(ease);
    this.insides.within = this.guests();
    this.insides.step(this);
    this.now.lamps = this.insides.lamps();
    if (!this.follow || this.watched < 0) return;
    const [u, v] = this.where(this.watched);
    this.camera.fly({ x: u, y: v });
  }

  /**
   * The one building that is open: the one that was tapped, or else the one in the middle of the picture, when it is near. Of
   * several the one that was open stays so until another is clearly nearer. A tile, or a site that is no home yet.
   */
  looksInto(looks, watched) {
    const { now, land, camera } = this;
    const { x, y } = camera.now;
    const all = [];
    const add = (one, u, v, [from, by]) => {
      const off = Math.hypot(u - x, v - y) - (one === this.looked ? STAYS : 0);
      if (looks && camera.spans < from && off < by) all.push({ one, off });
    };
    if (this.home >= 0) return (this.looked = this.home);
    if (watched >= 0 && this.shelter(watched)) return (this.looked = watched);
    now.house.forEach((t, h) => {
      if (now.strength[h] > 0) add(t, ...land.place(t), core(now, h) === CENTER ? SEES_ALL_ROOMS : [SEES_IN, NEAR_MIDDLE]);
    });
    for (const site of this.sites) add(site, (site.corner % land.width) + site.wide / 2, ((site.corner / land.width) | 0) + site.deep / 2, [SEES_IN, NEAR_MIDDLE]);
    this.looked = all.length ? all.reduce((a, b) => (b.off < a.off ? b : a)).one : null;
    return this.looked;
  }

  /** What is open, so that trees before it make way: where that is, how wide, and how much. */
  focus() {
    let [most, at] = [0, null];
    for (const room of this.insides.rooms.values()) if (room.open > most) [most, at] = [room.open, room];
    this.sites.forEach(({ corner, wide, deep }, k) => {
      const [x, y] = [(corner % this.land.width) + wide / 2, ((corner / this.land.width) | 0) + deep / 2];
      if (this.inner[k] > most) [most, at] = [this.inner[k], { x, y, half: [wide / 2, deep / 2] }];
    });
    // On the way down to it that comes little by little.
    const much = this.home >= 0 ? most : most * clamp((CLEARS[0] - this.camera.spans) / (CLEARS[0] - CLEARS[1]));
    return at ? [...(at.middle ?? [at.x, at.y]), at.round ? at.round + 0.12 : Math.hypot(...(at.wide ?? at.half)), much] : [0, 0, 1, 0];
  }

  /** How far the upper floors of the center that is being looked into are gone, and the floor over its cellar. */
  descend(ease) {
    const { x, y } = this.camera.now;
    const spans = this.still ? Infinity : this.camera.spans;
    const near = [];
    for (const center of this.now.centers?.values() ?? []) {
      for (const part of this.openness(center.tile) > 0.5 ? center.parts : []) {
        const [u, v] = placed(center, this.land, ...middle(part));
        if (part.kind === CELLAR && part.done >= 1 && Math.hypot(u - x, v - y) < OVER_IT) near.push({ tile: center.tile, u, v });
      }
    }
    if (near.length && (!this.pit || this.storeys[2] < 0.1)) this.pit = near[0];
    const goals = SEES_BELOW.map((from, k) => spans < from && (k < 2 || near.length > 0));
    this.storeys = this.storeys.map((v, k) => v + (goals[k] - v) * ease);
  }

  /** The squares where the ground is open so that one sees into a cellar, from one corner to the other. */
  get opened() {
    return this.pit && this.storeys[2] > 0.5 ? [this.pit.u - INSIDE, this.pit.v - INSIDE, this.pit.u + INSIDE, this.pit.v + INSIDE] : [0, 0, 0, 0];
  }

  /** From 1 at midsummer to -1 at midwinter, as in the engine. */
  season() {
    const p = 2 * this.year;
    return p < 1 ? 4 * p * (1 - p) : -4 * (p - 1) * (2 - p);
  }

  /** How much of the year has passed, from 0 to 1. It begins in the middle of spring. */
  get year() {
    return (this.now.tick % YEAR) / YEAR;
  }

  /** C at the shore on these days. */
  get mean() {
    return this.now.climate[0] + SWING * this.season();
  }

  /** Whether forager i belongs to home h, as in the engine. */
  belongs(i, h) {
    const { owner, father, mother, dwells, house } = this.now;
    const parents = owner[h] >= 0 && (owner[h] === father[i] || owner[h] === mother[i]);
    return parents || dwells[i] === house[h];
  }

  /** Whether forager i is on its way to a home that others own, and close to it. */
  stalks(i) {
    const { goal, home, owner, px, py, strength } = this.now;
    const h = goal[i] >= 0 ? home[goal[i]] : -1;
    if (h < 0 || owner[h] < 0 || strength[h] < HUT || this.belongs(i, h)) return false;
    if (this.now.group[i] >= 0 && this.now.group[i] === this.groups.homes.get(goal[i])) return false;
    const [x, y] = this.land.centre(goal[i]);
    return Math.hypot(x - px[i], y - py[i]) < STALKS_FROM;
  }

  /** Whether there is a home on tile t. */
  shelter(t) {
    return this.now.strength[this.now.home[t]] > 0;
  }

  /** The tile that everything in the building on tile t lies on, or t itself. */
  under(t) {
    const h = this.now.home[t];
    return h >= 0 ? this.now.house[h] : t;
  }

  /** How high somebody on a watchtower on tile t stands over the ground. */
  perch(t) {
    return this.towers?.has(t) ? platform(this.standing.of(this.under(t))) : 0;
  }

  /** How far the roof over tile t is lifted, from 0 to 1. */
  openness(t) {
    return this.open.get(this.under(t)) ?? 0;
  }

  /** Everyone alive under each roof, by its tile. */
  guests() {
    const { now, land } = this;
    if (this.counted === now) return this.within;
    this.counted = now;
    const all = (this.within = new Map());
    for (let i = 0; i < now.px.length; i++) {
      const t = this.under(land.tile(now.px[i], now.py[i]));
      if (now.energy[i] <= 0 || now.carried[i] || !this.shelter(t) || core(now, now.home[t]) === PIT) continue;
      if (all.has(t)) all.get(t).push(i);
      else all.set(t, [i]);
    }
    return all;
  }

  /** Where somebody is who is below ground: x, how high, y; or null. `Seen` says whether the cut shows it. */
  beneath(i) {
    const { now, stack } = this;
    if (!(now.below?.[i] >= 0) || !stack.exists) return null;
    const [t, z] = stack.place(now.below[i]);
    let [x, y] = this.land.centre(t);
    let high = z;
    if (now.face[i] >= 0) {
      const [n, up] = stack.place(now.face[i]);
      const [u, v] = this.land.centre(n);
      // Into the next block, or close to the rock that is broken.
      const k = stack.rock[now.face[i]] ? 0.25 : Math.min(1, now.inward[i]);
      [x, y, high] = [x + (u - x) * k, y + (v - y) * k, z + (up - z) * (stack.rock[now.face[i]] ? 0 : k)];
    }
    const near = this.land.tile(x, y);
    return { x, y, high: high * RISE + 0.05, z, seen: stack.on && z <= stack.cut && z >= stack.cut - ROOFS && stack.cuts(near) && stack.top(near).sunk };
  }

  /** Where forager i is at this moment. */
  where(i) {
    const beneath = this.beneath(i);
    if (beneath) return [beneath.x, beneath.y];
    const { before: a, now: b, blend } = this;
    const far = Math.abs(a.px[i] - b.px[i]) + Math.abs(a.py[i] - b.py[i]) > 4 * this.gap;
    if (a.uid[i] !== b.uid[i] || far) return [b.px[i], b.py[i]];
    return [a.px[i] + (b.px[i] - a.px[i]) * blend, a.py[i] + (b.py[i] - a.py[i]) * blend];
  }

  /** The forager drawn closest to a point of the screen, or -1. Those under a roof cannot be seen. */
  at(sx, sy) {
    const { now, land } = this;
    let [best, near] = [-1, REACH];
    for (let i = 0; i < now.px.length; i++) {
      // Somebody who came this moment is not drawn yet.
      if (now.energy[i] <= 0 || !this.moves.bodies[i]) continue;
      const beneath = this.beneath(i);
      if (beneath && !beneath.seen) continue;
      const [x, y] = this.moves.place(i);
      const t = land.tile(x, y);
      const what = core(now, now.home[t]);
      const hidden = now.strength[now.home[t]] >= HUT && (SWITCHES.insides ? what !== TOWER : !what || what === GRANARY || what === CENTER);
      if (hidden && this.openness(t) < 0.5) continue;
      const [a, b] = this.camera.screen(x, (beneath?.high ?? land.at(x, y) + this.perch(t)) + stature(now.age[i], now.size[i]) / 2, y);
      const far = Math.hypot(a - sx, b - sy);
      if (far < near) [best, near] = [i, far];
    }
    return best;
  }

  /** The tile of the home under a point of the screen, or -1. */
  homeAt(sx, sy) {
    const { land, now, camera } = this;
    const far = (t) => {
      const [x, y] = land.place(t);
      const [a, b, away] = camera.screen(x, land.at(x, y) + 0.4, y);
      return Math.hypot(a - sx, b - sy) - Math.max(REACH * 0.7, 0.75 / (camera.pixel * away));
    };
    const all = [...now.house].filter((_, h) => now.strength[h] > 0);
    const best = all.reduce((a, b) => (far(b) < far(a) ? b : a), all[0]);
    return best !== undefined && far(best) < 0 ? best : -1;
  }

  /** Whoever is followed, or only pointed at, or -1. */
  get watched() {
    return this.selected >= 0 ? this.selected : this.ringed;
  }

  /** The ring around whoever is followed, or around the tile that was shaped last: where, how wide, and half as thick as its line. */
  ring() {
    const pixel = this.camera.pixel * this.camera.now.far;
    if (this.selected < 0 && this.ringed < 0 && this.marked >= 0) return [...this.land.centre(this.marked), 0.66, Math.max(0.03, 1.2 * pixel)];
    if (this.watched < 0) return [0, 0, -99, 1e-3];
    const [x, y] = this.moves.place(this.watched);
    return [x, y, Math.max(0.3, 9 * pixel), Math.max(0.02, 1.2 * pixel)];
  }

  /** What is being looked at, how far the trees before it have made way, from 0 to 1, and how wide if it is large. */
  interest() {
    const open = (c) => this.openness(c.tile);
    const center = [...(this.now.centers?.values() ?? [])].reduce((a, c) => (open(c) > (a ? open(a) : 0.02) ? c : a), null);
    if (center && this.selected < 0) return [...placed(center, this.land, 0, 0), open(center), WIDE_VIEW];
    const [x, y, wide, much] = this.focus();
    if (much > 0.02 && this.selected < 0) return [x, y, much, Math.max(1, 1.15 * wide)]; // trees before an open building
    if (this.watched >= 0) this.point = this.moves.place(this.watched);
    else if (this.home >= 0) this.point = this.land.place(this.home);
    return [...(this.point ?? [0, 0]), this.clear];
  }
}
