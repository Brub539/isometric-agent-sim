// The development map, over the island: the village in the middle of the sea and its branches around it. A tap on a branch
// opens its places, and a tap on one tells in a few words what it is, how far it has come and what it takes. Everything is
// looked at only: what people come to is up to them. Drawn by islets.js, in words by advances.js, counted by progress.js.

import { EVERY as ALL, here, hinders, reach, standing, table } from "./advances.js";
import { BRANCHES, PLACES, wayOf } from "./branches.js";
import { el } from "./dom.js";
import { aboutJobs, jobsOf } from "./jobs.js";
import { Islets, ground } from "./islets.js";
import { GROWN_TO, LEVELS, PLANNERS, STEPS_AT_MOST } from "./names.js";
import { BUILDINGS, isPerson } from "./pieces.js";
import { BEGUN, CLOSED, HAS, LATER, LOCKED, LOST, OPEN, SIZES, progress } from "./progress.js";
import { clamp, rgb } from "./theme.js";

const [WHITE, WHOLE] = [[1, 1, 1], 99];
const RANKS = 3; // of a specialist: beginner, their trade, master
const SIZE = "size"; // what is picked when it is the village itself
const TOP = 62; // pixels for what lies over the picture at its top
const UNDER = 96; // and at its bottom
const BELOW = 112; // and for what comes next, over all branches
const ACROSS = 2.95; // tiles from one place to the one beside it
const NARROW = 2.8; // and to what is not in the world yet
const ROW = 4.2; // from one place up to the next
const FIRST = 3.7; // and from where a branch starts to the first
const TIGHT = 42; // pixels to a tile below which names are written smaller
const LEAST = 26.5; // the fewest pixels to a tile
const SLIM = 375; // pixels of width below which a phone is a small one, as in style.css
const CLOSE = 27; // and in the overview, below which the dots make way
const TINY = 30; // and below which nobody is named under a place
const SMALLER = 0.64; // how large an island is that is not in the world yet
const NEAR = 54; // pixels around a tap within which a piece is meant
const SLIPS = 8; // pixels that a picture may be dragged beyond its edge
const BESIDE = 821; // pixels of width from which the card stands at the side, as in style.css
const CARD = 400; // and how wide it is there
const SMALL = 132; // pixels along the side of a small picture
const [STIFF, DAMP] = [150, 15]; // of what comes up out of the sea
const FACES = Math.PI / 4 - 0.25; // how people stand, so that one sees their faces
const CALM = matchMedia("(prefers-reduced-motion: reduce)").matches; // then nothing hops about
const BURST = 1.6; // seconds that something new shines
/** Where the homes of a village of each size stand on its island, and how large. */
const HOMES = [[-0.1, -0.1, 1.3], [-0.72, 0.1, 0.8], [0.25, -0.72, 0.8], [-0.66, -0.66, 0.8], [-0.3, 0.72, 0.7], [0.8, -0.28, 0.7]];
/** Trades that come with practice alone. For the others somebody has to be hired. */
const GROWN = new Set(["Farmer", "Hunter"]);

/** Rows whose name is said shorter under a place. */
const SHORT = { 11: "store", 17: "hall" };
const inShort = (k) => SHORT[k] ?? ALL[k].name.toLowerCase();
const LONG = 26; // letters in the line on what comes next from which on it has no room for a bar

export class Skills {
  /** `over`: the element over the picture. `card`: the panel under it. `act`: name(group), village(group), colour(group),
   * more(...calls), ask(...call), now(), locks(), why(group, saves), follow(row) and close(). `counted`: data/advances.json. */
  constructor({ over, card }, counted, act) {
    Object.assign(this, { over, card, counted, act, group: "all", groups: new Map(), branch: 0, picked: null, unfolded: new Set() });
    this.back = el("button", { class: "back", onclick: () => this.out() });
    this.who = el("div", { class: "chips", role: "group", "aria-label": "Whose" });
    this.names = el("div", { class: "names" });
    this.all = el("button", { class: "people", onclick: () => (Object.assign(this, { jobs: !this.jobs, picked: null }), this.show()) }, "People");
    this.next = el("button", { class: "coming", onclick: () => this.pick(this.how.next) });
    this.since = el("p", { class: "since", role: "status" });
    this.foot = el("div", { class: "foot" }, el("div", {}, this.since), this.next, this.all);
    over.replaceChildren(this.names, el("header", {}, this.back, this.who), this.foot);
    this.seen = new Map();
    this.forget();
  }

  forget() {
    Object.assign(this, { isles: new Map(), eye: null, drag: [0, 0], news: new Map(), key: "", labels: new Map(), wishes: [], pictures: new Map(), told: "" });
  }

  /** Call for every new island. */
  begin() {
    Object.assign(this, { group: "all", groups: new Map(), branch: 0, picked: null, seen: new Map(), last: new Map() });
    this.forget();
    this.chosen = false;
  }

  /** Shows the map anew, for this group where there is one. */
  open(group) {
    Object.assign(this, { branch: 0, picked: null, jobs: false });
    this.forget();
    // What was there when it was last open: whatever is new or gone since then is marked.
    this.seen = new Map([...(this.last ?? [])]);
    this.chosen = !!group && group >= 0;
    if (this.chosen) this.group = group;
    this.show();
  }

