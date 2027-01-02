// The Day view and the Family view: the island in the colours of one question (lens.js), and the numbers to it in the
// sheet. Every number is a button that leads to the next one of those it counts.

import { el, ready } from "./dom.js";
import { PARTS } from "./hours.js";
import { AT, DAY_VIEW, FAMILY_VIEW, at, households, isChild, isHungry, takes } from "./lens.js";
import { DAY, TRADES } from "./names.js";
import { houseOf } from "./owners.js";
import { tradeSign } from "./signs.js";
import { stature } from "./moves.js";

const NEAR = 7; // tiles across the screen around somebody one is led to
const SHOWS = 34; // tiles across the screen from which on signs would only hide the island
const TRADES_SHOWN = 5; // at first, in the Day view: as many as fit without a scroll
const ARROWS = 5; // from homes to those who took food there: more would only cross each other
const [INK, CREAM, RED, TAKEN] = ["#2b2620", "#fbf4e3", "#c62a20", "#2b1b26"];
const FONT = "Inter, system-ui, sans-serif";

const pressed = (text, go, ...inside) => el("button", { onclick: go, disabled: text === "0" ? "" : undefined }, ...inside);
const count = (text, name, mark, go) => pressed(text, go, el("b", {}, mark, text), el("span", {}, name));
const row = (text, name, mark, go) => pressed(text, go, mark, el("span", {}, name), el("b", {}, text));
const dot = (colour, kind = "dot") => el("i", { class: kind, style: `--group: ${colour}` });

export class Views {
  /** `marks`: a canvas over the island. `act`: now(), view(), hours() and fly(place, whom). */
  constructor({ day, family, marks }, act) {
    Object.assign(this, { day, family, marks, act, on: null, met: new Map() });
  }

  /** "day", "family" or null. */
  open(name) {
    this.on = { day: DAY_VIEW, family: FAMILY_VIEW }[name] ? name : null;
    this.act.view().through({ day: DAY_VIEW, family: FAMILY_VIEW }[name] ?? null);
    this.marks.hidden = name !== "family";
    this.said = this.met.last = null;
  }

  /** The headline of what is open, with all that stands below it written anew. */
  tell() {
    const now = this.act.now();
    if (this.on === "day") return this.tellDay(now);
    return this.on === "family" ? this.tellFamily(now) : "";
  }

  /** Leads to one after the other out of a list of people or homes. */
  next(key, all) {
    this.met.last = key;
    if (!all.length) return;
    const k = ((this.met.get(key) ?? -1) + 1) % all.length;
    this.met.set(key, k);
    const { land, moves } = this.act.view();
    const one = all[k];
    const [x, y] = one.t !== undefined ? land.place(one.t) : moves.bodies[one] ? moves.place(one) : [this.act.now().px[one], this.act.now().py[one]];
    this.act.fly(x, y, NEAR);
  }

  tellDay(now) {
    const grown = AT.map(() => []);
    const children = [];
    const trades = new Map();
    for (let i = 0; i < now.energy.length; i++) {
      if (now.energy[i] <= 0) continue;
      const is = at(now, i);
      if (is < 0) {
        children.push(i);
        continue;
      }
      grown[is].push(i);
      const trade = now.trade?.[i] ?? -1;
      if (!trades.has(trade)) trades.set(trade, []);
      trades.get(trade).push(i);
    }
    const all = grown.flat().length;
    const ranked = [...trades].filter(([trade]) => trade >= 0).sort(([, a], [, b]) => b.length - a.length);
    const rows = this.all ? ranked : ranked.slice(0, TRADES_SHOWN);
    const kept = [grown, children, rows.map(([trade, who]) => [trade, who.length]), Math.floor((now.tick % DAY) / 4)];
    const key = JSON.stringify([grown.map((l) => l.length), children.length, kept[2], kept[3]]);
    this.lists = { grown, children, trades };
    if (key === this.said) return `${grown[0].length} of ${all} grown-ups are at work`;
    this.said = key;
    const counts = el("div", { class: "counts" }, ...AT.map(({ name, colour }, k) => count(String(grown[k].length), name, dot(colour), () => this.next(name, this.lists.grown[k]))), count(String(children.length), "Children", dot("#c9a877", "ring"), () => this.next("children", this.lists.children)));
    const strips = rows.map(([trade, who]) => {
      const sign = el("i", { class: "sign" });
      sign.innerHTML = tradeSign(TRADES[trade], 20);
      const strip = el("canvas", { "aria-hidden": "true" });
      const button = el("button", { onclick: () => this.next(`trade ${trade}`, this.lists.trades.get(trade) ?? []) }, sign, el("span", {}, TRADES[trade].replace(/^./, (c) => c.toUpperCase()), el("small", {}, String(who.length))), strip);
      return { button, strip, trade };
    });
    const time = (now.tick % DAY) / DAY;
    const hours = el("p", { class: "hours", "aria-hidden": "true" }, ...["6:00", "12:00", "18:00", "0:00"].map((text, k) => el("span", { style: `left: ${25 * k}%` }, text)), el("b", { style: `left: ${(100 * time).toFixed(1)}%` }, "Now"));
    this.day.replaceChildren(counts, hours, el("div", { class: "strips" }, ...strips.map(({ button }) => button)), ranked.length > TRADES_SHOWN && el("button", { class: "wide", onclick: () => this.more() }, this.all ? "Show fewer" : `All ${ranked.length} trades`) || "");
    for (const { strip, trade } of strips) this.strip(strip, trade, time);
    return `${grown[0].length} of ${all} grown-ups are at work`;
  }

  /** All trades, or only the largest again. */
  more() {
    this.all = !this.all;
    this.said = null;
    this.tell();
  }

