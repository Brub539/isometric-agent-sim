// What you have seen: a card for every trade and for every big moment. Whoever is tapped shows the trade they have, and where
// something happened for the first time one has to go. It is kept in this browser, and the island knows nothing of it.

import { ALL } from "./advances.js";
import { el } from "./dom.js";
import { ADULT, TRADES } from "./names.js";
import { CLAN_SIGNS, clanSign } from "./signs.js";

const KEEP = "isosim seen"; // under which it is kept in this browser
const SIDE = 168; // pixels along the side of a picture
const CLOSE = 2.5; // tiles across it
const PAINT = [0.91, 0.51, 0.23]; // of everybody and everything on the pictures, since it is no village's
const WHITE = [1, 1, 1];
const WHOLE = 99; // all of it in colour
const FACES = 0.5; // how far somebody turns from the corner they stand in
const AT_ONCE = 2; // pictures that are made for each picture of the island

const large = (word) => word.replace(/^./, (c) => c.toUpperCase());
const row = (name) => ALL.findIndex((one) => one.name === name);

/** The big moments of moments.js: what each is called before one knows more, and what stands on its card. */
const FIRSTS = {
  FirstHut: ["First hut", "Hut"],
  FirstHouse: ["First house", "House"],
  Store: ["New village", "Village store"],
  MovedOn: ["A village grows", "Village hall"],
  FirstBirth: ["First child", "Helper"],
  FirstCrop: ["First harvest", "Field"],
  FirstBoat: ["First boat", "Boat"],
  FirstCatch: ["Catch at sea", "Fisher"],
  FirstIceFish: ["Ice fishing", "Barrel"],
  FirstIron: ["First iron", "Smithy"],
  FirstWall: ["First wall", "Wall"],
  FirstHerd: ["Tamed animal", "Herder"],
  FirstPen: ["First pen", "Pen"],
  FirstPlowed: ["Plowed field", "Ox and plow"],
  FirstLearnt: ["Trade passed on", "Master"],
  FirstPay: ["Paid work", "Steward"],
  PlanWorks: ["A plan works", "Planner"],
  Ground: ["Graveyard", "Burial ground"],
  FirstSaved: ["Saved from fire", "Signal fire"],
};

/**
 * The shelves. `all`: what belongs there, each with its `key`, its `name` and its picture: row `k` of the table, or a sign.
 * `here(act)`: by key, where it can be seen on this island now: [how many, or null, and what a tap on it does].
 * Another kind of thing, like the wonders of nature or what people found out, is one more shelf.
 */
const SHELVES = {
  trades: {
    of: (n, all) => `${n} of ${all} trades`,
    all: () => TRADES.map((trade) => ({ key: trade, name: large(trade), k: row(large(trade)) })),
    here: ({ now, near, follow }, seen) => by(now(), (now, i) => (now.age[i] >= ADULT ? TRADES[now.trade?.[i]] : undefined), (trade, all) => (seen.has(trade) ? follow(all[0]) : near(all[0], `A ${trade} is close by. Tap them.`))),
  },
  clans: {
    of: (n, all) => `${n} of ${all} clans`,
    all: ({ now }) => (now().clan?.some((clan) => clan > 0) ? CLAN_SIGNS.map(({ name }, clan) => ({ key: name, name, sign: (colour) => clanSign(clan, colour, 46) })) : []),
    here: ({ now, near, follow }, seen) => by(now(), (now, i) => CLAN_SIGNS[now.clan?.[i]]?.name, (clan, all) => (seen.has(clan) ? follow(all[0]) : near(all[0], "One of them is close by. Tap them."))),
  },
  firsts: {
    of: (n, all) => `${n} of ${all} big moments`,
    all: () => Object.entries(FIRSTS).map(([key, [name, piece]]) => ({ key, name, k: row(piece) })),
    here: ({ lines, tell }) => new Map(lines().filter(({ name }) => FIRSTS[name]).reverse().map((line) => [line.name, [null, () => tell(line)]])),
  },
};

/** Everybody alive by what `what` says of them: how many there are, and what a tap does. */
function by(now, what, press) {
  const all = new Map();
  for (let i = 0; i < now.energy.length; i++) {
    const key = now.energy[i] > 0 ? what(now, i) : undefined;
    if (key !== undefined) all.set(key, [...(all.get(key) ?? []), i]);
  }
  return new Map([...all].map(([key, them]) => [key, [them.length, () => press(key, them)]]));
}

export class Seen {
  /**
   * `box`: the sheet, and `badge`: where it says that something is new. `act`: now(), lines() of the story, tell(line),
   * follow(row) and near(row, words).
   */
  /** Whether there is anything to look at yet. */
  get any() {
    return Object.values(this.kept).some((keys) => keys.size);
  }

  constructor({ box, badge }, act) {
    Object.assign(this, { box, badge, act, pictures: new Map(), wishes: [], kept: this.read() });
  }