  /** Takes in how things stand. */
  async look() {
    if (!(await this.act.more(["advances"], ...(this.rows ? [] : [["advance_table"]])))) return;
    this.rows ??= table(this.act.ask("advance_table"));
    const numbers = this.act.ask("advances");
    if (!numbers) return;
    this.groups = standing(numbers, this.groups);
    if (this.group !== "all" && !this.groups.has(this.group)) Object.assign(this, { group: "all", chosen: false });
    // The largest village first, unless somebody asked for another.
    if (!this.chosen && this.groups.size) Object.assign(this, { group: [...this.groups.keys()][0], chosen: true });
    const marks = this.groups.get(this.group)?.marks;
    marks?.forEach((mark, k) => mark.fresh && this.news.set(k, BURST));
    this.last = new Map([...this.groups].map(([g, { marks }]) => [g, marks.map(({ now }) => now > 0)]));
    this.show();
  }

  /** What was won and lost since the map was last open: rows of buildings. */
  changes() {
    const [was, is] = [this.seen.get(this.group), this.groups.get(this.group)?.marks];
    const all = was && is ? ALL.map((_, k) => k).slice(0, BUILDINGS) : [];
    return { won: all.filter((k) => !was[k] && is[k].now > 0), gone: all.filter((k) => was[k] && !(is[k].now > 0)) };
  }

  /** How everything stands for whoever is looked at: see progress.js. */
  count() {
    const { rows, counted, group, act } = this;
    if (!rows) return null;
    // Somebody may ask for a group before its numbers have come: until then it is the average.
    const found = group !== "all" && this.groups.get(group);
    if (found) {
      const { marks, grown } = found;
      return progress({ rows, marks, grown, now: act.now(), group, village: act.village(group), counted: counted.rows, locks: act.locks?.() });
    }
    const all = ALL.map((_, k) => {
      const row = rows[k];
      if (!row) return { state: LATER, n: 0, says: "Not counted" };
      const { reached = 0, end = 0 } = counted.rows[k] ?? {};
      return { state: reached < 1 ? (row.made > 1 || !counted.rows[k] ? LATER : LOCKED) : end >= 50 ? HAS : OPEN, n: 0, share: 0, says: reached >= 1 ? `${Math.round(end)}%` : "0%" };
    });
    return { all, branches: BRANCHES.map(({ steps }) => ({ places: steps.map(({ on }) => on[0]).filter((k) => all[k].state !== LATER) })) };
  }

  /** What stands on the place of row k and who is there, and its ground. `half`: of its island. */
  place({ on: [k, ...others] }, half = 1) {
    const { all } = this.how;
    const { state } = all[k];
    const person = isPerson(k);
    const there = others.filter((n) => all[n].state !== LATER);
    const things = [{ k, x: there.length ? -0.16 * half : 0, y: there.length ? -0.16 * half : 0, width: (person ? 2.5 : there.length ? 1.85 : 2.05) * half }];
    there.forEach((n) => things.push({ k: n, x: 0.6 * half, y: 0.6 * half, width: 1.75 * half, apart: true }));
    return { k, state, things, half };
  }

  /** What is on the map: every island, and what stands on it. */
  plan() {
    const { wide, high, how } = this;
    const all = [];
    if (!this.branch) {
      this.room = [0, 0];
      this.below = wide < SLIM ? BELOW - 24 : BELOW; // there what changed is left out
      const room = high - TOP - UNDER - this.below;
      const scale = clamp(Math.min(wide / 12.3, room / 20), 20, 46);
      const across = clamp((wide / 2 - 2.15 * scale) / scale / 4.05, 0.9, 2.1);
      const up = clamp((room / 2 - 2.4 * scale) / scale / 8.05, 0.8, 1.15);
      BRANCHES.forEach(({ name, at, steps }, b) => {
        const { places } = how.branches[b];
        const half = b ? 1.48 : 2;
        const isle = { key: `b${b}`, b, u: at[0] * across, v: at[1] * up, half, lift: 0, name, after: b * 0.05 };
        const states = places.map((k) => how.all[k].state);
        const rank = (k) => how.all[k].state * 10 - how.branches[b].places.indexOf(k);
        const best = (places.length ? places : [steps[0].on[0]]).filter((k) => !isPerson(k)).sort((p, q) => rank(q) - rank(p)).slice(0, 4);
        const spots = best.length === 4 ? [[-0.5, -0.5, 0.95], [0.5, -0.5, 0.95], [-0.5, 0.42, 0.9], [0.42, 0.2, 0.8]] : best.length === 1 ? [[-0.16, -0.16, 1.5]] : best.length === 2 ? [[-0.42, -0.42, 1.05], [0.48, -0.48, 1.05]] : [[-0.44, -0.44, 1.05], [0.5, -0.42, 0.95], [-0.44, 0.5, 0.95]];
        const people = steps.flatMap(({ on }) => on).filter((k) => isPerson(k) && how.all[k].state !== LATER);
        const who = people.find((k) => how.all[k].state === HAS) ?? people[0];
        const size = b === 0 && how.size !== undefined;
        isle.things = size ? this.homes(how.size, half) : best.map((k, n) => ({ k, x: spots[n][0] * half, y: spots[n][1] * half, width: spots[n][2] * half }));
        if (who !== undefined) isle.things.push({ k: who, x: 0.58 * half, y: 0.58 * half, width: 1.5 * half, plain: true });
        isle.state = size || states.includes(HAS) ? HAS : states.includes(BEGUN) ? BEGUN : states.length ? Math.max(...states) : LATER;
        isle.next = how.next !== undefined && PLACES[how.next].b === b;
        all.push(isle);
      });
      const bridges = all.slice(1).map((isle) => ({ from: all[0], to: isle, lit: isle.state === HAS ? 1 : 0 }));
      return { all, bridges, eye: { u: 0, v: 0.1, scale } };
    }
    // A branch starts below, where it hangs on the village, and its places lead up from there.
    const b = this.branch - 1;
    const { name, steps } = BRANCHES[b];
    const spots = this.arrange(steps);
    const [widest, rows] = [Math.max(...spots.map(({ u }, s) => Math.abs(u) + spots[s].wide / 2)) * 2, Math.max(...spots.map(({ row }) => row)) + 1];
    const first = FIRST + (b ? 0 : 0.9); // the village itself is larger than the start of a branch
    const tall = first + (rows - 1) * ROW + (b ? 3.3 : 4.2);
    const scale = clamp(Math.min(wide / Math.max(widest + 0.15, 5), (high - TOP - UNDER) / tall), LEAST, 70);
    // A tree that is larger than the picture can be pulled about.
    this.room = [widest * scale + 30 - wide, tall * scale - (high - TOP - UNDER)].map((over) => Math.max(0, over / 2));
    const start = { key: `${this.branch}`, root: true, u: 0, v: 0, half: b ? 0.72 : 1.1, lift: 0, name, state: HAS, things: !b && how.size !== undefined ? this.homes(how.size, 1.1) : [], after: 0 };
    all.push(start);
    const { next } = how.branches[b];
    steps.forEach((step, s) => {
      const { u, row } = spots[s];
      const later = how.all[step.on[0]].state === LATER;
      all.push({ key: `${this.branch}.${s}`, u, v: first + row * ROW, lift: 0.12 + row * 0.14, name: ALL[step.on[0]].name, next: next === step.on[0], after: 0.06 + 0.09 * row + 0.04 * s, ...this.place(step, later ? SMALLER : 1) });
    });
    const bridges = steps.flatMap(({ on, after = [null] }, s) =>
      after.map((k) => {
        const { state, share = 0 } = how.all[on[0]];
        return { from: k === null ? start : all[1 + PLACES[k].s], to: all[1 + s], lit: state === HAS ? 1 : state === BEGUN || state === LOST ? share : 0, cut: state === CLOSED };
      }),
    );
    return { all, bridges, eye: { u: 0, v: (tall - 3.3) / 2 - (b ? 0 : 0.9), scale } };
  }

