//! the hidden facts of an island.

use super::terrain::sides;
use crate::rng::Rng;
use crate::settings::*;
use crate::simulation::World;

#[derive(Default)]
pub struct Facts {
    pub nature: Vec<u8>,
    pub rhythm: Vec<u8>,
    pub treat: Vec<u8>,
    pub tinder: u8,
    pub animal_look: Vec<u8>,
    pub animal_cry: Vec<u8>,
    pub lasting: Vec<bool>,
    pub dry: Vec<bool>,
    /// For each tile, the next one on the shortest way to fresh water that never dries, or -1.
    pub oasis: Vec<i32>,
}

fn deal(rng: &mut Rng, n: usize) -> Vec<u8> {
    let mut cards: Vec<u8> = (0..n as u8).collect();
    for k in (1..n).rev() {
        let j = rng.below(k + 1);
        cards.swap(k, j);
    }
    cards
}

fn swap<T>(rng: &mut Rng, facts: &mut [T]) {
    let a = rng.below(facts.len());
    let b = rng.below(facts.len());
    facts.swap(a, b);
}

impl World {
    pub fn draw_facts(&mut self) {
        let rng = &mut self.rng;
        let (mut nature, mut rhythm) = (deal(rng, LOOKS), deal(rng, LOOKS));
        let (mut looks, mut cries) = (deal(rng, 4), deal(rng, 4));
        let mut lasting: Vec<bool> = (0..self.map.bodies).map(|_| rng.unit() < 0.5).collect();
        let mut treat: Vec<u8> = deal(rng, LOOKS).iter().map(|k| k / 2).collect();
        let mut tinder = [SAND, GRASS, FOREST, MARSH][rng.below(4)];
        let mut size = vec![0; self.map.bodies];
        self.map.body.iter().filter(|&&b| b >= 0).for_each(|&b| size[b as usize] += 1);
        if !self.set.has(SHUFFLED_PLANTS) {
            nature = (0..LOOKS as u8).collect();
            treat = (0..LOOKS as u8).map(|k| k / 2).collect();
            tinder = GRASS;
        }
        if !self.set.has(SHUFFLED_ANIMALS) {
            (looks, cries) = (vec![0, 1, 2, 3], vec![0, 1, 2, 3]);
        }
        if !self.set.has(SHUFFLED_PLACES) {
            rhythm = (0..LOOKS as u8).collect();
            lasting = size.iter().map(|&n| n >= 5).collect();
        }
        if self.map.bodies > 0 && !lasting.contains(&true) {
            let most = *size.iter().max().unwrap();
            lasting[size.iter().position(|&n| n == most).unwrap()] = true;
        }
        self.facts = Facts {
            nature, rhythm, treat, tinder, animal_look: looks, animal_cry: cries, lasting,
            dry: vec![false; self.map.bodies], oasis: vec![],
        };
        self.find_oases();
    }

    fn find_oases(&mut self) {
        let (w, h) = (self.set.w, self.set.h);
        let mut near = vec![-1; w * h];
        let lasts = |t: usize| self.map.kind[t] == FRESH && self.facts.lasting[self.map.body[t] as usize];
        let mut ring: Vec<usize> = (0..w * h).filter(|&t| lasts(t)).collect();
        ring.iter().for_each(|&t| near[t] = t as i32);
        while !ring.is_empty() {
            let mut out = vec![];
            for t in ring {
                sides(w, h, t, |n| {
                    let climb = self.map.level[n] as i32 - self.map.level[t] as i32;
                    if near[n] < 0 && climb.abs() <= MAX_STEP {
                        near[n] = t as i32;
                        out.push(n);
                    }
                });
            }
            ring = out;
        }
        self.facts.oasis = near;
    }

    pub fn drift_facts(&mut self) {
        if self.rng.unit() < 1.0 / FACTS_HOLD as f64 {
            let which = self.rng.below(4);
            if which < 2 {
                if self.set.has(SHUFFLED_PLANTS) {
                    swap(&mut self.rng, if which == 0 { &mut self.facts.nature } else { &mut self.facts.treat });
                }
            } else if which == 2 {
                if self.set.has(SHUFFLED_PLACES) {
                    swap(&mut self.rng, &mut self.facts.rhythm);
                    if self.map.bodies > 0 {
                        swap(&mut self.rng, &mut self.facts.lasting);
                        self.find_oases();
                    }
                }
            } else if self.set.has(SHUFFLED_ANIMALS) {
                swap(&mut self.rng, &mut self.facts.animal_look);
                swap(&mut self.rng, &mut self.facts.animal_cry);
            }
        }
        if self.tick % 40 == 0 {
            let low = self.wetness() < DRY_BELOW;
            let mut changed = false;
            for b in 0..self.map.bodies {
                let dry = low && !self.facts.lasting[b];
                changed |= dry != self.facts.dry[b];
                self.facts.dry[b] = dry;
            }
            if changed {
                self.settle_water();
            }
        }
    }

    /// Notes for every fresh-water tile whether it holds water now.
    fn settle_water(&mut self) {
        for t in 0..self.tiles.wet.len() {
            if self.map.kind[t] == FRESH {
                self.tiles.wet[t] = !self.facts.dry[self.map.body[t] as usize];
                self.mark(t);
                self.grounds.flood(self.set.w, self.set.h, t, self.tiles.wet[t]);
            }
        }
    }

    pub fn begin_water(&mut self) {
        self.settle_water();
    }

    pub fn fire_near(&self, px: f64, py: f64) -> bool {
        let (x0, y0, r) = (px as i32, py as i32, FIRE_REACH as i32 + 1);
        let (w, h) = (self.set.w as i32, self.set.h as i32);
        for y in (y0 - r).max(0)..(y0 + r + 1).min(h) {
            for x in (x0 - r).max(0)..(x0 + r + 1).min(w) {
                if self.tiles.hearth[(y * w + x) as usize] > 0 {
                    let (ex, ey) = (x as f64 + 0.5 - px, y as f64 + 0.5 - py);
                    if ex * ex + ey * ey <= FIRE_REACH * FIRE_REACH {
                        return true;
                    }
                }
            }
        }
        false
    }
}
