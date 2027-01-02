// Ways of looking at the island: each colours people and homes by one question, and all else steps back.

import { ADULT, TRADES, goal } from "./names.js";
import { houseOf } from "./owners.js";

const MEAL_A_DAY = 2.5; // biomass that a grown person eats in a day
const CHILD_EATS = 0.5; // of that
const HUNGRY = 0.4; // of what somebody can hold: from there on down others see that they are hungry, as in the engine

/** What people are at, in the Day view. Every pair stays apart for the colour-blind. */
export const AT = [
  { name: "At work", colour: "#ee9a14" },
  { name: "Break", colour: "#43b0a0" },
  { name: "Family", colour: "#a81e55" },
  { name: "Asleep", colour: "#4f6fe0" },
];
const [WORK, BREAK, FAMILY, ASLEEP] = AT.keys();
const WITH_FAMILY = new Set(["Feed someone", "Keep company", "Court"].map(goal));
const FOR_THEMSELVES = new Set(["Rest", "Sleep", "Eat", "Drink", "Gather food", "Put things by", "Fetch its due", "Explore", "Pick up", "Go along", "Attack", "Raid"].map(goal));

/** Whoever has this trade does for others at work what is a kindness or a chore at home. */
const SERVES = { cook: goal("Feed someone"), healer: goal("Keep company") };

/** What grown person i is at, or -1 for a child. */
export function at(now, i) {
  if (now.energy[i] <= 0 || now.age[i] < ADULT) return -1;
  if (now.asleep[i] > 0) return ASLEEP;
  if (now.aim[i] === SERVES[TRADES[now.trade?.[i]]]) return WORK;
  return WITH_FAMILY.has(now.aim[i]) ? FAMILY : FOR_THEMSELVES.has(now.aim[i]) ? BREAK : WORK;
}

export const DAY_VIEW = {
  read: (view) => (view.now.under = view.guests()),
  of: (now, i) => AT[at(now, i)]?.colour ?? "#f6f0e2",
  /** A roof has the colour of what most grown people under it are at. */
  home: (now, h) => {
    const count = [0, 0, 0, 0];
    for (const i of now.under?.get(now.house[h]) ?? []) if (at(now, i) >= 0) count[at(now, i)]++;
    const most = Math.max(...count);
    return most ? AT[count.indexOf(most)].colour : null;
  },
};

/** How food stands in a home, from none to plenty. */
export const FOOD_LEFT = [
  { name: "Nothing", colour: "#b3261e", below: 0.1 },
  { name: "Under a day", colour: "#f0b429", below: 1 },
  { name: "A day or more", colour: "#3f8f5b", below: Infinity },
];

export const fullness = (now, i) => (now.energy[i] + (now.broth?.[i] ?? 0)) / (now.cap?.[i] || 1);
export const isChild = (now, i) => now.energy[i] > 0 && now.age[i] < ADULT;
export const isHungry = (now, i) => fullness(now, i) < HUNGRY;
/** Whoever carries food that another family owns. */
export const takes = (now, i) => now.energy[i] > 0 && now.held[i] > 0 && now.loot?.[i] && houseOf(now, now.loot[i]) >= 0 && houseOf(now, now.loot[i]) !== now.kin[i];

/** The homes with somebody living there: who, and for how many days the food there feeds them. */
export function households(now) {
  const all = new Map();
  for (let i = 0; i < now.energy.length; i++) {
    const t = now.dwells[i];
    if (now.energy[i] <= 0 || t < 0 || !(now.strength[now.home[t]] > 0)) continue;
    if (!all.has(t)) all.set(t, { t, grown: [], children: [] });
    all.get(t)[isChild(now, i) ? "children" : "grown"].push(i);
  }
  for (const one of all.values()) {
    one.days = now.pile[one.t] / (MEAL_A_DAY * (one.grown.length + CHILD_EATS * one.children.length));
    one.left = FOOD_LEFT.find(({ below }) => one.days < below);
  }
  return all;
}

export const FAMILY_VIEW = {
  read: ({ now }) => (now.families = households(now)),
  of: (now, i) => (isChild(now, i) ? (isHungry(now, i) ? "#e0392e" : "#ffd84a") : takes(now, i) ? "#3a2230" : "#c9c0ae"),
  home: (now, h) => now.families?.get(now.house[h])?.left.colour ?? null,
};