  /** Where each place of a branch is: those that lead on from one stand over it, side by side. */
  arrange(steps) {
    const spots = steps.map(({ on }) => ({ wide: this.how.all[on[0]].state === LATER ? NARROW : ACROSS }));
    const over = (k) => steps.map((_, s) => s).filter((s) => (steps[s].after?.[0] ?? null) === k);
    const room = (s) => Math.max(spots[s].wide, over(steps[s].on[0]).reduce((sum, n) => sum + room(n), 0));
    const lay = (all, from, row) => {
      for (const s of all) {
        const wide = room(s);
        Object.assign(spots[s], { u: from + wide / 2, row });
        const above = over(steps[s].on[0]);
        lay(above, from + (wide - above.reduce((sum, n) => sum + room(n), 0)) / 2, row + 1);
        from += wide;
      }
    };
    const roots = over(null);
    lay(roots, -roots.reduce((sum, s) => sum + room(s), 0) / 2, 0);
    // What needs two others stands between them.
    steps.forEach(({ after = [] }, s) => after.length > 1 && (spots[s].u = after.reduce((sum, k) => sum + spots[PLACES[k].s].u, 0) / after.length));
    return spots;
  }

  /** The homes of a village of this size. */
  homes = (size, half) => HOMES.slice(0, size + 1).map(([x, y, width]) => ({ k: 0, home: true, x: x * half * 0.95, y: y * half * 0.95, width: width * half }));

  /** Lays the map out for what is to be seen now, and writes what stands over it. */
  show() {
    if (!this.wide) return;
    this.how = this.count();
    if (!this.how) return;
    const { group, branch, picked, jobs, groups, wide, high, how } = this;
    const key = JSON.stringify([wide, high, group, branch, picked, jobs, [...groups].map(([g, { grown }]) => [g, grown]), how, typeof picked === "number" && groups.get(group)?.marks[picked], jobs && this.act.now().tick, [...this.seen.keys()]]);
    if (key === this.key) return;
    this.key = key;
    const { all, bridges, eye } = this.plan();
    const before = this.isles;
    // Where things are in the picture still holds until the next one is drawn.
    for (const isle of all) for (const thing of isle.things) thing.on = before.get(isle.key)?.things.find(({ k }) => k === thing.k)?.on;
    this.isles = new Map(all.map((isle) => [isle.key, Object.assign(isle, { up: before.get(isle.key)?.up ?? 0, speed: before.get(isle.key)?.speed ?? 0, after: before.has(isle.key) ? 0 : isle.after })]));
    Object.assign(this, { bridges, aim: eye });
    this.write();
  }