  /** What people of one trade did, hour by hour, from six in the morning on, and a line where it is now. */
  strip(canvas, trade, now) {
    const [g, w, h] = ready(canvas);
    const hours = this.act.hours();
    const wide = w / PARTS;
    for (let part = 0; part < PARTS; part++) {
      const shares = hours.shares(trade, part);
      let y = h;
      AT.forEach(({ colour }, k) => {
        if (!shares) return;
        const high = shares[k] * h;
        g.fillStyle = colour;
        g.fillRect(part * wide, y - high, wide + 0.4, high + 0.3);
        y -= high;
      });
    }
    g.fillStyle = INK;
    g.fillRect(Math.min(w - 2, now * w - 1), 0, 2, h);
  }

  tellFamily(now) {
    const homes = [...(now.families ?? households(now)).values()].filter((one) => one.children.length);
    const all = [...now.energy.keys()];
    const children = all.filter((i) => isChild(now, i));
    const lists = {
      homes,
      bare: homes.filter((one) => one.left.name === "Nothing"),
      fed: children.filter((i) => !isHungry(now, i)),
      hungry: children.filter((i) => isHungry(now, i)),
      took: all.filter((i) => takes(now, i)),
    };
    this.lists = lists;
    const title = homes.length ? `${lists.bare.length} of ${homes.length} homes with children store no food` : "No home has children yet";
    const key = JSON.stringify(Object.values(lists).map((l) => l.length));
    if (key === this.said) return title;
    this.said = key;
    const line = (name, text, mark) => row(String(lists[name].length), text, mark, () => this.next(name, this.lists[name]));
    this.family.replaceChildren(
      el("div", { class: "rows" },
        line("homes", "Homes with children", dot("#b08a55", "roof")),
        line("bare", "No food stored there", dot("#b3261e", "roof")),
        line("hungry", "Hungry children", dot("#e0392e", "body")),
        line("fed", "Children with enough", dot("#ffd84a", "body")),
        line("took", "Hold food of others", dot("#54404c", "body"))),
    );
    return title;
  }

  /** The signs over the island in the Family view: how many children live in a home, who is hungry, and from where food was taken. */
  draw() {
    if (this.on !== "family") return;
    const [g, wide, high] = ready(this.marks);
    const view = this.act.view();
    const { now, land, camera, moves } = view;
    if (camera.spans > SHOWS) return;
    const over = (t, up) => camera.screen(land.place(t)[0], land.at(...land.place(t)) + up, land.place(t)[1]);
    const inside = ([x, y]) => x > -20 && x < wide + 20 && y > -20 && y < high + 20;
    Object.assign(g, { textAlign: "center", textBaseline: "middle", lineCap: "round" });
    const block = (x, y, w, h, r, colour) => {
      g.beginPath();
      g.roundRect(x, y, w, h, r);
      g.fillStyle = colour;
      g.fill();
    };
    const head = (i) => {
      const [x, y] = moves.bodies[i] ? moves.place(i) : [now.px[i], now.py[i]];
      return camera.screen(x, land.at(x, y) + stature(now.age[i], now.size[i]), y);
    };
    // Once one asked who has food of others: where it was from, as far as both ends show: a few of them, the shortest first.
    const ways = [];
    for (const i of (this.met.last === "took" && this.lists?.took) || []) {
      const h = now.housed.indexOf(houseOf(now, now.loot[i]));
      if (h < 0 || now.energy[i] <= 0) continue;
      const [from, to] = [over(now.house[h], 0.9), head(i)];
      if (inside(from) && inside(to)) ways.push({ from, to: [to[0], to[1] - 4], far: Math.hypot(to[0] - from[0], to[1] - from[1]) });
    }
    for (const { from, to } of ways.sort((a, b) => a.far - b.far).slice(0, ARROWS)) arrow(g, from, to);
    for (const one of now.families?.values() ?? []) {
      if (!one.children.length) continue;
      const at = over(one.t, 1.35);
      if (!inside(at)) continue;
      const [x, y] = at;
      block(x - 18, y - 11, 36, 24, 12, "#c9a877");
      block(x - 18, y - 12, 36, 23, 12, CREAM);
      block(x - 12, y - 8, 9, 15, 4.5, "#f2c530");
      for (const e of [-9.4, -5.6]) block(x + e - 1, y - 4.5, 2, 2, 1, INK);
      g.fillStyle = INK;
      g.font = `700 14px ${FONT}`;
      g.fillText(String(one.children.length), x + 7, y);
    }
    for (const i of this.lists?.hungry ?? []) {
      if (now.energy[i] <= 0 || view.shelter(land.tile(now.px[i], now.py[i]))) continue;
      const [x, y] = head(i);
      if (!inside([x, y])) continue;
      block(x - 8, y - 20, 16, 16, 8, RED);
      g.fillStyle = "#ffffff";
      g.font = `800 12px ${FONT}`;
      g.fillText("!", x, y - 11.5);
    }
  }

}

/** From a home to whoever carries off its food. */
function arrow(g, [x, y], [u, v]) {
  const up = Math.min(40, 0.25 * Math.hypot(u - x, v - y));
  const middle = [(x + u) / 2, (y + v) / 2 - up];
  const turn = Math.atan2(v - middle[1], u - middle[0]);
  for (const [colour, width] of [["rgba(255,255,255,0.9)", 5], [TAKEN, 2.6]]) {
    Object.assign(g, { strokeStyle: colour, lineWidth: width });
    g.beginPath();
    g.moveTo(x, y);
    g.quadraticCurveTo(...middle, u, v);
    for (const side of [-0.5, 0.5]) {
      g.moveTo(u, v);
      g.lineTo(u - 10 * Math.cos(turn + side), v - 10 * Math.sin(turn + side));
    }
    g.stroke();
  }
}
