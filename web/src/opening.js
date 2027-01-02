// The first thing one sees: the same island twice. Above as it is where nobody ever learned, a picture that is taken
// when the page opens, and below, alive, where people know what they learned. The line between them can be drawn.

/** Where the village stands on the island that is kept, how many tiles the width and the height should at least show, and
 * how high on the screen it stands above the line and below it. */
const PLACE = { x: 41, y: 24, span: [11, 17], turn: Math.PI / 4, tilt: 0.62 };
const [ABOVE, BELOW] = [0.34, 0.68];
const [LEAST, MOST, FIRST] = [0.16, 0.7, 0.44]; // of the height: where the line may be
const SETTLES = [14, 0.06]; // pictures until everything has come to rest, and seconds between two
const GOES = 450; // milliseconds in which it slides away

export class Opening {
  /** `goes(where)`: one has seen enough, and wants to go to "learning" or to look around. */
  constructor(box, { goes }) {
    Object.assign(this, { box, goes, on: false });
    const part = (name) => box.querySelector(name);
    [this.before, this.line, this.title] = ["#before", "#line", "h1"].map(part);
    this.still = this.before.firstElementChild;
    part("#how").onclick = () => this.leave("learning");
    part("#around").onclick = () => this.leave(null);
    this.line.onpointerdown = (e) => {
      this.line.setPointerCapture(e.pointerId);
      this.held = true;
    };
    this.line.onpointermove = (e) => this.held && this.cut(e.clientY / box.clientHeight);
    this.line.onpointerup = this.line.onpointercancel = () => (this.held = false);
    this.line.onkeydown = (e) => {
      const by = { ArrowUp: -0.04, ArrowDown: 0.04 }[e.key];
      if (by) (e.preventDefault(), this.cut(this.at + by));
    };
    this.cut(FIRST);
  }

  /** Draws the line at a share of the height. */
  cut(at) {
    this.at = Math.min(MOST, Math.max(LEAST, at));
    this.box.style.setProperty("--cut", `${(100 * this.at).toFixed(2)}%`);
    this.line.setAttribute("aria-valuenow", String(Math.round(100 * this.at)));
  }

  /** The eye goes to the village, so that it shows at a share of the height. */
  face(camera, [wide, high], at) {
    Object.assign(camera, { wide, high });
    const { span, ...there } = PLACE;
    camera.leap({ ...there, far: camera.span(Math.min(wide, high) * Math.max(span[0] / wide, span[1] / high)) });
    const [x, y] = camera.under(wide / 2, at * high);
    camera.leap({ x: 2 * there.x - x, y: 2 * there.y - y });
    camera.farthest = Math.max(camera.farthest ?? 0, camera.goal.far * 4);
  }

  /** Takes the picture of the island that the page looks at by now: of the one where nobody learned. */
  take(view, scene) {
    const { canvas } = scene;
    const size = [canvas.clientWidth, canvas.clientHeight];
    scene.fit(1);
    this.face(view.camera, size, ABOVE);
    for (let k = 0; k < SETTLES[0]; k++) {
      view.step(1, SETTLES[1]);
      view.camera.step(...size, SETTLES[1]);
      scene.draw(view, SETTLES[1]);
    }
    [this.still.width, this.still.height] = [canvas.width, canvas.height];
    this.still.getContext("2d").drawImage(canvas, 0, 0);
  }

  /** From here on the living island shows below the line. `about`: see keep.mjs. */
  begin(view, { canvas }, { landed, left }, day) {
    this.face(view.camera, [canvas.clientWidth, canvas.clientHeight], BELOW);
    this.title.textContent = `Same island twice. ${landed} people landed on each.`;
    this.say("never", left ? `${left} left on day ${day}` : `All dead by day ${day}`);
    this.on = true;
    this.box.classList.add("ready");
  }

  say(id, text) {
    const at = this.box.querySelector(`#${id}`).lastElementChild;
    if (at.textContent !== text) at.textContent = text;
  }

  /** How many live, and how many of them are children. */
  tell(alive, children) {
    if (this.on) this.say("learnt", `${alive} alive, with ${children} children`);
  }

  leave(where) {
    if (!this.on) return;
    this.on = false;
    this.box.classList.add("gone");
    document.body.classList.remove("opening");
    setTimeout(() => this.box.remove(), GOES);
    this.goes(where, PLACE);
  }
}

