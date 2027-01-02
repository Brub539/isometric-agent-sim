// Somebody's life as one reads it: the way they came, what they do now, their family, and who goes on after them.

import { person, village } from "./calling.js";
import { el } from "./dom.js";
import { ASHORE, BOAT, BORN, CHILD, DIED, HOME, ILL, LEARNT, LOST, TRADE, VILLAGE, WIDOWED } from "./lives.js";
import { ADULT, DAY, DEATHS, LIFE_YEAR, TRADES, doing } from "./names.js";
import { tradeSign } from "./signs.js";

const SHOWN = 4; // lines of a life at first: how it began, and the last ones
const withArticle = (word) => `${/^[aeiou]/.test(word) ? "an" : "a"} ${word}`;
const listed = (names) => (names.length > 2 ? `${names.length} children` : names.join(" and "));

/** How each thing reads. `who`: of those that came one after the other, all in one line. */
const SAYS = {
  [ASHORE]: () => "Came ashore",
  [BORN]: ([mother, father]) => `Born to ${[...new Set([mother, father])].filter((uid) => uid >= 0).map(person).join(" and ") || "the island"}`,
  [TRADE]: ([trade]) => `Became ${withArticle(TRADES[trade])}`,
  [VILLAGE]: ([number]) => `Joined ${village(number)}`,
  [CHILD]: (_, who) => (who.length > 2 ? `Had ${who.length} children` : `Had ${listed(who.map(person))}`),
  [HOME]: (_, who) => (who.length > 1 ? "Built homes" : "Built a home"),
  [LEARNT]: ([master]) => (master >= 0 ? `Learned from ${person(master)}` : "Learned a trade"),
  [ILL]: (_, who) => (who.length > 1 ? `Fell ill ${who.length} times` : "Fell ill"),
  [BOAT]: () => "Built a boat",
  [LOST]: (_, who) => `Lost ${listed(who.map(person))}`,
  [WIDOWED]: ([mate]) => `Lost ${person(mate)}, their partner`,
  [DIED]: ([cause]) => `Died${DEATHS[cause] ? ` of ${DEATHS[cause]}` : ""}`,
};

/** The lines of a life, with the day of each. The same thing several times in a row is one line. */
export function told(lines) {
  const all = [];
  for (const [tick, kind, ...about] of lines) {
    if (all.at(-1)?.kind === kind && ![TRADE, VILLAGE].includes(kind)) all.at(-1).who.push(about[0]);
    else all.push({ tick, kind, about, who: [about[0]] });
  }
  return all.map(({ tick, kind, about, who }) => ({ text: SAYS[kind](about, who), day: Math.floor(tick / DAY) + 1 }));
}

export class Life {
  /** `box`: from, life, live, folk and kinfolk, parts of the page. `act`: now(), lives(), follow(row), near(on). */
  constructor(box, act) {
    Object.assign(this, { box, act, i: -1, whole: false, living: false });
    box.live.onclick = () => this.near(true);
    box.folk.onclick = () => {
      box.kinfolk.hidden = !box.kinfolk.hidden;
      box.folk.setAttribute("aria-expanded", String(!box.kinfolk.hidden));
      document.body.classList.toggle("kin", !box.kinfolk.hidden);
      this.said = null;
      this.tell();
    };
  }

  open(i) {
    Object.assign(this, { i, said: null, whole: false });
    if (i < 0) {
      this.near(false);
      if (!this.box.kinfolk.hidden) this.box.folk.onclick(); // whoever is tapped next begins with their life
    }
    if (i >= 0) this.tell();
  }

  /** Only them and what they do, from close by, or their whole card again. */
  near(on) {
    if (this.living === on) return;
    this.living = on;
    document.body.classList.toggle("living", on);
    this.act.near(on);
  }