  read() {
    try {
      const all = JSON.parse(localStorage.getItem(KEEP)) ?? {};
      return Object.fromEntries(Object.keys(SHELVES).map((shelf) => [shelf, new Set(Array.isArray(all[shelf]) ? all[shelf] : [])]));
    } catch {
      return Object.fromEntries(Object.keys(SHELVES).map((shelf) => [shelf, new Set()]));
    }
  }

  /** Notes something, and says so if it is new. */
  add(shelf, key) {
    const { kept } = this;
    if (key === undefined || kept[shelf].has(key)) return false;
    const all = SHELVES[shelf].all(this.act);
    const one = all.find((each) => each.key === key);
    if (!one) return false;
    kept[shelf].add(key);
    try {
      localStorage.setItem(KEEP, JSON.stringify(Object.fromEntries(Object.entries(kept).map(([name, keys]) => [name, [...keys]]))));
    } catch {
      // Then it lasts for as long as the page is open.
    }
    return `New: ${one.name}. ${this.count(shelf, all)}`;
  }

  count(shelf, all = SHELVES[shelf].all(this.act)) {
    return SHELVES[shelf].of(all.filter(({ key }) => this.kept[shelf].has(key)).length, all.length);
  }

  /** Somebody is looked at: their trade and their clan are seen with them. */
  meet(now, i) {
    const uid = i >= 0 ? now.uid[i] : -1;
    if (this.met !== uid) this.badge.hidden = true;
    this.met = uid;
    if (i < 0) return;
    const says = [now.clan?.some((clan) => clan > 0) && this.add("clans", CLAN_SIGNS[now.clan[i]]?.name), now.age[i] >= ADULT && this.add("trades", TRADES[now.trade?.[i]])].filter(Boolean);
    if (!says.length) return;
    this.badge.textContent = says.at(-1);
    this.badge.hidden = false;
  }

  /** Lays the cards out, where something has changed. */
  show() {
    const shelves = Object.entries(SHELVES).map(([shelf, { all, here }]) => ({ shelf, all: all(this.act), here: here(this.act, this.kept[shelf]) })).filter(({ all }) => all.length);
    const key = shelves.map(({ shelf, all, here }) => all.map(({ key }) => `${this.kept[shelf].has(key)}${here.get(key)?.[0]}`)).join();
    if (this.shown === key) return;
    this.shown = key;
    this.box.replaceChildren(
      ...shelves.flatMap(({ shelf, all, here }) => {
        const share = el("i");
        share.style.width = `${(100 * all.filter(({ key }) => this.kept[shelf].has(key)).length) / all.length}%`;
        return [el("h2", {}, this.count(shelf, all)), el("div", { class: "share" }, share), el("div", { class: "cards" }, ...all.map((one) => this.card(one, this.kept[shelf].has(one.key), here.get(one.key))))];
      }),
    );
  }

  card(one, seen, here) {
    const [many, press] = here ?? [];
    const about = seen ? (many ? `${many} here` : many === null ? "Look again" : "None here now") : many ? `${many} here` : many === null ? "Go and see" : "Not here yet";
    return el("button", { class: seen ? "seen" : "", disabled: here ? undefined : "", onclick: press, "aria-label": `${one.name}: ${seen ? "seen" : "not seen yet"}, ${about}` }, this.picture(one, seen), el("b", {}, one.name), el("small", {}, about));
  }

  /** What has not been seen stands there as a dark shape. */
  picture({ key, k, sign }, seen) {
    if (sign) {
      const box = el("i", { class: "banner" });
      box.innerHTML = sign(seen ? "#e8823a" : "#c9b184");
      return box;
    }
    const name = `${key} ${seen}`;
    if (!this.pictures.has(name)) {
      const canvas = el("canvas", { width: SIDE, height: SIDE, "aria-hidden": "true" });
      this.pictures.set(name, canvas);
      this.wishes.push({ canvas, k, seen });
    }
    return this.pictures.get(name);
  }

  /** Makes some of the pictures that wait, on the canvas of the island before that is drawn. True if there were any. */
  draw(islets, shade) {
    const { canvas: big } = islets.gl;
    const now = this.wishes.splice(0, AT_ONCE);
    for (const { canvas, k, seen } of now) {
      islets.begin();
      islets.put("islet", [0, 0, 0], 1, WHITE, 0, seen ? WHOLE : 0);
      const { tall, wide } = islets.piece(k);
      const size = Math.min(1.5 / tall, 0.92 / wide);
      islets.put(k, [0, 0, 0], size, PAINT, FACES, seen ? WHOLE : 0);
      islets.draw({ u: 0, v: 0.42, scale: SIDE / CLOSE }, SIDE, SIDE, 0, shade, [SIDE, SIDE]);
      canvas.getContext("2d").drawImage(big, 0, big.height - SIDE, SIDE, SIDE, 0, 0, SIDE, SIDE);
    }
    return now.length > 0;
  }
}
