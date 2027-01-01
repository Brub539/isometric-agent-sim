// Why somebody chose what they are at. The engine asks the same brain again about the same moment with one thing
// changed (src/brain/reasons.rs); here the answers are put into words. Nothing is made up: what can't be told from
// the brain is said to be so.

import { el } from "./dom.js";
import { GOALS, goal } from "./names.js";

/** For each reason, in the order of FACTORS in the engine: its name there, and what it is called where there is more of
 * it than people usually have, less of it, or where it only differs in kind. */
const WORDS = [
  ["hunger", "has eaten well", "hungry", "how full they are"],
  ["thirst", "has drunk enough", "thirsty", "how thirsty they are"],
  ["cold", "warm here", "cold", "how warm they are"],
  ["wounds", "wounded", "has no wounds", "their wounds"],
  ["tiredness", "tired", "rested", "how tired they are"],
  ["illness", "ill or poisoned", "well", "how well they are"],
  ["food in hand", "holds food", "has empty hands", "the taste of what they hold"],
  ["load", "carries a load", "carries no load", "what they carry"],
  ["tool", "has a sharp tool", "has no good tool", "their tool"],
  ["own weapons", "armed", "has no weapon", "their weapons"],
  ["bucket", "carries water", "carries no water", "their bucket"],
  ["company", "has friends around", "alone", "who is around"],
  ["strangers", "strangers are near", "no strangers are near", "the strangers around"],
  ["child", "a child of theirs cries", "no child of theirs cries", "their children nearby"],
  ["someone in need", "somebody beside them is hungry", "nobody beside them is hungry", "who beside them needs food"],
  ["someone within reach", "somebody within reach holds food", "nobody within reach holds food", "who is within reach"],
  ["hour", "it is bright day", "it is getting dark", "the hour of the day"],
  ["season", "these are warm days", "these are cold days", "the season"],
  ["storm", "a storm is blowing", "there is no storm", "the weather"],
  ["age", "older than most", "young", "whether they are a man or a woman"],
  ["partner", "could have a child", "can't have a child now", "their partner"],
  ["animals", "animals are there", "no animals are there", "the animals within reach"],
  ["nature", "bold by nature", "timid by nature", "their nature"],
  ["practice", "practised at a craft", "has little practice", "what they have practised"],
  ["what came up", "", "", "what made them look up"],
  ["begun", "has already begun", "has nothing begun there", "what they were at before"],
  ["fire", "a fire burns there", "no fire burns there", "the fires around"],
  ["home", "a home stands there", "no home stands there", "the homes around"],
  ["food there", "there is food there", "there is no food there", "the food around"],
  ["water there", "there is water there", "there is no water there", "the water around"],
  ["people there", "people are there", "nobody is there", "who is where"],
  ["wood and stone", "there is wood or stone there", "there is no wood or stone there", "the wood and stone around"],
  ["ground", "the ground there is firm", "the ground there is soft", "what the ground is like"],
  ["whose land", "that land is somebody's", "that land is nobody's", "whose land it is"],
  ["how near", "it is near", "it is far", "how far it is"],
  ["village", "the village has something for them there", "the village has nothing for them there", "whose things are there"],
  ["the dead", "a body lies there or fouls the place", "no dead are there", "the dead there"],
  ["pay", "there is pay for it", "there is no pay for it", "the work on offer"],
  ["boat", "a boat is there", "no boat is there", "the boats around"],
  ["wind", "the wind blows that way", "the wind blows against them", "the wind"],
  ["fish", "there are fish to go to", "there are no fish to go to", "the fish in the water"],
  ["mine", "ore can be dug there", "there is nothing to dig for there", "what lies below ground"],
  ["liking", "likes whoever is there", "doesn't like whoever is there", "who likes whom"],
  ["fear", "is afraid of somebody there", "is afraid of nobody there", "who fears whom"],
  ["a trade to learn", "somebody there knows a trade better", "nobody there knows a trade better", "who is learning from whom"],
  ["alarm", "has heard an alarm", "no alarm is ringing", "the horn or drum at hand"],
  ["village buildings", "a village building stands there", "no village building stands there", "the village buildings around"],
  ["memory", "", "", "something they remember. What it is can't be read from the network"],
];
/** What made them look up, in the order of the engine: see DONE and those after it. */
const CAME_UP = ["had just finished something", "could not go on with what they were at", "was startled", "a need grew stronger", "the light or the weather changed", "somebody called on them", "had been at the same thing for long"];
const HEAD = 5; // numbers before those of the reasons
const EACH = 3;
const SAME = 0.04; // closer than that to what is usual, there is neither more nor less of it
const COUNTS = 0.25; // of a power of e, by which a reason has to change the odds to be named
const MOST = 3; // reasons for it, and one against

/** The answer of the engine, taken apart: what was chosen, how likely that was, and what weighed most. */
export function weighed(numbers) {
  if (!numbers?.length) return null;
  const [chosen, chance, other, others] = numbers;
  const all = WORDS.map(([name, more, less, kind], k) => {
    const [without, there, usual] = numbers.slice(HEAD + EACH * k, HEAD + EACH * (k + 1));
    const text = name === "what came up" && CAME_UP[there] ? CAME_UP[there] : there > usual + SAME && more ? more : there < usual - SAME && less ? less : kind;
    return { name, text, without, weight: Math.log(Math.max(chance, 1e-3) / Math.max(without, 1e-3)) };
  });
  const strong = all.filter(({ weight }) => Math.abs(weight) > COUNTS).toSorted((a, b) => Math.abs(b.weight) - Math.abs(a.weight));
  return { goal: chosen, chance, other, others, pro: strong.filter(({ weight }) => weight > 0).slice(0, MOST), con: strong.filter(({ weight }) => weight < 0).slice(0, 1) };
}

const percent = (share) => (share >= 0.995 ? "100%" : share < 0.005 ? "0%" : share < 0.095 ? `${(100 * share).toFixed(share < 0.02 ? 1 : 0)}%` : `${Math.round(100 * share)}%`);
const capital = (text) => text[0].toUpperCase() + text.slice(1);

/** What there is to read for somebody at `at`, a goal by its number. */
export function because(told, { at, ordered, carried }) {
  if (carried) return [el("p", {}, "Their mother carries them, so they choose nothing now.")];
  if (ordered) return [el("p", {}, "You asked for it. Their own brain did not choose this.")];
  if (!told) return [el("p", {}, "They have not chosen anything yet.")];
  const joined = told.goal === goal("Go along");
  if (told.goal !== at && !joined) return [el("p", {}, "Their brain did not choose this. What set it off can't be told.")];
  const { chance, other, others, pro, con } = told;
  const line = ({ text, without }, kind) => el("li", { class: kind }, el("span", {}, capital(text)), el("small", {}, `${percent(without)} without`), el("i", {}, el("i", { style: `width: ${100 * without}%` })));
  const lines = [...pro.map((r) => line(r, "for")), ...con.map((r) => line(r, "against"))];
  const sure = chance >= 0.6 ? "They were fairly sure" : chance >= 0.25 ? "It could have gone another way" : "One of many things they might have done";
  return [
    el("p", {}, `${sure}: ${percent(chance)} for this${others >= 0.03 ? `, ${percent(others)} for “${GOALS[other][0].toLowerCase()}”` : ""}.${lines.length ? " What weighed most, and how likely it would have been without:" : ""}`),
    lines.length ? el("ul", { style: `--was: ${100 * chance}%` }, ...lines) : el("p", {}, "No single thing decided it."),
  ];
}