  tell() {
    const { i } = this;
    if (i < 0) return;
    const now = this.act.now();
    const uid = now.uid[i];
    const lines = told(this.act.lives().of.get(uid) ?? []);
    const folk = this.box.kinfolk.hidden ? [] : this.folk(now, i);
    const key = JSON.stringify([uid, lines, this.whole, folk.map(({ j, is }) => [j, is, now.aim[j]])]);
    if (key === this.said) return;
    this.said = key;
    const [v, trade] = [now.village?.[i] ?? -1, now.trade?.[i] ?? -1];
    const what = now.age[i] < ADULT ? "Child" : trade >= 0 ? TRADES[trade].replace(/^./, (c) => c.toUpperCase()) : "Grown-up";
    this.box.from.textContent = v >= 0 ? `${what} of ${village(v)}` : what;
    const shown = this.whole || lines.length <= SHOWN + 1 ? lines : [lines[0], null, ...lines.slice(1 - SHOWN)];
    const all = () => ((this.whole = true), this.tell());
    this.box.life.replaceChildren(...shown.map((line) => (line ? el("li", {}, line.text, el("time", {}, `day ${line.day}`)) : el("li", { class: "rest" }, el("button", { onclick: all }, `${lines.length - SHOWN} more`)))));
    this.box.kinfolk.replaceChildren(
      ...folk.map(({ j, is }) => {
        const sign = el("i", { class: "sign" });
        if (now.age[j] >= ADULT && now.trade?.[j] >= 0) sign.innerHTML = tradeSign(TRADES[now.trade[j]], 20);
        return el("button", { onclick: () => this.act.follow(j) }, sign, el("span", {}, `${person(now.uid[j])}, ${Math.floor(now.age[j] / LIFE_YEAR)}`, el("small", {}, now.asleep[j] > 0 ? "Asleep" : doing(now, j))), el("b", {}, is));
      }),
      ...(folk.length || this.box.kinfolk.hidden ? [] : [el("p", {}, "Nobody is left.")]),
    );
  }

  /** Those of the family who live, the closest first. */
  folk(now, i) {
    const row = new Map(Array.from(now.uid, (uid, j) => [now.energy[j] > 0 ? uid : -1, j]));
    const all = new Map();
    const add = (uid, is) => uid >= 0 && uid !== now.uid[i] && row.has(uid) && !all.has(uid) && all.set(uid, { j: row.get(uid), is });
    if (now.mate?.[i] >= 0) add(now.uid[now.mate[i]], "Partner");
    this.act.lives().children(now.uid[i]).alive.forEach((uid) => add(uid, "Child"));
    add(now.mother[i], "Mother");
    add(now.father[i], "Father");
    for (let j = 0; j < now.uid.length; j++) {
      const shares = (of) => now[of][i] >= 0 && now[of][i] === now[of][j];
      if (now.energy[j] > 0 && (shares("mother") || shares("father"))) add(now.uid[j], "Sibling");
    }
    return [...all.values()];
  }

  /** What is left of somebody who has died: a few words, and the row of a child who lives, or -1. */
  farewell(uid, name) {
    const lives = this.act.lives();
    const lines = lives.of.get(uid) ?? [];
    const end = lines.findLast(([, kind]) => kind === DIED);
    if (!end) return null;
    const now = this.act.now();
    const { all, alive } = lives.children(uid);
    const trade = lines.findLast(([, kind]) => kind === TRADE)?.[2];
    const left = all.length ? `${all.length === 1 ? "One child" : `${all.length} children`}, ${alive.length === all.length ? "all" : alive.length || "none"} alive.` : "No children.";
    const heir = alive.length ? now.uid.findIndex((of, i) => of === alive[0] && now.energy[i] > 0) : -1;
    return { title: `${name} has died`, says: [DEATHS[end[2]] && `The cause was ${DEATHS[end[2]]}.`, trade >= 0 && `They were ${withArticle(TRADES[trade])}.`, left].filter(Boolean).join(" "), heir, heirs: heir >= 0 ? person(alive[0]) : "" };
  }
}
