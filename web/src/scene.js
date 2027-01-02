// The island as it is drawn: everything on it, first as the sun sees it, for the shadows, and then as
// the eye does.

import { Animals } from "./animals.js";
import { Bodies, NOBODY } from "./bodies.js";
import { Currents } from "./currents.js";
import { Covers } from "./covers.js";
import { Dung } from "./dung.js";
import { Hay } from "./hay.js";
import { Boats } from "./boats.js";
import { Buckets } from "./buckets.js";
import { Buildings } from "./buildings.js";
import { Centers } from "./center.js";
import { Fog } from "./fog.js";
import { Cut, Diggings, Mouths } from "./below.js";
import { Fish } from "./fish.js";
import { Falls } from "./falls.js";
import { Fires } from "./fires.js";
import { Fishes } from "./shoals.js";
import { Holes } from "./holes.js";
import { Floods } from "./floods.js";
import { Food, STOOD } from "./food.js";
import { Picture, Shade, drawn } from "./gl.js";
import { BLOCK } from "./groups.js";
import { pathways } from "./lanes.js";
import { Ground } from "./ground.js";
import { Homes } from "./homes.js";
import { Furniture } from "./insides.js";
import { Lava } from "./lava.js";
import { Ladders } from "./ladders.js";
import { snow } from "./land.js";
import { light, sunView } from "./light.js";
import { Mines } from "./mines.js";
import { Pillars } from "./pillars.js";
import { Posts } from "./posts.js";
import { People } from "./people.js";
import { Plumes } from "./plumes.js";
import { Drives } from "./drives.js";
import { Pins } from "./pins.js";
import { Plants } from "./plants.js";
import { Plots } from "./plots.js";
import { Rain } from "./rain.js";
import { Talk } from "./talk.js";
import { Teams } from "./teams.js";
import { Tracks } from "./tracks.js";
import { Terrain } from "./terrain.js";
import { Trees } from "./trees.js";
import { Turf } from "./turf.js";
import { Reeds } from "./reeds.js";
import { Tides } from "./tides.js";
import { Traces } from "./traces.js";
import { Weapons } from "./weapons.js";
import { Sounds } from "./sounds.js";
import { Works } from "./works.js";
import { Water } from "./water.js";
import { project } from "./matrix.js";
import { clamp } from "./theme.js";

const SHADE = 2048; // pixels along the side of the picture that the sun takes
const HAZE = [0.36, 0.6, 0.68]; // over the sea, far off
const SPECKS = 6; // pixels to a tile below which only what is large casts a shadow
const CASTS = new Set([Homes, Works, Trees, Buildings, Centers]);
const AHEAD = 0.62; // of the distance to the eye: how far around its middle shadows are drawn
const FAR_OFF = [14, 40]; // tiles across the screen between which it comes to show fully who holds which land
const NEAR_BY = 0.3; // and how much of it shows from close by
const CALM = 0.3; // seconds at least between two times that changed ground and turned waters are laid anew
const SLOW = new Set([Reeds, Turf, Plots, Covers, Dung, Mines, Pillars, Posts]); // what changes little from one look to the next
const HINTS = new Set([Drives, Pins]); // what points at things: not for whoever has only just come
const WAITS = 0.25; // seconds that such things may wait while the eye rests
const LAMP = 200; // the tick whose light the cut island is seen in: a morning
const DEPTHS = [0.055, 0.09, 0.11]; // around it
const DEAD = 8; // ticks between two looks at where the dead lie
const [WALL, SIDE] = [0.07, 0.46]; // tiles: half as thick as a fence, and from the middle of a tile to what goes around it
const SMALL = 0.8; // of full resolution: below it shadows are drawn anew every other frame, and everything with fewer corners
const [FULL, SPARSE] = [650e3, 400e3]; // triangles in a picture above which everything gets fewer corners, and below which it has all of them again
const SPARE = 0.6; // everything is as rough then as if it were so much smaller on the screen

