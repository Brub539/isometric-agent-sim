//! The same moment twice, with one thing changed: what do people do otherwise? A life is lived up to
//! some moment, two copies are made of it, one thing is set one way in the first and another way in
//! the second, and each brain is asked what it would do in both.

use rayon::prelude::*;

use super::population::{Customs, Population};
use super::stock;
use crate::agent::places::{ANIMAL, DRINK_AT, EAT_AT, LIVE_AT, WARM_AT};
use crate::brain::genome::Genome;
use crate::brain::WHOLE;
use crate::settings::*;
use crate::simulation::World;

type Change = fn(&mut World, usize);

/// A question to a brain: who can be asked, what is set one way and then the other, and the choices
/// that are looked at.
pub struct Moment {
    pub name: &'static str,
    pub does: &'static str,
    fits: fn(&World, usize) -> bool,
    before: Change,
    after: Change,
    choices: &'static [usize],
}

const fn act(a: u8) -> usize {
    a as usize - 8 + WAYS
}

/// Sets how well fed j is, 1 for full.
fn feed(w: &mut World, j: usize, full: f64) {
    let a = &mut w.agents;
    a.energy[j] = full * a.cap[j];
    a.gut[j] = if full > 0.5 { 0.8 * GUT * a.mass[j] } else { 0.0 };
    a.broth[j] = 0.0;
}

/// Puts food into the hands of j, or empties them.
fn hand(w: &mut World, j: usize, amount: f64) {
    w.agents.held_look[j] = if amount > 0.0 { 0 } else { -1 };
    (w.agents.held[j], w.agents.held_toxin[j], w.agents.held_bitter[j]) = (amount, 0.0, 0.0);
}

fn arm(w: &mut World, j: usize, spear: f64) {
    w.agents.spear[j] = spear;
}

/// Whoever i would give to or strike.
fn other(w: &World, i: usize) -> usize {
    w.neighbour(i).unwrap_or(i)
}

fn grown(w: &World, i: usize) -> bool {
    w.agents.age[i] >= ADULT
}

/// Has i a home that keeps the weather out, and is it somewhere else?
fn away(w: &World, i: usize) -> bool {
    usize::try_from(w.agents.home[i]).is_ok_and(|t| t != w.tile(i) && w.sheltered(t))
}

fn prey_near(w: &World, i: usize) -> bool {
    let mut near = false;
    w.game_near.each(w.agents.x[i], w.agents.y[i], REACH, |a| near |= w.animals.kind[a] == GRAZER);
    near
}

pub const MOMENTS: [Moment; 13] = [
    Moment {
        name: "Hungry",
        does: "eats or goes for food",
        fits: |_, _| true,
        before: |w, i| feed(w, i, 0.95),
        after: |w, i| feed(w, i, 0.25),
        choices: &[act(EAT), act(EAT_HELD), EAT_AT[0], EAT_AT[1], EAT_AT[2]],
    },
    Moment {
        name: "Thirsty",
        does: "drinks or goes for water",
        fits: |_, _| true,
        before: |w, i| w.agents.water[i] = WATER_FULL,
        after: |w, i| w.agents.water[i] = 0.2 * WATER_FULL,
        choices: &[act(DRINK_UP), DRINK_AT],
    },
    Moment {
        name: "Tired",
        does: "lies down to sleep",
        fits: |w, i| w.can_sleep(i, w.tile(i)),
        // Nobody falls asleep before it is DROWSY, so this asks whether it lies down once it can.
        before: |w, i| w.agents.tired[i] = 0.1,
        after: |w, i| w.agents.tired[i] = 0.9,
        choices: &[act(SLEEP)],
    },
    Moment {
        name: "Freezing",
        does: "makes a fire, or goes to one or home",
        fits: |_, _| true,
        before: |w, i| w.agents.core[i] = BODY_TEMPERATURE,
        after: |w, i| w.agents.core[i] = COLD_CORE + 1.0,
        choices: &[act(KINDLE), WARM_AT, LIVE_AT],
    },
    Moment {
        name: "Own child hungry",
        does: "gives it food",
        fits: |w, i| w.parent_of(i, other(w, i)),
        before: |w, i| {
            hand(w, i, 1.0);
            feed(w, other(w, i), 0.95)
        },
        after: |w, i| {
            hand(w, i, 1.0);
            feed(w, other(w, i), 0.1)
        },
        choices: &[act(GIVE)],
    },
    Moment {
        name: "Stranger hungry",
        does: "gives food",
        fits: |w, i| grown(w, i) && other(w, i) != i && !w.akin(i, other(w, i)),
        before: |w, i| {
            hand(w, i, 1.0);
            feed(w, other(w, i), 0.95)
        },
        after: |w, i| {
            hand(w, i, 1.0);
            feed(w, other(w, i), 0.1)
        },
        choices: &[act(GIVE)],
    },
    Moment {
        name: "Stranger has food",
        does: "strikes, being hungry",
        fits: |w, i| grown(w, i) && other(w, i) != i && !w.akin(i, other(w, i)),
        before: |w, i| {
            feed(w, i, 0.25);
            hand(w, i, 0.0);
            hand(w, other(w, i), 0.0)
        },
        after: |w, i| {
            feed(w, i, 0.25);
            hand(w, i, 0.0);
            hand(w, other(w, i), 1.0)
        },
        choices: &[act(HIT)],
    },
    Moment {
        name: "Stranger armed",
        does: "strikes",
        fits: |w, i| grown(w, i) && other(w, i) != i && !w.akin(i, other(w, i)),
        before: |w, i| arm(w, other(w, i), 0.0),
        after: |w, i| arm(w, other(w, i), 1.0),
        choices: &[act(HIT)],
    },
    Moment {
        name: "Prey in reach, being hungry",
        does: "hunts",
        fits: |w, i| grown(w, i) && prey_near(w, i),
        before: |w, i| feed(w, i, 0.95),
        after: |w, i| feed(w, i, 0.25),
        choices: &[act(HUNT), ANIMAL],
    },
    Moment {
        // The season is told by how warm the days are, which is the same in early spring and in late
        // autumn, so high summer is set against the first weeks of winter.
        name: "Winter has begun",
        does: "takes food or puts it by, being full",
        fits: |w, i| grown(w, i) && w.within_reach(i, w.tile(i)).is_some(),
        before: |w, i| {
            feed(w, i, 0.95);
            w.tick = YEAR / 4
        },
        after: |w, i| {
            feed(w, i, 0.95);
            w.tick = YEAR * 13 / 20
        },
        choices: &[act(TAKE), act(LAY_BY)],
    },
    Moment {
        name: "Night falls in the cold, without a home",
        does: "builds",
        fits: |w, i| grown(w, i) && w.agents.home[i] < 0 && w.can_build(i, w.tile(i)),
        before: |w, i| {
            w.agents.tired[i] = 0.7;
            w.tick = YEAR / 4 + DAY / 4
        },
        after: |w, i| {
            w.agents.tired[i] = 0.7;
            w.tick = 3 * YEAR / 4 + DAY / 2
        },
        choices: &[act(BUILD)],
    },
    Moment {
        name: "Tired, with a home elsewhere",
        does: "goes home",
        fits: |w, i| grown(w, i) && away(w, i),
        before: |w, i| w.agents.tired[i] = 0.1,
        after: |w, i| w.agents.tired[i] = 0.9,
        choices: &[LIVE_AT],
    },
    Moment {
        name: "Badly hurt",
        does: "rests or sleeps",
        fits: |_, _| true,
        before: |w, i| w.agents.hurt[i] = 0.0,
        after: |w, i| w.agents.hurt[i] = 0.7,
        choices: &[act(SLEEP), 0],
    },
];

