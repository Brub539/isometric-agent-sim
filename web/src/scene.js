// The island as it is drawn: everything on it, first as the sun sees it, for the shadows, and then as
// the eye does.

import { Animals } from "./animals.js";
import { Dung } from "./dung.js";
import { Buildings } from "./buildings.js";
import { Fires } from "./fires.js";
import { Food } from "./food.js";
import { Picture, Shade } from "./gl.js";
import { BLOCK } from "./groups.js";
import { Ground } from "./ground.js";
import { Homes } from "./homes.js";
import { Ladders } from "./ladders.js";
import { snow } from "./land.js";
import { light, sunView } from "./light.js";
import { Mines } from "./mines.js";
import { Pillars } from "./pillars.js";
import { Posts } from "./posts.js";
import { People } from "./people.js";
import { Pins } from "./pins.js";
import { Plants } from "./plants.js";
import { Plots } from "./plots.js";
import { Rain } from "./rain.js";
import { Terrain } from "./terrain.js";
import { Trees } from "./trees.js";
import { Traces } from "./traces.js";
import { Weapons } from "./weapons.js";
import { Works } from "./works.js";
import { Water } from "./water.js";
import { project } from "./matrix.js";
import { clamp } from "./theme.js";

const SHADE = 2048; // pixels along the side of the picture that the sun takes
const HAZE = [0.36, 0.6, 0.68]; // over the sea, far off
const AHEAD = 0.62; // of the distance to the eye: how far around its middle shadows are drawn
const FAR_OFF = [14, 40]; // tiles across the screen between which it comes to show fully who holds which land
const NEAR_BY = 0.5; // and how much of it shows from close by
const CALM = 0.3; // seconds at least between two times that changed ground and turned waters are laid anew
const SMALL = 0.8; // of full resolution: below it shadows are drawn anew every other frame

export class Scene {
  constructor(gl) {
    Object.assign(this, { gl, canvas: gl.canvas, frame: 0 });
    this.shade = new Shade(gl, 3, SHADE);
    this.terrain = new Terrain(gl);
    this.water = new Water(gl);
    this.fires = new Fires(gl);
    this.rain = new Rain(gl);
    this.solids = [Homes, Works, Plots, Food, Trees, People, Animals, Plants, Weapons, Dung, Mines, Pillars, Posts, Ladders, Pins, Buildings].map((Kind) => new Kind(gl));
    this.traces = new Traces(gl);
    this.solids.push(this.fires, this.traces);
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
    this.terrain.begin(land);
    this.water.begin(land);
    land.changed.clear();
    this.calm = CALM;
    this.built = this.seen = undefined;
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
    if (this.built !== view.built || this.moved !== view.land.moved) {
      Object.assign(this, { built: view.built, moved: view.land.moved });
      this.ground.stale();
    }
    this.calm += dt;
    const { changed } = view.land;
    if (changed.size && this.calm > CALM) {
      for (const drawn of [this.terrain, this.water]) drawn.renew(changed);
      changed.clear();
      this.calm = 0;
    }
    this.ground.look(view.now, view.mean);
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
    const still = this.still(view);
    this.solids.forEach((kind) => kind.gather(view, dt, still));
    const scene = this.describe(view);
    const everything = () => {
      this.terrain.draw(scene, inSight(scene.view, view.land));
      this.solids.forEach((kind) => kind.draw(scene));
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
    this.water.draw(scene, inSight(scene.view, view.land));
    this.traces.veil(scene);
    this.fires.shine(scene);
    this.rain.draw(scene);
  }

  /** Whether the last picture was of the same tick from the same place. What neither moves nor passes from one
   * look into another then stays on the graphics chip as it is. */
  still({ now, camera }) {
    const { view, wide, high } = camera;
    const seen = [now, wide, high, ...view];
    const same = this.seen?.every((v, k) => v === seen[k]) ?? false;
    this.seen = seen;
    return same;
  }

  /** Everything the shaders ask for, by its name there. */
  describe(view) {
    const { camera, land, now } = view;
    const sky = light(now.tick, view.season(), view.storm);
    const { x, y, far } = camera.now;
    return {
      ...sky,
      eye: camera.eye,
      far,
      distant: camera.distant,
      pixel: camera.pixel,
      middle: [x, camera.level, y],
      span: Math.min(far * 0.4, 30),
      time: view.moves.time % 1000,
      storm: view.storm,
      snows: snow(land.warmth[land.tile(x, y)], view.mean) > 0 ? 1 : 0,
      haze: HAZE.map((c, k) => c * Math.min(1, 1.6 * Math.sqrt(sky.skyLight[k] + sky.sunLight[k] / 2))),
      size: [land.width, land.height],
      ring: view.ring(),
      interest: view.interest(),
      snowy: 0,
      ground: this.ground.colours,
      state: this.ground.state,
      claims: this.claims[0],
      rivals: this.claims[1],
      claiming: NEAR_BY + (1 - NEAR_BY) * clamp((camera.spans - FAR_OFF[0]) / (FAR_OFF[1] - FAR_OFF[0])),
      squares: this.squares,
      gridding: view.grid?.on && view.grid.picture ? 1 : 0,
      shade: this.shade,
    };
  }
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
