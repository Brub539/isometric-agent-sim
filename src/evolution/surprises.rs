//! What people do more or less often in some circumstances than otherwise, whether anybody expected it
//! or not. Every choice is held against every circumstance, only among those who had that choice. What
//! stands out on some islands is then looked for on others that had no part in finding it.

use rayon::prelude::*;

use super::population::{Creature, Customs, Population};
use crate::agent::places::ANIMAL;
use crate::brain::network::odds;
use crate::brain::{Brain, WHOLE};
use crate::settings::*;

type When = fn(&Brain) -> bool;

fn me(b: &Brain, s: usize) -> f32 {
    b.senses.me[s]
}

fn here(b: &Brain, p: usize) -> f32 {
    b.senses.places[0][p]
}

pub const CIRCUMSTANCES: [(&str, When); 24] = [
    ("at night", |b| me(b, S_LIGHT) < 0.15),
    ("in winter", |b| me(b, S_SEASON) < -0.5),
    ("in a storm", |b| me(b, S_STORM) > 0.0),
    ("when hungry", |b| me(b, S_ENERGY) < 0.4),
    ("when thirsty", |b| me(b, S_WATER) < 0.4),
    ("when tired", |b| me(b, S_TIRED) > 0.5),
    ("when cold", |b| me(b, S_COLD) > 0.2),
    ("when hurt", |b| me(b, S_HURT) > 0.2),
    ("when sick", |b| me(b, S_SICK) > 0.0),
    ("as a child", |b| me(b, S_INFANT) > 0.0),
    ("when pregnant", |b| me(b, S_PREGNANT) > 0.0),
    ("with friends in view", |b| me(b, S_FRIENDS) > 0.15),
    ("with strangers in view", |b| me(b, S_STRANGERS) > 0.3),
    ("beside its own child", |b| me(b, S_FEEDS_CHILD) > 0.0),
    ("beside someone asleep", |b| me(b, S_FACES_ASLEEP) > 0.0),
    ("after a gift", |b| me(b, S_HELPED) > 0.0),
    ("after a blow", |b| me(b, S_STRUCK) > 0.0),
    ("with a hunter in sight", |b| b.senses.places[ANIMAL][P_ANIMAL] > 0.0),
    ("by a fire", |b| here(b, P_FIRE) > 0.0),
    ("at home", |b| here(b, P_MINE) > 0.0),
    ("on its group's ground", |b| here(b, P_OURS) > 0.3),
    ("on others' ground", |b| here(b, P_THEIRS) > 0.3 && here(b, P_OURS) < 0.1),
    ("when armed", |b| me(b, S_SPEAR).max(me(b, S_BOW)) > 0.3),
    ("with food in its hands", |b| me(b, S_HOLDS) > 0.1),
];

/// A choice, a circumstance, and the odds of the one with and without the other.
#[derive(Clone, Copy)]
pub struct Surprise {
    pub choice: usize,
    pub when: usize,
    pub with: f64,
    pub without: f64,
    /// The difference in standard errors, over islands.
    pub sure: f64,
}

/// For each choice and circumstance, with and without: the sum of the odds, and how often there was
/// that choice.
type Tally = Vec<[[f64; 2]; 2]>;

const CASES: usize = GOALS * CIRCUMSTANCES.len();
/// Fewer decisions than this in a circumstance say nothing about an island.
const ENOUGH: f64 = 40.0;

fn live(stock: &[Creature], seed: u64) -> Tally {
    let set = Settings { w: 64, h: 64, founders: 45, parts: (1 << PARTS.len()) - 1 };
    let customs = Customs { mind: WHOLE, frozen: true, ..Customs::default() };
    let mut p = Population::new(set, seed, stock.to_vec(), customs);
    let mut tally = vec![[[0.0; 2]; 2]; CASES];
    while p.world.tick < 2 * YEAR && p.world.alive() > 0 {
        p.think();
        for i in (0..p.brains.len()).filter(|&i| p.thought[i]) {
            let Some(b) = &p.brains[i] else { continue };
            let odds = odds(&b.thought.logits, &b.choice.can);
            for (w, (_, when)) in CIRCUMSTANCES.iter().enumerate() {
                let side = when(b) as usize;
                let mut goals = [None; GOALS + 1];
                for c in (0..CHOICES).filter(|&c| b.choice.can[c]) {
                    *goals[goal_of(c, b.told.at) as usize].get_or_insert(0.0) += odds[c] as f64;
                }
                for (goal, odds) in goals.iter().enumerate().filter_map(|(k, o)| Some((k, (*o)?))) {
                    let [sum, n] = &mut tally[w * GOALS + goal][side];
                    (*sum, *n) = (*sum + odds, *n + 1.0);
                }
            }
        }
        p.act();
    }
    tally
}

/// What the islands together say about each case.
fn judge(islands: &[Tally]) -> Vec<Option<Surprise>> {
    let case = |k: usize| {
        let told = islands.iter().map(|tally| tally[k]);
        let told: Vec<[f64; 2]> = told
            .filter(|side| side.iter().all(|s| s[1] >= ENOUGH))
            .map(|side| side.map(|[sum, n]| sum / n))
            .collect();
        let n = told.len() as f64;
        if told.len() < islands.len() / 2 {
            return None;
        }
        let mean = |f: &dyn Fn(&[f64; 2]) -> f64| told.iter().map(f).sum::<f64>() / n;
        let gap = mean(&|t| t[1] - t[0]);
        let error = (mean(&|t| (t[1] - t[0] - gap).powi(2)) / (n - 1.0)).sqrt();
        let (with, without) = (mean(&|t| t[1]), mean(&|t| t[0]));
        Some(Surprise {
            choice: k % GOALS,
            when: k / GOALS,
            with,
            without,
            sure: gap / error.max(1e-9),
        })
    };
    (0..CASES).map(case).collect()
}

/// Standard errors that a find needs: with so many cases chance alone reaches 4 about once in 30 runs.
const FOUND: f64 = 5.0;
/// And on the other islands.
const PROVED: f64 = 3.0;
/// How many times as likely, or as unlikely, and by how much at least.
const STRONG: f64 = 1.5;
const MUCH: f64 = 0.01;

/// What was found on the first half of the islands and holds on the second, the strongest first. Also
/// says how many were found and did not hold.
pub fn search(stock: &[Creature], islands: usize, seed: u64) -> (Vec<Surprise>, usize) {
    let all: Vec<Tally> = (0..islands)
        .into_par_iter()
        .with_max_len(1)
        .map(|k| live(stock, seed + k as u64))
        .collect();
    let (first, second) = all.split_at(islands / 2);
    let strength = |s: &Surprise| (s.with.max(1e-6) / s.without.max(1e-6)).ln().abs();
    let found = |s: &Surprise| {
        s.sure.abs() > FOUND && strength(s) > STRONG.ln() && (s.with - s.without).abs() > MUCH
    };
    let pairs = judge(first).into_iter().zip(judge(second));
    let found: Vec<_> = pairs.filter_map(|(a, b)| Some((a.filter(found)?, b))).collect();
    let holds = |a: &Surprise, b: &Surprise| b.sure * a.sure.signum() > PROVED;
    let mut proved: Vec<Surprise> =
        found.iter().filter_map(|(a, b)| b.filter(|b| holds(a, b))).collect();
    proved.sort_by(|a, b| strength(b).total_cmp(&strength(a)));
    let lost = found.len() - proved.len();
    (proved, lost)
}