export class Scene {
  constructor(gl) {
    Object.assign(this, { gl, canvas: gl.canvas, frame: 0 });
    this.shade = new Shade(gl, 3, SHADE);
    this.terrain = new Terrain(gl);
    this.water = new Water(gl);
    this.cut = new Cut(gl);
    this.currents = new Currents(gl);
    this.falls = new Falls(gl);
    this.floods = new Floods(gl);
    this.tides = new Tides(gl);
    this.fog = new Fog(gl);
    this.lava = new Lava(gl);
    this.plumes = new Plumes(gl);
    this.fires = new Fires(gl);
    this.rain = new Rain(gl);
    this.solids = [Homes, Furniture, Works, Plots, Food, Fish, Trees, Turf, Reeds, People, Animals, Teams, Plants, Weapons, Covers, Dung, Hay, Mines, Mouths, Diggings, Tracks, Pillars, Posts, Ladders, Buckets, Boats, Holes, Fishes, Drives, Pins, Talk, Buildings, Centers].map((Kind) => new Kind(gl));
    this.traces = new Traces(gl);
    this.sounds = new Sounds(gl);
    this.dead = new Bodies(gl);
    this.solids.push(this.fires, this.traces, this.dead, this.sounds);
    gl.enable(gl.DEPTH_TEST);
  }

  /** Call for every new island. */
  begin(land) {
    this.ground?.drop();
    this.ground = new Ground(this.gl, land);
    const blocks = [land.width, land.height].map((tiles) => Math.ceil(tiles / BLOCK));
    this.claims?.forEach((picture) => picture.drop());
    this.claims = [4, 5].map((unit) => new Picture(this.gl, unit, ...blocks));
    this.claimed = undefined;
    this.squares?.drop();
    this.squares = new Picture(this.gl, 6, land.width, land.height);
    this.ruled = undefined;
    this.plague?.drop();
    this.plague = new Picture(this.gl, 7, land.width, land.height);
    this.ailed = undefined;
    this.paths?.drop();
    this.paths = new Picture(this.gl, 8, land.width, land.height);
    this.paved = undefined;
    this.terrain.begin(land);
    this.water.begin(land);
    this.currents.begin(land);
    this.falls.begin(land);
    this.floods.begin();
    this.tides.begin();
    this.fog.begin();
    this.lava.begin();
    this.plumes.begin();
    land.changed.clear();
    this.waits = 0;
    this.built = this.seen = undefined;
  }

  /** Lays ground and waters anew where they have changed, each in a frame of its own. */
  *relay(land) {
    const changed = [...land.changed];
    land.changed.clear();
    for (const drawn of [this.terrain, this.water]) {
      drawn.renew(changed);
      yield;
    }
    this.falls.begin(land);
  }

  /** Fits the canvas to its box. `share` of its full resolution is enough while time is short. */
  fit(share) {
    const { canvas } = this;
    const scale = Math.min(2, devicePixelRatio || 1) * share;
    const [w, h] = [canvas.clientWidth, canvas.clientHeight].map((v) => Math.round(v * scale));
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    this.share = share;
  }

  draw(view, dt) {
    const { gl } = this;
    view.spares = this.share < SMALL || this.full ? SPARE : 1;
    drawn.triangles = 0;
    if (this.built !== view.built || this.moved !== view.land.moved) {
      Object.assign(this, { built: view.built, moved: view.land.moved });
      this.ground.stale();
    }
    if (view.land.changed.size) view.chores.begin("land", CALM, () => this.relay(view.land));
    this.ground.look(view.now, view.mean, view.chores);
    for (const drawn of [this.floods, this.tides, this.fog, this.lava]) drawn.look(view.now, view.land, view.chores);
    this.plumes.look(view.now, view.land, view.dust);
    const claimed = `${view.groups.seen} ${view.selected}`;
    if (this.claimed !== claimed && view.groups.land) {
      const land = view.groups.claims(view.selected < 0 ? -1 : view.now.group[view.selected]);
      land.forEach((picture, k) => this.claims[k].load(picture));
    }
    this.claimed = claimed;
    if (view.grid?.picture && this.ruled !== view.grid.version) {
      this.ruled = view.grid.version;
      this.squares.load(view.grid.picture);
    }
    if (view.ailing && this.ailed !== view.now) this.ail(view.now);
    if (view.now.quarters && this.paved !== view.now.quarters) {
      this.paved = view.now.quarters;
      view.lanes = pathways(view.now.quarters, view.land);
      this.paths.load(view.lanes);
    }
    const { still, rests } = this.still(view);
    this.waits += dt;
    const waits = rests && this.waits < WAITS;
    if (!waits) this.waits = 0;
    if (!still) {
      const beasts = this.solids.find((kind) => kind instanceof Animals).step(view, dt);
      // From afar nobody sees who stands on whom.
      if (!view.camera.distant) {
        view.solid = this.standing(view);
        view.moves.crowd(view, dt, beasts);
      }
      view.moves.rides(view);
      view.treads = treads(view);
    }
    for (const kind of this.solids) kind.gather(view, dt, still || (waits && SLOW.has(kind.constructor)), rests);
    const under = view.stack;
    if (under.on) this.cut.look(under);
    const scene = this.describe(view);
    const everything = () => {
      if (under.on) this.cut.draw(scene);
      else this.terrain.draw(scene, inSight(scene.view, view.land));
      const all = !scene.shading || scene.near >= SPECKS;
      const quiet = (kind) => (view.plain && HINTS.has(kind.constructor)) || (view.hush && kind instanceof Talk);
      for (const kind of this.solids) if ((all || CASTS.has(kind.constructor)) && !quiet(kind)) kind.draw(scene);
    };
    if (this.frame++ % (this.share < SMALL ? 2 : 1) === 0) {
      this.lastSun = sunView(scene.sunWay, scene.middle, view.camera.now.far * AHEAD, SHADE);
      Object.assign(scene, { ...this.lastSun, shading: true, view: this.lastSun.sunView });
      this.shade.within(everything);
    }
    Object.assign(scene, { ...this.lastSun, shading: false, view: view.camera.view });
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(...scene.haze, 1);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    everything();
    this.lava.draw(scene);
    const sees = inSight(scene.view, view.land);
    if (!under.on) {
      this.water.draw(scene, sees);
      this.tides.draw(scene, sees);
      this.currents.draw(scene, sees);
      this.falls.draw(scene, sees);
      this.floods.draw(scene);
    }
    this.traces.veil(scene);
    this.dead.veil(scene);
    this.sounds.veil(scene);
    this.fires.shine(scene);
    this.plumes.draw(scene, sees);
    this.fog.draw(scene, sees);
    this.rain.draw(scene);
    if (!view.plain) this.solids.find((kind) => kind instanceof Drives).veil(scene);
    this.full = drawn.triangles > (this.full ? SPARSE : FULL);
  }