  write() {
    const { group, groups, branch, picked, how } = this;
    const chip = (g, name, colour) => el("button", { "aria-pressed": String(group === g), style: colour && `--group: ${colour}`, onclick: () => (Object.assign(this, { group: g, chosen: true, picked: picked === SIZE ? null : picked }), this.show()) }, name);
    const scrolled = this.who.scrollLeft;
    const names = [...groups.keys()].map((g) => this.act.name(g));
    this.who.replaceChildren(...[...groups.keys()].map((g, n) => chip(g, names.indexOf(names[n]) < n ? `${names[n]} ${names.slice(0, n + 1).filter((name) => name === names[n]).length}` : names[n], this.act.colour(g))), chip("all", "Average"));
    this.who.scrollLeft = scrolled;
    this.back.textContent = branch ? "‹ All" : "✕";
    this.back.setAttribute("aria-label", branch ? "Back to all branches" : "Close");
    const changes = this.changes();
    this.labels = new Map([...this.isles.values()].map((isle) => [isle.key, branch ? this.label(isle, changes) : this.heading(isle, changes)]));
    this.names.replaceChildren(...this.labels.values());
    for (const [how, below] of [["tight", TIGHT], ["tiny", TINY]]) this.names.classList.toggle(how, branch > 0 && this.aim.scale < below);
    const close = !branch && this.aim.scale < CLOSE;
    this.names.classList.toggle("close", close);
    const over = !branch && group !== "all" && picked === null;
    this.all.setAttribute("aria-pressed", String(!!this.jobs));
    this.foot.hidden = !over || !!this.jobs;
    if (over) {
      const said = (all, sign) => all.slice(0, 3).map((k) => `${sign} ${ALL[k].name}`).join(", ") + (all.length > 3 ? ` and ${all.length - 3} more` : "");
      const changed = changes.won.length + changes.gone.length > 0;
      this.since.replaceChildren(...(changed ? [el("b", {}, "Since last time"), changes.won.length > 0 && el("span", { class: "won" }, said(changes.won, "+")), changes.gone.length > 0 && el("span", { class: "gone" }, said(changes.gone, "−"))].filter(Boolean) : []));
      this.since.hidden = !changed || this.wide < SLIM;
      this.next.hidden = how.next === undefined || !!this.jobs;
      if (how.next !== undefined) this.next.replaceChildren(el("b", {}, this.coming(how.next)), el("span", {}, ALL[how.next].name), ...this.measure(how.all[how.next], ALL[how.next].name.length));
    }
    if (group === "all") this.jobs = false;
    this.card.hidden = picked === null && !this.jobs;
    if (!this.card.hidden) this.tell(this.jobs ? this.people() : picked === SIZE ? this.aboutSize() : this.about(picked));
  }

  /** Puts this on the card, unless it says so already: whoever reads is not to be disturbed while the island lives on. */
  tell(parts) {
    const words = JSON.stringify([this.picked, this.group, this.jobs, parts.map(({ textContent }) => textContent)]);
    if (words === this.told) return;
    const [same, { scrollTop }] = [this.spoke === this.picked, this.card];
    const open = same && this.card.querySelector("details")?.open;
    this.card.replaceChildren(...parts);
    Object.assign(this, { told: words, spoke: this.picked });
    if (same) this.card.scrollTop = scrollTop;
    const details = !this.jobs && this.card.querySelector("details");
    if (open && details) details.open = true;
  }

  /** How much there is of what it takes, as a bar and as a count. */
  measure({ amount, share }, beside = 0) {
    if (!amount) return [];
    const [have, of, what] = amount;
    const much = `${round(have)}/${round(of)} ${what}`;
    return [beside + much.length < LONG - 4 && el("i", { class: "bar", style: `--share: ${Math.round(100 * share)}%` }), el("span", { class: "much" }, much)].filter(Boolean);
  }

  /** The name of a branch over all of them: how many of its places the village has. */
  heading(isle, { won, gone }) {
    const { how, group } = this;
    const { places, has } = how.branches[isle.b];
    const mine = (all) => all.filter((k) => PLACES[k].b === isle.b).length;
    const size = isle.b === 0 && how.size !== undefined;
    const dots = size
      ? SIZES.map((_, k) => el("i", { class: k <= how.size ? "has" : "" }))
      : places.map((k) => el("i", { class: { [HAS]: "has", [BEGUN]: "begun", [LOST]: "lost" }[how.all[k].state] ?? "" }));
    return el(
      "button",
      { class: `name${isle.state === HAS ? "" : " dim"}${isle.next ? " next" : ""}`, onclick: () => this.into(isle.b + 1) },
      el("span", { class: "title" }, isle.name, group !== "all" && !size && el("small", {}, places.length ? `${has}/${places.length}` : "Later version"), mine(won) > 0 && el("em", { class: "won" }, `+${mine(won)}`), mine(gone) > 0 && el("em", { class: "gone" }, `−${mine(gone)}`)),
      size && el("small", {}, GROWN_TO[how.size]),
      group !== "all" && dots.length > 0 && el("span", { class: "dots", "aria-hidden": "true" }, ...dots),
      size && how.grows && el("small", {}, this.lacks()),
      size && how.slots && el("small", {}, `${how.slots[0]}/${how.slots[1]} upgrades`),
    );
  }

  /** What the village lacks for its next size: the first of it, in two words. */
  lacks() {
    const { short, grown, grows } = this.how;
    const [have, of, what] = short[0] ?? [grown, grows, "adults"];
    return of === 1 ? `Needs ${one(what)}` : `${have}/${of} ${what}`;
  }

  /** What stands under a place: its name, how it stands, and who works there. */
  label(isle, { won, gone }) {
    const { how, picked } = this;
    if (isle.root) {
      const size = isle.things.length > 0;
      return el("button", { class: "name root", "aria-pressed": String(picked === SIZE), onclick: () => (size ? this.pick(SIZE) : this.out()) }, el("span", { class: "title" }, isle.name), size && el("small", {}, GROWN_TO[how.size]), size && how.grows && el("small", {}, this.lacks()));
    }
    const { k, state, things } = isle;
    const kind = { [HAS]: "", [BEGUN]: " begun", [OPEN]: " open", [LOST]: " lost", [LOCKED]: " dim", [LATER]: " later", [CLOSED]: " dim" }[state];
    return el(
      "button",
      { class: `name${kind}${isle.next ? " next" : ""}`, "aria-pressed": String(picked !== null && PLACES[picked]?.step === PLACES[k].step), onclick: () => this.pick(k) },
      isle.next && el("em", {}, this.coming(k)),
      el("span", { class: "title" }, isle.name),
      el("small", {}, ...this.says(k, won.includes(k), gone.includes(k))),
      ...things.slice(1).map(({ k: n }) => el("small", { class: "who" }, ...this.working(n))),
    );
  }