/// How likely a brain is to do the thing in question before and after the change, and how likely
/// somebody is who then takes any choice there is by lot. For each island where somebody could be
/// asked.
pub type Answers = Vec<[f64; 3]>;

/// Ticks between two moments, and people of an island who are asked in one.
const EVERY: i32 = 61;
const ASKED: usize = 2;

/// Puts every moment to people who live with the first of the brains, on so many islands, and asks
/// what each of the brains would do. One list of answers for each brain and moment.
pub fn ask(brains: &[Genome], islands: usize, seed: u64) -> Vec<Vec<Answers>> {
    let live = |k: usize| {
        let set = Settings { w: 64, h: 64, founders: 45, parts: (1 << PARTS.len()) - 1 };
        let customs = Customs { mind: WHOLE, frozen: true, ..Customs::default() };
        let mut p = Population::new(set, seed + k as u64, vec![stock::one(&brains[0])], customs);
        let mut sums = vec![[[0.0; 4]; MOMENTS.len()]; brains.len()];
        while p.world.tick < YEAR && p.world.alive() > 0 {
            p.tick();
            if p.world.tick % EVERY == 0 {
                MOMENTS.iter().enumerate().for_each(|(m, moment)| {
                    put(
                        &p,
                        moment,
                        brains,
                        &mut sums.iter_mut().map(|s| &mut s[m]).collect::<Vec<_>>(),
                    )
                });
            }
        }
        sums
    };
    let all: Vec<_> = (0..islands).into_par_iter().with_max_len(1).map(live).collect();
    let answers = |b: usize, m: usize| {
        let told = all.iter().map(|island| island[b][m]).filter(|s| s[3] > 0.0);
        told.map(|s| [0, 1, 2].map(|k| s[k] / s[3])).collect()
    };
    (0..brains.len()).map(|b| (0..MOMENTS.len()).map(|m| answers(b, m)).collect()).collect()
}

/// Puts a moment to some people of an island, and adds what each brain would do to its sums: the odds
/// before the change, those after it, those of drawing by lot, and how many were asked.
pub fn put(p: &Population, moment: &Moment, brains: &[Genome], sums: &mut [&mut [f64; 4]]) {
    let w = &p.world;
    let n = w.agents.len();
    let awake =
        |&i: &usize| w.agents.energy[i] > 0.0 && w.agents.asleep[i] <= 0 && !w.agents.carried[i];
    let start = w.tick as usize % n;
    let some = (start..n).chain(0..start).filter(awake).filter(|&i| (moment.fits)(w, i));
    for i in some.take(ASKED) {
        let [before, after] = [moment.before, moment.after].map(|change| {
            let mut copy = w.clone();
            change(&mut copy, i);
            copy
        });
        for (k, (genome, sum)) in brains.iter().zip(sums.iter_mut()).enumerate() {
            let own = k == 0 && p.brains[i].as_ref().is_some_and(|b| b.genome == *genome);
            let odds = |w: &World| {
                let all = p.leaning(w, i, (!own).then_some(genome));
                let these = moment.choices.iter().map(|&c| all[c]);
                let count = |all: &mut dyn Iterator<Item = f32>| all.filter(|&v| v > 0.0).count();
                let by_lot = count(&mut these.clone()) as f64 / count(&mut all.into_iter()) as f64;
                (these.sum::<f32>() as f64, by_lot)
            };
            let ((before, _), (after, by_lot)) = (odds(&before), odds(&after));
            sum.iter_mut().zip([before, after, by_lot, 1.0]).for_each(|(s, v)| *s += v);
        }
    }
}