  /** By tile the trunks, rocks, walls, stacks of hay, sacks and baskets, pits, dung, graves and dead bodies that stand there or reach into it, three numbers for each: where, and how wide. */
  standing({ land, layout, now, stack }) {
    const looked = Math.floor(now.tick / DEAD);
    const [trees, mines, hay, food, dung] = [Trees, Mines, Hay, Food, Dung].map((Kind) => this.solids.find((kind) => kind instanceof Kind));
    if (this.trunks === trees.squares && this.heaps === hay.stacks && this.raised === layout.all && this.goods === food.stands && this.pits === stack.mouths && this.looked === looked && this.stood === land) return this.stands;
    Object.assign(this, { trunks: trees.squares, heaps: hay.stacks, raised: layout.all, goods: food.stands, pits: stack.mouths, looked, stood: land, stands: new Map() });
    const add = (x, y, r) => {
      const seen = new Set();
      for (const [i, j] of [[0, 0], [1, 0], [0, 1], [-1, 0], [0, -1]]) {
        const t = land.tile(x + i * (r + 0.2), y + j * (r + 0.2));
        if (seen.has(t)) continue;
        seen.add(t);
        if (this.stands.has(t)) this.stands.get(t).push(x, y, r);
        else this.stands.set(t, [x, y, r]);
      }
    };
    trees.trunks(add);
    mines.rocks(land, add);
    for (const { at, size } of hay.stacks ?? []) add(...at, 0.42 * size);
    for (const [x, , y] of food.stands ?? []) add(x, y, STOOD);
    for (const [x, y, r] of food.heaps ?? []) add(x, y, r);
    for (const { t, way } of this.pits ?? []) if (way < 0) add(...land.centre(t), 0.36);
    for (const [x, y] of dung.spots ?? []) add(x, y, 0.2);
    now.bodies?.what.forEach((what, b) => what === NOBODY || now.bodies.by[b] >= 0 || now.bodies.below?.[b] >= 0 || (now.bodies.rot[b] >= 1 && !now.bodies.buried[b]) || add(now.bodies.x[b], now.bodies.y[b], 0.24));
    for (const { x, y, arms, ring } of layout.all) {
      // A wall is a row of posts here, half a step from each other. Through a door anybody may go.
      const row = (u, v, way, long) => { for (let k = 0.125; k <= long; k += 0.25) add(u + k * Math.cos(way), v - k * Math.sin(way), WALL); };
      if (ring) for (const { side: [dx, dy], door } of ring) door || row(x + SIDE * (dx + dy), y + SIDE * (dy - dx), Math.atan2(-dx, -dy), 2 * SIDE);
      else for (const [way, long] of arms) row(x, y, way, long / 2);
    }
    return this.stands;
  }