  /** What is done about what comes next. */
  coming(k) {
    const { at, state } = this.how.all[k];
    return k === this.how.saving ? "Saving" : state === LOST ? (at ? "Rebuilding" : "Rebuild") : at ? "Building" : "Next";
  }

  /** How row k stands, in two or three words. */
  says(k, won, gone) {
    const { state, n, amount, missing, small, full, cost, along, unchosen, says, ranks } = this.how.all[k];
    const much = amount ? `${round(amount[0])}/${round(amount[1])} ${amount[2]}` : "";
    if (says !== undefined && (state !== LATER || !this.rows[k])) return [says];
    if (ranks) return ranks.level ? [["Beginner", "Skilled", "Master"][ranks.level - 1], this.stars({ ranks })] : ["Nobody yet"];
    if (state === HAS) return [el("b", { class: "tick" }, "✓"), won ? " New" : isPerson(k) ? ` ${plural(n)}` : ` Has ${n}`];
    if (state === LATER) return ["Later version"];
    if (state === CLOSED) return ["Closed"];
    if (state === LOST) return [el("b", { class: "cross" }, gone ? "Just lost" : "Lost"), much && ` ${much}`];
    return [k === this.how.saving && much ? much : missing?.length ? `Needs ${inShort(missing[0])}` : along !== undefined ? `With ${inShort(along)}` : small ? `From size ${small + 1}` : full ? "No place left" : cost === 0 ? "First one free" : unchosen && !much ? "Not chosen" : much || (state === BEGUN && "Under way") || (isPerson(k) ? "Nobody yet" : "Can begin")];
  }

  /** Who works there: their trade, and the rank of the best or how many they are. */
  working(k) {
    const { ranks, n, state, says } = this.how.all[k];
    if (says !== undefined) return [ALL[k].name, " ", says];
    if (ranks ? !ranks.level : state !== HAS) return [`No ${ALL[k].name.toLowerCase()}`];
    return ranks ? [`Best ${ALL[k].name.toLowerCase()}`, this.stars({ ranks, n })] : [`${ALL[k].name} ${n}`];
  }

  /** The rank of the best at a trade, as stars. */
  stars({ ranks, n }) {
    return ranks ? el("span", { class: "stars", "aria-label": `Rank ${ranks.level} of ${RANKS}` }, "★".repeat(ranks.level), el("i", {}, "★".repeat(RANKS - ranks.level))) : ` ${n}`;
  }

  /** Opens branch `b`, counted from 1. */
  into(b) {
    Object.assign(this, { branch: b, picked: null, jobs: false, drag: [0, 0] });
    this.show();
  }

  /** One step back: from a piece to its branch, from there to the village, and from there to the island. */
  out() {
    if (this.picked !== null || this.jobs) return this.pick(null);
    if (this.branch) return this.into(0);
    this.act.close();
  }

  pick(k) {
    this.jobs = false;
    this.picked = k === this.picked ? null : k;
    const branch = this.picked === SIZE ? 1 : this.picked !== null ? PLACES[k].b + 1 : this.branch;
    if (branch !== this.branch) Object.assign(this, { branch, drag: [0, 0] });
    this.show();
  }

  tap(x, y) {
    let [best, near] = [null, NEAR];
    for (const isle of this.isles.values())
      for (const { k, on } of isle.things) {
        if (!on) continue;
        const far = Math.hypot(on[0] - x, on[1] - y);
        if (far < near) [best, near] = [[isle, k], far];
      }
    if (!best) return this.picked !== null || this.jobs ? this.pick(null) : undefined;
    if (!this.branch) this.into(best[0].b + 1);
    else this.pick(best[0].root ? SIZE : best[1]);
  }

  pan([x0, y0], [x1, y1]) {
    const room = [0, 1].map((n) => Math.max(SLIPS, this.room?.[n] ?? 0));
    this.drag = [clamp(this.drag[0] + x1 - x0, -room[0], room[0]), clamp(this.drag[1] + y1 - y0, -room[1], room[1])];
  }

  /** Draws it for a picture of this size. `shade`: the shadows of the scene, which has nothing to draw meanwhile. */
  draw(gl, wide, high, dt, shade) {
    this.islets ??= new Islets(gl);
    if (this.wide !== wide || this.high !== high) {
      Object.assign(this, { wide, high });
      this.show();
    }
    const { islets, aim } = this;
    if (!aim) return;
    // The card covers the lower part: what was picked goes above it.
    const covered = this.card.hidden ? 0 : Math.min(this.card.offsetHeight + 8, high * 0.5);
    const chosen = covered ? [...this.isles.values()].find((isle) => this.branch && this.isPicked(isle)) : null;
    const middle = (TOP - UNDER - covered) / 2;
    const beside = wide >= BESIDE;
    const over = chosen && !beside ? chosen.v - aim.v : 0;
    const foot = this.branch ? 0 : this.below / 2;
    const shift = [beside && covered ? -CARD / 2 : 0, (beside ? (TOP - UNDER) / 2 : middle) - foot];
    const goal = { u: aim.u + (shift[0] - this.drag[0]) / aim.scale, v: aim.v + over + (this.drag[1] + shift[1]) / aim.scale, scale: aim.scale };
    this.eye ??= { ...goal, scale: goal.scale * 0.82 };
    const turn = 1 - Math.exp(-7 * dt);
    for (const k of ["u", "v", "scale"]) this.eye[k] += (goal[k] - this.eye[k]) * turn;
    const colour = (this.group === "all" ? [224, 150, 84] : rgb(this.act.colour(this.group))).map((c) => c / 255);
    for (const wish of this.wishes.splice(0, 3)) this.picture(gl, wish, colour, shade);
    islets.begin();
    for (const isle of this.isles.values()) this.rise(isle, dt, colour);
    for (const bridge of this.bridges ?? []) this.bridge(bridge);
    for (const [k, left] of this.news) left > dt ? this.news.set(k, left - dt) : this.news.delete(k);
    islets.draw(this.eye, wide, high, dt, shade);
    for (const isle of this.isles.values()) this.put(isle);
  }

