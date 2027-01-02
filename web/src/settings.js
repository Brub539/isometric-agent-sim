// The rules of the world that whoever watches can change, all in one place. Nothing here has a button of its own on the
// page: a new feature adds a row to SETTINGS, and that is all it takes.

import { el } from "./dom.js";
import { Balance } from "./balance.js";
import { Limiting } from "./limits.js";
import { Growing } from "./stages.js";

/**
 * A row: `under` a heading, its `name`, what it `says` in a few words behind its "?", and one of
 *   switch: true or false at first            on or off
 *   choice: { "Name": value, … }, first: "Name"    one of a few
 *   panel: (act) => ({ box, look(), again() })     whatever needs more room
 *   opens: "sizes"                              another view of the page
 *   does: "fields"                              something `act` can do
 *   shows: "ailing"                             on or off in the picture only: `act` is told, and not the engine
 * What it does is `call`: the engine is asked for [call, value]. With `lands: true` it is told to the next island when that
 * begins, by that name (see `begin` in engine.js), and changes nothing on this one. With
 * `needs: "harvest"` it only shows once `allow("harvest")` was called: not every world has all of it.
 */
export const SETTINGS = [
  {
    under: "Size of the island",
    name: "Next island",
    says: "Big has lakes, mountains and isles, and runs slower.",
    choice: { Small: 128, Big: 256 },
    first: "Small",
    call: "size",
    lands: true,
  },
  { under: "Villages", name: "Pay for work", says: "The most a village pays.", choice: { None: 0, Half: 0.5, Usual: 1, Double: 2 }, first: "Usual", call: "wages" },
  { under: "Villages", name: "Planners", says: "Trusted people choose what a village opens next.", choice: { Off: 0, Guide: 2, Unlock: 1 }, first: "Unlock", call: "planners" },
  { under: "Villages", name: "Pass work on", says: "People tell each other of work and hand it over.", switch: true, call: "passes", lands: true },
  { under: "Villages", name: "Work hours", says: "Trades keep hours, and all are home by dark.", switch: true, call: "hours" },
  { under: "Villages", name: "Village limits", says: "How much it may have, and what each stage asks for.", panel: (act) => new Growing(act) },
  { under: "Villages", name: "Village walls", says: "Robbed villages wall in their center.", switch: true, call: "rings" },
  { under: "Villages", name: "Pots and healers", says: "Pots boil poison out of food. Healers treat the sick.", choice: { Off: 0, Pots: 1, Both: 2 }, first: "Both", call: "healing" },
  {
    under: "Walking",
    name: "How fast people walk",
    says: "On their own errands. The slower, the less time is left for work.",
    choice: { Slow: 1, Brisk: 2.5, Fast: 3 },
    first: "Brisk",
    call: "walks_at",
  },
  { under: "Walking", name: "Mind the way", says: "Of two things to do, people sooner choose the one that is near.", switch: true, call: "minds_way" },
  { under: "While you watch", name: "Big moments", says: "Offers to go where something happens for the first time.", switch: true, shows: "moments" },
  { under: "While you watch", name: "Guess before winter", says: "Asks which village will keep most of its people.", switch: true, shows: "guess" },
  { under: "Woods", name: "Woods grow back", says: "Stumps sprout, young trees are left standing, and fires burn less wood.", switch: true, call: "woods_last" },
  { under: "Villages", name: "Jobs for daily chores", says: "Some cook, herd or carry water for all.", switch: true, call: "services" },
  {
    under: "Families",
    name: "Children when fed",
    says: "How full both parents must be. Lower means more children and more hunger.",
    choice: { "55%": 0.55, "65%": 0.65, "75%": 0.75, "90%": 0.9 },
    first: "90%",
    call: "birth_full",
  },
  { under: "Families", name: "Care for children", says: "Parents store food and feed their children first.", switch: true, call: "families" },
  { under: "Fields", name: "Everyone farms", says: "All work the fields until harvest.", switch: false, call: "farm", needs: "harvest" },
  { under: "Fields", name: "Better farming", says: "People weed in time. Villages can choose dung, water, ditches and fields for winter.", switch: true, call: "better_farming", needs: "harvest" },
  { under: "Fields", name: "Go to the next field", says: "", does: "fields", needs: "harvest" },
  { under: "Food and water", name: "Needs", says: "How fast people get hungry and thirsty.", choice: { Usual: 1, "Twice as fast": 2 }, first: "Usual", call: "needs" },
  { under: "Food and water", name: "Backpacks", says: "People take food and water along.", switch: true, call: "backpacks" },
  { under: "The dead", name: "Bodies rot", says: "Unburied bodies make others ill.", switch: true, call: "rot" },
  {
    under: "The dead",
    name: "Burials",
    says: "Plain graves spoil the ground. Graves in animals don't.",
    choice: { "In animals": 3, "Plain graves": 2, "Leave them": 1, "No custom": 0 },
    first: "In animals",
    call: "custom",
  },
  { under: "The dead", name: "Show illness", says: "", switch: false, shows: "ailing" },
  {
    under: "Fields",
    name: "Plows and harvest",
    says: "Oxen plow, and grain ripens once a year.",
    switch: true,
    call: "chain",
    lands: true,
  },
  { under: "Oxen", name: "Every family gets a team", says: "Gives each family an ox, a plow and a sledge.", switch: false, call: "teams", needs: "teams" },
  { under: "Oxen", name: "Families train cattle", says: "They bring wild cattle home and teach them to pull.", switch: true, call: "farms", needs: "teams" },
  { under: "Crowding", name: "Crowd limits", says: "How many can use one thing at once.", panel: (act) => new Limiting(act) },
  { under: "Below ground", name: "Look below ground", says: "", does: "below", needs: "mines" },
  { under: "Below ground", name: "Send miners", says: "", does: "miners", needs: "mines" },
  { under: "Below ground", name: "Carts and tracks", says: "Tracks lead from a mine to the store.", switch: true, call: "carts", needs: "mines" },
  { under: "Animals", name: "Only the hungry hunt", says: "Those who are full leave animals alone.", switch: true, call: "spares" },
  { under: "Animals", name: "Hunt by a plan", says: "Hunters call others and strike together.", switch: true, call: "attacks" },
  { under: "Animals", name: "Animals fight back", says: "Herds, boars and wolves defend each other.", switch: true, call: "stands" },
  { under: "Animals", name: "Packs keep apart", says: "An area has room for a few wolves only.", switch: true, call: "packs" },
  { under: "Animals", name: "Balance", says: "They keep each other in check.", panel: (act) => new Balance(act) },
  { under: "Buildings", name: "Sizes", says: "", opens: "sizes" },
];