  /** Which ground is fouled, and where it smells of the dead. */
  ail(now) {
    this.ailed = now;
    const picture = new Uint8Array(4 * now.moist.length);
    for (let t = 0; t < now.moist.length; t++) [picture[4 * t], picture[4 * t + 1]] = [255 * Math.min(1, now.foul?.[t] ?? 0), 255 * Math.min(1, now.reek?.[t] ?? 0)];
    this.plague.load(picture);
  }

  /** Whether the last picture was of the same tick from the same place, or at least from there. What neither moves
   * nor passes from one look into another then stays on the graphics chip as it is. */
  still({ now, camera, stack: under }) {
    const { view, wide, high } = camera;
    const seen = [wide, high, under.on, under.cut, under.version, ...view];
    const rests = this.seen?.every((v, k) => v === seen[k]) ?? false;
    const still = rests && this.last === now;
    Object.assign(this, { seen, last: now });
    return { still, rests };
  }

  /** Everything the shaders ask for, by its name there. */
  describe(view) {
    const { camera, land, now } = view;
    // Below the grass there is no day: whoever watches brings a lamp.
    const sky = view.stack.on ? light(LAMP, 0, 0) : light(now.tick, view.season(), view.storm);
    const { x, y, far } = camera.now;
    return {
      ...sky,
      eye: camera.eye,
      far,
      distant: camera.distant,
      pixel: camera.pixel,
      near: view.spares / (camera.pixel * far), // pixels to a tile, by which everything chooses how many corners it has
      middle: [x, camera.level, y],
      span: Math.min(far * 0.4, 30),
      time: view.moves.time % 1000,
      quiet: view.lens ? 1 : 0,
      storm: view.storm,
      wind: view.fleet.wind,
      snows: snow(land.warmth[land.tile(x, y)], view.mean) > 0 ? 1 : 0,
      haze: view.stack.on ? DEPTHS : HAZE.map((c, k) => c * Math.min(1, 1.6 * Math.sqrt(sky.skyLight[k] + sky.sunLight[k] / 2))),
      size: [land.width, land.height],
      ring: view.ring(),
      interest: view.interest(),
      pit: view.opened,
      snowy: 0,
      ground: this.ground.colours,
      state: this.ground.state,
      claims: this.claims[0],
      rivals: this.claims[1],
      claiming: NEAR_BY + (1 - NEAR_BY) * clamp((camera.spans - FAR_OFF[0]) / (FAR_OFF[1] - FAR_OFF[0])),
      squares: this.squares,
      paths: this.paths,
      gridding: view.grid?.on && view.grid.picture ? 1 : 0,
      plague: this.plague,
      ailing: view.ailing ? 1 : 0,
      shade: this.shade,
    };
  }
}

/** By tile those who stand or go there or close by, three numbers for each: where, and how wide. Plants make way for them. */
function treads({ moves, now, camera, land, beasts = [] }) {
  const all = new Map();
  if (camera.distant) return all;
  const add = (x, y, r) => {
    const reach = r + 0.15;
    for (let v = Math.floor(y - reach); v <= y + reach; v++)
      for (let u = Math.floor(x - reach); u <= x + reach; u++) {
        const t = v * land.width + u;
        const list = all.get(t);
        if (list) list.push(x, y, r);
        else all.set(t, [x, y, r]);
      }
  };
  for (let i = 0; i < now.px.length; i++) {
    const body = moves.bodies[i];
    if (!body || now.energy[i] <= 0 || body.rides || !camera.sees(body.x, body.y)) continue;
    const [x, y] = moves.place(i);
    if (now.beds.has(land.tile(x, y)) || now.beds.has(land.tile(x + 0.3, y)) || now.beds.has(land.tile(x - 0.3, y)) || now.beds.has(land.tile(x, y + 0.3)) || now.beds.has(land.tile(x, y - 0.3))) add(x, y, 0.17 * (body.lies > 0.5 ? 1.6 : 1));
  }
  for (const body of beasts) {
    if (!body?.drawn) continue;
    for (const [x, y] of body.drawn) add(x, y, body.wide);
  }
  return all;
}

/** Whether a round piece of land can be seen in a view. Errs on the side of yes. */
function inSight(view, land) {
  const wide = Math.hypot(view[0], view[4], view[8]);
  const high = Math.hypot(view[1], view[5], view[9]);
  const parallel = view[11] === 0;
  return (x, y, reach) => {
    const [a, b, far] = project(view, x, land.at(x, y), y);
    if (!parallel && far <= reach) return far > -reach;
    return Math.abs(a) < 1 + (wide * reach * 1.5) / far && Math.abs(b) < 1 + (high * reach * 1.5) / far;
  };
}