  isPicked = ({ k, root }) => this.picked !== null && (this.picked === SIZE ? !!root : k !== undefined && PLACES[this.picked].step === PLACES[k].step);

  rise(isle, dt, colour) {
    const { islets } = this;
    if ((isle.after -= dt) > 0) return;
    const step = Math.min(dt, 0.04);
    isle.speed += ((1 - isle.up) * STIFF - isle.speed * DAMP) * step;
    isle.up += isle.speed * step;
    const [x, y] = ground(isle.u, isle.v);
    const high = isle.lift - 3.4 * (1 - isle.up);
    Object.assign(isle, { x, y, high });
    const { half, state } = isle;
    this.land([x, high, y], half, state, clamp(isle.up), this.branch && this.isPicked(isle) ? 0.25 : 0);
    if (isle.next) {
      islets.put("ring", [x, 0, y], half * clamp(isle.up), WHITE, 0, WHOLE, 0.3);
      const top = Math.max(...isle.things.map((thing) => thing.top ?? 0), high + 1);
      islets.put("arrow", [x, top + 0.45 + (CALM ? 0 : 0.14 * Math.sin(islets.time * 4)), y], this.branch ? 1.15 : 1.5, WHITE, Math.PI / 4, WHOLE, 0.25);
    }
    if (isle.root && !isle.things.length) islets.put("flag", [x, high, y], 1.1, colour, FACES, WHOLE);
    for (const thing of isle.things) this.stand(thing, [x, high, y], colour, thing.home ? { state: HAS } : undefined);
  }

  /** The ground of a place: grass where it is there, bare where it can be begun, and dark or in mist where not. */
  land([x, high, y], half, state, foam = 1, shines = 0) {
    const { islets } = this;
    islets.put("foam", [x, 0, y], half * foam, WHITE, 0, WHOLE);
    const bare = state === OPEN || state === BEGUN || state === LOST;
    islets.put(bare ? "earth" : "islet", [x, high, y], half, WHITE, 0, state === HAS || bare ? WHOLE : 0, shines);
    if (state === LATER) islets.put("mist", [x, high, y], half, WHITE, 0, WHOLE);
  }

  /** One piece on its island: a building as far as it stands, or somebody with a star for each rank. */
  stand(thing, [x, high, y], colour, one = this.how.all[thing.k]) {
    const { islets } = this;
    const { k, width, apart, home, plain } = thing;
    if (!islets.ready(k)) return;
    const { state, share = 0, ranks } = one;
    const fresh = (this.news.get(k) ?? 0) / BURST;
    const size = islets.size(k, width) * (1 + 0.35 * Math.sin(Math.PI * fresh) * fresh);
    const { tall, wide } = islets.piece(k);
    const person = isPerson(k);
    const at = [x + thing.x, high, y + thing.y];
    const there = ranks ? ranks.level > 0 : state === HAS;
    if (apart) {
      islets.put("spot", at, 0.36, WHITE, 0, there ? WHOLE : 0);
      at[1] += 0.06;
    }
    if (person && there && !CALM) at[1] += 0.045 * Math.abs(Math.sin(islets.time * 3.1 + k));
    thing.at = [at[0], high + (size * tall) / 2, at[2]];
    thing.top = high + size * tall;
    const across = Math.min(size * wide * 0.95, width * 0.42);
    if (!home && !person && state === LOST) return islets.put("ruin", at, width * 0.52, WHITE, 0, WHOLE);
    const fill = there ? WHOLE : !person && state === BEGUN ? Math.max(0.08, share) * tall : 0;
    islets.put(k, at, size, colour, person ? FACES + (CALM ? 0 : 0.12 * Math.sin(islets.time * 0.9 + k)) : 0, fill, clamp(fresh + (k === this.picked ? 0.12 : 0)));
    if (!home && !person && state === BEGUN) islets.put("poles", at, across, WHITE, 0, WHOLE);
    if (!home && !person && state === OPEN) islets.put("stakes", at, width * 0.4, WHITE, 0, WHOLE);
    if (!ranks || plain) return;
    for (let n = 0; n < RANKS; n++) {
      const aside = (n - (RANKS - 1) / 2) * 0.24;
      const won = n < ranks.level;
      islets.put("star", [at[0] + aside, high + size * tall + 0.2, at[2] - aside], won ? 1.2 : 0.95, WHITE, Math.PI / 4, won ? WHOLE : 0, won ? 0.3 : 0);
    }
    thing.top += 0.35;
  }

  /** Draws the small picture that was asked for, on the big canvas before that is drawn anew, and takes it over. */
  picture(gl, { canvas, k, one, homes }, colour, shade) {
    const { islets } = this;
    islets.begin();
    this.land([0, 0, 0], 1, homes || isPerson(k) ? (one?.ranks?.level === 0 || one?.state === LOCKED ? LOCKED : HAS) : one.state);
    if (homes) for (const thing of this.homes(homes.size, 1)) this.stand(thing, [0, 0, 0], colour, one);
    else this.stand({ k, x: 0, y: 0, width: isPerson(k) ? 2.7 : 2.2 }, [0, 0, 0], colour, one);
    islets.draw({ u: 0, v: 0.35, scale: SMALL / 3.3 }, SMALL, SMALL, 0, shade, [SMALL, SMALL]);
    canvas.getContext("2d").drawImage(gl.canvas, 0, gl.canvas.height - SMALL, SMALL, SMALL, 0, 0, SMALL, SMALL);
  }

