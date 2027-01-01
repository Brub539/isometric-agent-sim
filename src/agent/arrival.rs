//! How people come to an island: once, in spring, in bands of a few families, each of which lands
//! somewhere else where there is water and something to eat. More land later only where
//! somebody lets them (`Population::more_land`).

use crate::constants::*;
use crate::simulation::World;

/// Tiles from the sea, and around a landing place, that count.
const SHORE: i32 = 3;
const AROUND_CAMP: i32 = 6;
/// Places that are looked at before choosing.
const LOOKED_AT: usize = 200;
/// People in a family, on average: a couple, their children, and sometimes the mother's mother.
const FAMILY: usize = 5;
/// Families in a band [real: bands of hunter-gatherers hold a few dozen people, Hill et al. 2011].
pub const BAND: usize = 6;
/// On a large map bare land can go on for longer than anybody walks for wood: how far around the place some has to
/// stand, and how much of it, in tiles full of trees, is as good as any.
const AROUND_WOOD: i32 = 14;
const WOOD_ENOUGH: f64 = 100.0;
/// Tiles between the landing places of two bands.
const APART: i32 = 20;
/// On a large map every second band lands beside the one before, no further off than this, so that each has
/// somebody to meet. The others look for a shore of their own, so far from everybody or on another isle.
const NEIGHBOURS: i32 = 40;
const OWN_SHORE: i32 = 60;

impl World {
    /// Lands about so many people.
    pub fn land_families(&mut self, people: usize) {
        if people == 0 {
            return;
        }
        let (mut camps, mut near): (Vec<usize>, _) = (vec![], vec![]);
        for k in 0..people.div_ceil(FAMILY) {
            if k % BAND == 0 {
                camps.push(self.landing_place(&camps));
                near = self.close_to(camps[camps.len() - 1]);
            }
            self.land_family(near[(3 * (k % BAND)).min(near.len() - 1)]);
        }
    }

    /// All dry land, the nearest to a tile first.
    fn close_to(&self, t: usize) -> Vec<usize> {
        let mut near: Vec<usize> = self.map.land.iter().map(|&n| n as usize).collect();
        near.sort_by_key(|&n| self.apart(t, n));
        near
    }

    /// Squared distance between two tiles.
    pub(crate) fn apart(&self, t: usize, n: usize) -> i32 {
        let ((x, y), (nx, ny)) = (self.map.grid.place(t), self.map.grid.place(n));
        (nx - x).pow(2) + (ny - y).pow(2)
    }

    /// The best of some places: by the sea, with fresh water at hand and the most food in reach, and
    /// far from where others landed.
    pub fn landing_place(&mut self, taken: &[usize]) -> usize {
        let grid = self.map.grid;
        let great = grid.w.min(grid.h) >= GREAT;
        let looks = if great { 3 * LOOKED_AT } else { LOOKED_AT };
        let mut best = (0.0, taken.first().copied().unwrap_or(self.map.land[0] as usize));
        for _ in 0..looks {
            let t = self.map.land[self.rng.below(self.map.land.len())] as usize;
            if taken.iter().any(|&camp| self.apart(t, camp) < APART * APART) {
                continue;
            }
            let fits = !great || self.lands_well(t, taken);
            let (x, y) = grid.place(t);
            let (mut sea, mut water, mut food) = (false, 0.0, 0.0);
            for dy in -AROUND_CAMP..=AROUND_CAMP {
                for dx in -AROUND_CAMP..=AROUND_CAMP {
                    let Some(n) = grid.tile(x + dx, y + dy) else { continue };
                    let near = dx.abs().max(dy.abs()) <= SHORE;
                    sea |= near && self.map.kind[n] == SEA;
                    water += (near && self.tiles.wet[n]) as u8 as f64;
                    let plant = self.tiles.plant_at[n];
                    food += if plant >= 0 { self.food_on(plant as usize) } else { 0.0 };
                }
            }
            let fits = if fits { 1.0 } else { 0.1 };
            let wood = if great { 0.1 + 0.9 * (self.wood_around(t) / WOOD_ENOUGH).min(1.0) } else { 1.0 };
            let score = food * f64::min(water / 3.0, 1.0) * if sea { 1.0 } else { 0.3 } * fits * wood;
            if score > best.0 {
                best = (score, t);
            }
        }
        best.1
    }

    /// Tiles full of trees in reach of a camp on tile t, on ground that one can walk to it from.
    fn wood_around(&self, t: usize) -> f64 {
        let (x, y) = self.map.grid.place(t);
        let reach = -AROUND_WOOD..=AROUND_WOOD;
        reach
            .clone()
            .flat_map(|dy| reach.clone().filter_map(move |dx| self.map.grid.tile(x + dx, y + dy)))
            .filter(|&n| self.map.isle[n] == self.map.isle[t])
            .map(|n| self.tiles.trees[n])
            .sum()
    }

    /// Does tile t suit the next band on a large map, with the others where they are?
    fn lands_well(&self, t: usize, taken: &[usize]) -> bool {
        let same_isle = |camp: usize| self.map.isle[camp] == self.map.isle[t];
        match taken {
            [.., last] if taken.len() % 2 == 1 => {
                same_isle(*last) && self.apart(t, *last) <= NEIGHBOURS * NEIGHBOURS
            }
            _ => !taken.iter().any(|&c| same_isle(c) && self.apart(t, c) < OWN_SHORE * OWN_SHORE),
        }
    }

    fn land_family(&mut self, t: usize) {
        let years = |world: &mut Self, from: i32, to: i32| {
            from * LIFE_YEAR + world.rng.below(((to - from) * LIFE_YEAR) as usize) as i32
        };
        let age = years(self, 18, 36);
        let (genes, partner) = (self.founder_genes(), self.founder_genes());
        self.next_house += 1;
        let mother = self.enter(t, age, genes, Some(true));
        if self.rng.unit() < 0.4 {
            let elder = years(self, 17, 28) + age;
            let genes = self.founder_genes();
            let grandmother = self.enter(t, elder, genes, Some(true));
            self.agents.genes[mother] = self.mix(&genes, &partner);
            self.set_parents(mother, grandmother, None);
        }
        let elder = years(self, 0, 8) + age;
        let father = self.enter(t, elder, partner, Some(false));
        let mut child = years(self, 1, 4);
        while child < age - 16 * LIFE_YEAR {
            let genes = self.mix(&self.agents.genes[mother].clone(), &partner);
            let row = self.enter(t, child, genes, None);
            self.set_parents(row, mother, Some(father));
            child += years(self, 3, 7);
        }
    }

    fn set_parents(&mut self, child: usize, mother: usize, father: Option<usize>) {
        let a = &mut self.agents;
        (a.mother[child], a.mother_row[child]) = (a.uid[mother], mother as i32);
        if let Some(father) = father {
            (a.father[child], a.father_row[child]) = (a.uid[father], father as i32);
        }
        a.line[child] = a.line[mother];
        a.generation[child] = a.generation[mother] + 1;
    }

    /// Someone of this age steps onto tile t. Returns the row.
    fn enter(
        &mut self,
        t: usize,
        age: i32,
        genes: super::genes::Genes,
        female: Option<bool>,
    ) -> usize {
        let c = self.agents.push();
        self.embody(c, self.map.grid.centre(t), age, genes);
        self.agents.female[c] = female.unwrap_or(self.agents.female[c]);
        self.agents.line[c] = self.agents.uid[c];
        self.agents.house[c] = self.next_house - 1;
        self.agents.water[c] = ARRIVE_THIRSTY;
        c
    }
}
