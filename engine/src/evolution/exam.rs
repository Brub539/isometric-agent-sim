//! An exam: how brains fare on islands that nobody has trained or been chosen on. The dead are replaced by newcomers
//! with brains from the same stock, so the numbers are about the stock and not about who is left.

use rayon::prelude::*;

use super::population::{Creature, Customs, Population};
use crate::settings::*;
use crate::world::Kind;

pub const SKILLS: [&str; 7] = ["poison", "tools", "fire", "farming", "gifts", "fighting", "homes"];

/// Counts over all lives on some islands.
#[derive(Clone, Default, Debug)]
pub struct Marks {
    pub ticks: f64,
    pub lives: f64,
    pub deaths: [f64; CAUSES],
    /// For each skill, how often it was called for, and how often it was there.
    pub asked: [f64; 7],
    pub met: [f64; 7],
}

impl Marks {
    pub fn life(&self) -> f64 {
        self.ticks / self.lives.max(1.0)
    }

    /// How far a skill is in use, from 0 to 1.
    pub fn uses(&self, k: usize) -> f64 {
        self.met[k] / self.asked[k].max(1.0)
    }

    pub fn add(&mut self, o: &Marks) {
        self.ticks += o.ticks;
        self.lives += o.lives;
        self.deaths.iter_mut().zip(&o.deaths).for_each(|(a, b)| *a += b);
        self.asked.iter_mut().zip(&o.asked).for_each(|(a, b)| *a += b);
        self.met.iter_mut().zip(&o.met).for_each(|(a, b)| *a += b);
    }

    fn see(&mut self, k: usize, asked: bool, met: bool) {
        self.asked[k] += asked as u8 as f64;
        self.met[k] += (asked && met) as u8 as f64;
    }

    /// Looks at everyone once. Chance alone does each act now and then, so what counts is what came of it: a sharp tool
    /// at hand, a fire or a roof in the cold.
    fn look(&mut self, p: &Population) {
        let (w, lit) = (&p.world, p.world.light());
        for i in (0..w.agents.len()).filter(|&i| w.agents.energy[i] > 0.0 && w.agents.age[i] >= ADULT) {
            let t = w.tile(i);
            let cold = w.air(t, lit) < w.critical(i) - 5.0;
            self.ticks += 1.0;
            self.see(0, true, w.agents.poison[i] < 0.2);
            self.see(1, true, w.agents.tool[i] >= 0.5);
            self.see(2, cold, w.fire_near(w.agents.x[i], w.agents.y[i]));
            self.see(6, cold, w.roof(t) >= 1.0);
        }
    }

    /// Counts what only happens now and then: deaths, gifts to the hungry, and robberies that paid.
    fn count(&mut self, p: &Population) {
        let a = &p.world.agents;
        for (i, &why) in a.died.iter().enumerate().filter(|(_, &why)| why != LIVING) {
            self.lives += 1.0;
            self.deaths[why as usize] += 1.0;
            let _ = i;
        }
        self.met[4] += p.world.events.iter().filter(|e| e.kind == Kind::Gave).count() as f64;
        self.met[5] += p.world.events.iter().filter(|e| e.kind == Kind::Robbed).count() as f64;
    }
}

pub fn exam(set: Settings, stock: &[Creature], customs: Customs, islands: usize, ticks: usize, seed: u64) -> Vec<Marks> {
    let customs = Customs { frozen: true, head_start: false, ..customs };
    let sit = |k: usize| {
        let mut p = Population::new(set, seed + k as u64, stock.to_vec(), customs);
        p.world.tick = (k as i32 * YEAR) / islands as i32;
        let mut m = Marks::default();
        let mut eaten = (0.0, 0.0);
        for _ in 0..ticks {
            let before: Vec<(f64, f64)> = p.world.agents.crops.iter().copied().zip(p.world.agents.picked.iter().copied()).collect();
            p.tick();
            m.look(&p);
            m.count(&p);
            for (i, b) in before.iter().enumerate() {
                eaten.0 += (p.world.agents.crops[i] - b.0).max(0.0);
                eaten.1 += (p.world.agents.picked[i] - b.1).max(0.0);
            }
        }
        (m.met[3], m.asked[3]) = eaten;
        // One gift or robbery in each life counts as full use.
        (m.asked[4], m.asked[5]) = (m.lives, m.lives);
        m
    };
    (0..islands).into_par_iter().map(sit).collect()
}