  /** Planks from one island to the next, as far as both are up. They are laid as far as the next one has come. */
  bridge({ from, to, lit, cut }) {
    if (from.x === undefined || to.x === undefined || to.up < 0.6) return;
    const [dx, dy] = [to.x - from.x, to.y - from.y];
    const long = Math.hypot(dx, dy);
    const edge = ({ half }) => ((half * 1.02) / Math.max(Math.abs(dx), Math.abs(dy))) * long;
    const [a, b] = [edge(from), long - edge(to)];
    const n = Math.max(1, Math.round((b - a) / 0.24));
    for (let k = 0; k < n; k++) {
      if (cut && Math.abs(k + 0.5 - n / 2) < n / 4) continue;
      const s = (a + ((b - a) * (k + 0.5)) / n) / long;
      const sags = 0.16 * Math.sin((Math.PI * (k + 0.5)) / n);
      this.islets.put("plank", [from.x + dx * s, from.high + (to.high - from.high) * ((k + 0.5) / n) - sags - 0.04, from.y + dy * s], 1, WHITE, Math.atan2(dx, dy), (k + 0.5) / n < lit ? WHOLE : 0);
    }
  }

  /** Puts the name of an island under it, and notes where its pieces are for a tap. */
  put(isle) {
    const label = this.labels.get(isle.key);
    const { islets } = this;
    label.hidden = isle.x === undefined || isle.up < 0.5;
    if (label.hidden) return;
    for (const thing of isle.things) if (thing.at) thing.on = islets.on(thing.at);
    const [x, y] = islets.on([isle.x + isle.half, isle.high - 0.5 * isle.half, isle.y + isle.half]);
    // Near the edge it moves in, as far as its longest line needs, unless the picture can be pulled about.
    const room = Math.min(this.wide / 2, 4 + 9 + (isle.state === LATER ? 2.6 : this.aim.scale < TIGHT ? 3.1 : 3.5) * Math.max(...[...label.children].map((line) => line.textContent.length + (line.textContent.includes("★") ? 3 : 0))));
    const at = this.room?.[0] > 0 || Math.abs(x - this.wide / 2) > this.wide / 2 ? x : clamp(x, room, this.wide - room);
    label.style.transform = `translate(${at.toFixed(1)}px, ${y.toFixed(1)}px) translate(-50%, 0)`;
  }

  /** A step on the card: a small picture, and under it a few words. */
  rung(wish, words, { picked, next, done, press }) {
    const { k, one, homes } = wish;
    const key = [this.group, k, homes?.size, one.state, one.ranks?.level, Math.round(10 * (one.share ?? 0))].join();
    if (!this.pictures.has(key)) {
      const canvas = el("canvas", { width: SMALL, height: SMALL, "aria-hidden": "true" });
      this.pictures.set(key, canvas);
      this.wishes.push({ canvas, ...wish });
    }
    const canvas = this.pictures.get(key);
    return el("li", { class: next ? "next" : undefined }, el(press ? "button" : "span", { class: "rung", "aria-pressed": picked ? "true" : undefined, onclick: press }, canvas, el("span", {}, done ? `✓ ${words}` : words)));
  }

  /** What there is to say about row k: how far it has come, as pictures, and what comes next. */
  about(k) {
    const { all } = this.how;
    const { name, gives } = ALL[k];
    const { made, trade, level: from, planner } = this.rows[k] ?? { trade: 0 };
    const way = wayOf(k);
    const mark = this.groups.get(this.group)?.marks[k];
    const average = this.group === "all";
    const counted = this.counted.rows[k];
    const one = all[k];
    const { state, n, ranks } = one;
    const said = average ? `${Math.round(counted?.end ?? 0)} of 100 villages` : ranks ? plural(ranks.counts.reduce((a, b) => a + b, 0)) : { [HAS]: trade ? plural(n) : `Has ${n}`, [BEGUN]: "Being built", [OPEN]: trade ? "Nobody yet" : "Not begun", [LOCKED]: "Not yet", [LOST]: trade ? "Nobody now" : "Lost", [LATER]: "Later version", [CLOSED]: "Closed" }[state];
    const { step, b } = PLACES[k];
    const beside = step.on.filter((n) => n !== k);
    const there = (n) => all[n].state !== LATER || state === LATER;
    const over = trade ? [] : BRANCHES[b].steps.filter(({ after }) => after?.includes(k)).map(({ on }) => on[0]).filter((n) => all[n].state !== HAS && all[n].state !== LATER);
    const up = over.find((n) => n === this.how.branches[b].next) ?? over[0];
    const ladder = ranks ? this.ranks(k, ranks) : trade ? [] : this.path(k).map((n) => this.rung({ k: n, one: all[n] }, ALL[n].name, { picked: n === k, done: all[n].state === HAS, next: n === up || (n === k && state !== HAS), press: () => n !== k && this.pick(n) }));
    const of = state === HAS ? up : k;
    const more = [mark && here(mark, made, trade, name), from > 0 && name !== "House" && one.unchosen && "Waits until the planners choose it.", this.how.slots && way >= 0 && !trade && `An upgrade of level ${LEVELS[way]}.`, PLANNERS[planner] && `Looked after by: ${PLANNERS[planner].toLowerCase()}.`, ...(counted?.tries !== undefined && state !== LATER ? [`Of 100 villages: ${lower(reach(counted, trade && name !== "Master" && name !== "Helper"))}`, ...hinders(counted), ...(this.counted.why?.[name] ?? []).map((one) => (typeof one === "string" ? one : one.says))] : [])].filter(Boolean);
    const rows = [
      ranks && ranks.level < 2 && !GROWN.has(name) && ["Takes", [el("span", { class: "need" }, "Paid work")]],
      ranks && (ranks.level === 2 || (ranks.level === 1 && GROWN.has(name))) && [ranks.level === 1 ? "To skilled" : "To master", [el("i", { class: "bar", style: `--share: ${Math.round(100 * ranks.share)}%` }), el("b", {}, `${Math.round(100 * ranks.share)}%`)]],
      ranks && ranks.taught > 0 && ["Learning", [el("span", { class: "need" }, `${ranks.taught} beside a master`)]],
      k === this.how.planned && this.act.why && ["Chosen", [el("span", {}, this.act.why(this.group))]],
      k === this.how.saving && this.act.why && ["Wanted", [el("span", {}, this.act.why(this.group, true))]],
      !average && !trade && of !== undefined && state !== LATER && [of === k ? "Needs" : `${ALL[of].name} needs`, this.wants(of)],
      beside.some(there) && ["With", beside.filter(there).map((n) => this.need(ALL[n].name, all[n].state === HAS, n))],
    ].filter((row) => row && row[1].length);
    return [
      el("header", {}, el("h1", {}, name), el("b", { class: state === HAS ? "has" : state === LOST ? "lost" : "" }, said), el("button", { "aria-label": "Close", onclick: () => this.pick(null) }, "✕")),
      el("p", {}, gives),
      ladder.length > 0 && el("ol", { class: "ladder" }, ...ladder),
      rows.length > 0 && el("dl", {}, ...rows.flatMap(([what, chips]) => [el("dt", {}, what), el("dd", {}, ...chips)])),
      (more.length > 0 || !beside.every(there)) && el("details", {}, el("summary", {}, "More"), el("ul", {}, ...more.map((line) => el("li", {}, line))), ...beside.filter((n) => !there(n)).map((n) => this.need(ALL[n].name, false, n, "later version"))),
    ].filter(Boolean);
  }