export class Settings {
  /** `act`: more(...calls), ask(...call), build(call), show(view), and whatever a row `does`. */
  constructor(box, act) {
    Object.assign(this, { act, chosen: new Map(), waits: [] });
    const headings = [...new Set(SETTINGS.map(({ under }) => under))];
    this.rows = new Map(SETTINGS.map((row) => [row, this.make(row)]));
    box.replaceChildren(
      ...headings.map((under) => {
        const rows = SETTINGS.filter((row) => row.under === under);
        const fold = el("details", {}, el("summary", {}, under), ...rows.map((row) => this.rows.get(row).box));
        const [{ needs }] = rows;
        fold.hidden = !!needs;
        if (needs) this.waits.push([needs, fold]);
        fold.addEventListener("toggle", () => fold.open && rows.forEach((row) => this.rows.get(row).look?.()));
        return fold;
      }),
    );
  }

  make(row) {
    const { act } = this;
    if (row.panel) {
      const panel = row.panel(act);
      if (row.says) panel.box.prepend(this.label(row));
      return panel;
    }
    if (row.opens) return { box: el("button", { class: "wide", onclick: () => act.show(row.opens) }, `Open ${row.name.toLowerCase()}`) };
    if (row.does) return { box: el("button", { class: "wide", onclick: () => act[row.does]() }, row.name) };
    const choices = row.choice ?? { Off: 0, On: 1 };
    const first = row.first ?? (row.switch ? "On" : "Off");
    const group = el("div", { class: "pick", role: "group", "aria-label": row.name });
    const press = (name) => {
      for (const b of group.children) b.setAttribute("aria-pressed", String(b.textContent === name));
    };
    group.replaceChildren(
      ...Object.entries(choices).map(([name, value]) =>
        el("button", { onclick: () => (press(name), row.shows ? act[row.shows](!!value) : (this.chosen.set(row, value), row.lands || act.build([row.call, value]))) }, name),
      ),
    );
    press(first);
    return { box: el("div", { class: "setting" }, this.label(row), group) };
  }

  /** What a row is called, with a button that tells what it does. */
  label({ name, says, lands }) {
    const told = el("p", { hidden: "" }, says, lands && " From the next island on.");
    const ask = el("button", { class: "ask", "aria-label": `About: ${name}`, "aria-expanded": "false", onclick: () => ((told.hidden = !told.hidden), ask.setAttribute("aria-expanded", String(!told.hidden))) }, "?");
    return el("div", { class: "label" }, el("span", {}, name), says && ask, told);
  }

  /** This world has what some rows need. */
  allow(what) {
    for (const [needs, fold] of this.waits) if (needs === what) fold.hidden = false;
  }

  /** What was chosen for the row that tells the engine this, if anything was. */
  chose = (call) => [...this.chosen].find(([row]) => row.call === call)?.[1];

  /** What the next island has to be told when it begins. */
  get lands() {
    return Object.fromEntries([...this.chosen].filter(([row]) => row.lands).map(([row, value]) => [row.call, value]));
  }

  /** On a new island everything is as it was set on the last. */
  async again() {
    for (const [row, value] of this.chosen) if (!row.lands) await this.act.build([row.call, value]);
    for (const { again } of this.rows.values()) await again?.();
  }
}
