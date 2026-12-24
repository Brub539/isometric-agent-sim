//! Port of isosim/evolution/selection.py.

use crate::settings::TOURNAMENT;
use crate::simulation::World;

impl World {
    fn fitness(&self, i: usize) -> f64 {
        0.2 * self.age[i] as f64 + self.eaten[i]
    }

    fn tournament(&mut self, pool: &[usize]) -> usize {
        let mut best = pool[self.rng.below(pool.len())];
        for _ in 0..TOURNAMENT - 1 {
            let other = pool[self.rng.below(pool.len())];
            if self.fitness(other) > self.fitness(best) {
                best = other;
            }
        }
        best
    }

    fn roulette(&mut self, pool: &[usize]) -> usize {
        let total = pool.iter().fold(0.0, |t, &i| t + self.fitness(i));
        let mut mark = self.rng.unit() * total;
        for &i in pool {
            mark -= self.fitness(i);
            if mark < 0.0 {
                return i;
            }
        }
        pool[pool.len() - 1]
    }

    fn rank(&mut self, pool: &[usize]) -> usize {
        let n = pool.len();
        let mut mark = self.rng.unit() * (n * (n + 1) / 2) as f64;
        for k in 0..n {
            let b = self.fitness(pool[k]);
            let below = (0..n).filter(|&m| {
                let a = self.fitness(pool[m]);
                a < b || (a == b && m < k)
            });
            mark -= (1 + below.count()) as f64;
            if mark < 0.0 {
                return pool[k];
            }
        }
        pool[n - 1]
    }

    pub fn select(&mut self, pool: &[usize]) -> usize {
        match self.set.selection {
            0 => self.tournament(pool),
            1 => self.roulette(pool),
            2 => self.rank(pool),
            _ => pool[self.rng.below(pool.len())],
        }
    }
}