  /** The three ranks of a trade, and how many have each. */
  ranks(k, { counts, level }) {
    const names = ["Beginner", "Skilled", "Master"];
    return names.map((words, n) => this.rung({ k, one: { state: counts[n] ? HAS : LOCKED, ranks: { level: counts[n] ? n + 1 : 0 } } }, `${words} ${counts[n]}`, { next: n === level }));
  }

  /** What stands below and above row k on its branch, the lowest first. */
  path(k) {
    const { steps } = BRANCHES[PLACES[k].b];
    const below = [];
    for (let at = PLACES[k].step.after?.[0]; at !== undefined; at = PLACES[at].step.after?.[0]) below.unshift(at);
    return [...below, k, ...steps.filter(({ after }) => after?.includes(k)).map(({ on }) => on[0])].slice(-4);
  }

  /** What there is to say about the stage of the village, and what it lacks for the next. */
  aboutSize() {
    const { size, grows: next, grown, lacks, limits, slots, points } = this.how;
    const chips = (all) => all.map((words) => el("span", { class: "need" }, words));
    const rows = [
      next !== undefined && [GROWN_TO[size + 1], [el("i", { class: "bar", style: `--share: ${Math.round(Math.min(100, (100 * grown) / next))}%` }), el("b", {}, `${grown}/${next} adults`)]],
      lacks.length > 0 && ["Needs", chips(lacks)],
      limits.length > 0 && ["Has", chips(limits)],
      slots && ["Upgrades", [el("b", {}, `${slots[0]} of ${slots[1]}`), slots[1] < STEPS_AT_MOST.at(-1) && el("span", {}, "more with new rooms")].filter(Boolean)],
      points !== undefined && ["Points", [el("b", {}, String(points))]],
    ].filter(Boolean);
    return [
      el("header", {}, el("h1", {}, GROWN_TO[size]), el("b", {}, `${grown} ${grown === 1 ? "adult" : "adults"}`), el("button", { "aria-label": "Close", onclick: () => this.pick(null) }, "✕")),
      el("ol", { class: "ladder sizes" }, ...GROWN_TO.map((_, k) => this.rung({ homes: { size: k }, one: { state: k <= size ? HAS : LOCKED } }, GROWN_TO[k], { picked: k === size, next: k === size + 1 }))),
      el("dl", {}, ...rows.flatMap(([what, chips]) => [el("dt", {}, what), el("dd", {}, ...chips)])),
    ];
  }

  need(words, done, n, later) {
    return el(n === undefined ? "span" : "button", { class: `need${done ? " done" : ""}`, onclick: n === undefined ? undefined : () => this.pick(n) }, done ? `✓ ${words}` : words, later && el("small", {}, later));
  }

  /** What row k needs: what has to be there before, and how much of what goes into it is there. */
  wants(k) {
    const one = this.how.all[k];
    const needs = new Set([...(this.rows[k]?.needs ?? []), ...(one.missing ?? [])]);
    return [...[...needs].map((n) => this.need(ALL[n].name, this.how.all[n].state === HAS, n)), ...(one.amount ? this.measure(one) : [])];
  }

  people() {
    const now = this.act.now();
    return aboutJobs(now, jobsOf(now, this.group, this.act.village(this.group)), this.unfolded, this.act.follow);
  }
}

const one = (what) => `${what[0] === "u" ? "an" : "a"} ${what.replace(/s$/, "")}`;
const plural = (n) => `${n} ${n === 1 ? "person" : "people"}`;
const lower = (text) => text[0].toLowerCase() + text.slice(1);
/** A count without a long tail: "3", "2.5". Down, so that nothing looks finished that isn't. */
const round = (n) => Math.floor(n * 2 + 1e-6) / 2;
