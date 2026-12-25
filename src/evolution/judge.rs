//! A judge: how brains fare on islands that nobody trained on, next to people who act by lot and to
//! people who follow written rules, and what they do there. A line for each island, so that whoever
//! adds them up can tell chance from difference.

use rayon::prelude::*;

use super::population::{Creature, Customs, Population};
use super::stock;
use crate::agent::places::{ANIMAL, DRINK_AT, EAT_AT, WARM_AT};
use crate::brain::genome::GENES;
use crate::brain::network::odds;
use crate::planner::{Planner, SKILLS};
use crate::settings::*;
use crate::simulation::World;

type Asks = fn(&World, usize) -> bool;

/// Something that people can choose: its name, the choices that come to it, and when it helps. An act is
/// learned if it is chosen more often than by lot where it helps, and less often where it does not.
pub struct Deed {
    pub name: &'static str,
    choices: &'static [usize],
    helps: Asks,
}

const fn act(a: u8) -> usize {
    a as usize - 8 + WAYS
}

fn cold(w: &World, i: usize) -> bool {
    w.air(w.tile(i), w.light()) < w.critical(i) - 5.0
}

fn hungry(w: &World, i: usize) -> bool {
    w.agents.energy[i] < 0.5 * w.agents.cap[i]
}

/// The second half of the year, when winter is ahead or there.
fn late(w: &World) -> bool {
    w.tick % YEAR >= YEAR / 2
}

const fn deed(name: &'static str, choices: &'static [usize], helps: Asks) -> Deed {
    Deed { name, choices, helps }
}

pub const DEEDS: [Deed; 11] = [
    deed("drink", &[act(DRINK_UP), DRINK_AT], |w, i| w.agents.water[i] < 0.5 * WATER_FULL),
    deed("eat", &[act(EAT), act(EAT_HELD), EAT_AT[0], EAT_AT[1], EAT_AT[2]], hungry),
    deed("sleep", &[act(SLEEP)], |w, i| w.agents.tired[i] > 0.6),
    deed("warm", &[act(KINDLE), WARM_AT], cold),
    deed("tool", &[act(MAKE)], |w, i| w.agents.tool[i] < 0.3),
    deed("farm", &[act(FARM)], |w, _| !late(w)),
    deed("give", &[act(GIVE)], |w, i| w.takes_from(i).is_some_and(|j| hungry(w, j))),
    deed("hunt", &[act(HUNT), ANIMAL], hungry),
    deed("build", &[act(BUILD)], cold),
    deed("store", &[act(LAY_BY)], |w, i| late(w) && !hungry(w, i)),
    deed("raid", &[act(BREAK)], |w, i| {
        let store = |h: usize| w.pile_on(w.homes.tile[h] as usize).amount > 0.0;
        hungry(w, i) && w.strange_home(i).is_some_and(store)
    }),
];

/// How often a deed was possible, the sum of the odds that the brain gave it, and what they would be by lot.
/// First where it helps, then where it does not.
pub type Chosen = [[f64; 3]; 2];

/// Years that an island is watched.
pub const YEARS: usize = 4;

/// Who lives on an island.
#[derive(Clone)]
pub enum People {
    /// All with this brain, for as long as the island lasts, and with these parts of a mind.
    Brain(Creature, u32),
    /// Whatever is possible, all equally likely.
    Lot,
    Rules,
}

/// An island: how large, which one, how many landed, how many were alive at a time over all the
/// years, and what they chose.
pub struct Island {
    pub size: usize,
    pub seed: u64,
    pub landed: usize,
    pub people: f64,
    pub chosen: [Chosen; DEEDS.len()],
}

impl Island {
    fn count(&mut self, w: &World) {
        self.people += w.alive() as f64;
    }

    /// Notes what the grown-ups are about to do who have just thought.
    fn ask(&mut self, p: &Population) {
        let w = &p.world;
        for i in (0..p.brains.len()).filter(|&i| p.thought[i] && w.agents.age[i] >= ADULT) {
            let Some(brain) = &p.brains[i] else { continue };
            let can = &brain.choice.can;
            let odds = odds(&brain.thought.logits, can);
            let lot = 1.0 / can.iter().filter(|c| **c).count() as f64;
            for (deed, chosen) in DEEDS.iter().zip(&mut self.chosen) {
                let ways = deed.choices.iter().filter(|&&c| can[c]);
                if ways.clone().count() == 0 {
                    continue;
                }
                let sum = &mut chosen[!(deed.helps)(w, i) as usize];
                sum[0] += 1.0;
                sum[1] += ways.clone().map(|&c| odds[c] as f64).sum::<f64>();
                sum[2] += lot * ways.count() as f64;
            }
        }
    }
}

/// The same seed is the same island, whoever lands on it.
pub fn watch(who: &People, size: usize, seed: u64, parts: u32) -> Island {
    let set = Settings { w: size, h: size, founders: size * size / 90, parts };
    let mut seen =
        Island { size, seed, landed: set.founders, people: 0.0, chosen: Default::default() };
    let ticks = YEARS * YEAR as usize;
    if let People::Rules = who {
        let mut w = World::new(set, seed);
        let mut planner = Planner::new(seed, [(1 << SKILLS.len()) - 1; 2], 1.0);
        let mut acts = vec![];
        for _ in 0..ticks {
            planner.decide(&w, &mut acts);
            w.step(&acts);
            seen.count(&w);
            if w.alive() == 0 {
                break;
            }
        }
    } else {
        // A brain of nothing but zeros has no wishes, so everything possible is as likely.
        let (brain, mind) = match who {
            People::Brain(brain, mind) => (brain.clone(), *mind),
            _ => (stock::one(&vec![0.0; GENES].into_boxed_slice().try_into().unwrap()), 0),
        };
        let customs = Customs { mind, frozen: true, ..Customs::default() };
        let mut p = Population::new(set, seed, vec![brain], customs);
        for _ in 0..ticks {
            p.think();
            seen.ask(&p);
            p.act();
            seen.count(&p.world);
            if p.world.alive() == 0 {
                break;
            }
        }
    }
    seen.people /= ticks as f64;
    seen
}

/// So many islands of one size, side by side.
pub fn judge(who: &People, size: usize, seeds: std::ops::Range<u64>, parts: u32) -> Vec<Island> {
    let seeds: Vec<u64> = seeds.collect();
    seeds.into_par_iter().with_max_len(1).map(|seed| watch(who, size, seed, parts)).collect()
}

/// A short name for a brain, the same here and on the page: FNV-1a over its numbers as they are
/// stored.
pub fn name_of(brain: &[f32]) -> String {
    let bytes = brain.iter().flat_map(|v| v.to_le_bytes());
    let hash = bytes.fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
    format!("{hash:08x}")
}
