//! Whom an attack is aimed at, and what those who attack can tell about it.

use crate::constants::*;
use crate::simulation::World;
use crate::world::animals::{CHASING, FLEEING, TURNED};

/// By row and uid. To add another, like the door of a home, say here where it is, what it takes to win, and with which act it
/// is struck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Foe {
    Animal(usize, i32),
    Person(usize, i32),
}

impl World {
    pub fn foe_animal(&self, a: usize) -> Foe {
        Foe::Animal(a, self.animals.uid[a])
    }

    pub fn foe_person(&self, j: usize) -> Foe {
        Foe::Person(j, self.agents.uid[j])
    }

    /// Where it is, as long as it lives.
    pub fn foe_at(&self, foe: Foe) -> Option<(f64, f64)> {
        match foe {
            Foe::Animal(a, uid) => (self.animals.uid[a] == uid && self.animals.food[a] > 0.0).then(|| (self.animals.x[a], self.animals.y[a])),
            Foe::Person(j, uid) => (self.agents.uid[j] == uid && self.agents.energy[j] > 0.0).then(|| (self.agents.x[j], self.agents.y[j])),
        }
    }

    /// Does i see it?
    pub(super) fn sees_foe(&self, i: usize, foe: Foe) -> bool {
        let Some((x, y)) = self.foe_at(foe) else { return false };
        let seen = self.sees(i, x, y, self.sight());
        seen.is_some_and(|d2| !matches!(foe, Foe::Animal(a, _) if self.escapes_eye(a, d2)))
    }

    pub(super) fn foe_runs(&self, foe: Foe) -> bool {
        match foe {
            Foe::Animal(a, _) => self.animals.mode[a] == FLEEING,
            Foe::Person(..) => false,
        }
    }

    /// Does it come at somebody so heavily now that a step aside is of use?
    pub(super) fn can_be_dodged(&self, foe: Foe) -> bool {
        matches!(foe, Foe::Animal(a, _) if TURNS_BY[self.animals.kind[a] as usize] < 0.3 && self.animals.pause[a] <= 2)
    }

    /// Is it one that goes for people by itself, so that whoever has it near had better strike than wait?
    pub(super) fn prowls(&self, foe: Foe) -> bool {
        matches!(foe, Foe::Animal(a, _) if self.animals.kind[a] == HUNTER)
    }

    /// Wolves that are hurt leave people alone.
    pub(super) fn has_had_enough(&self, foe: Foe) -> bool {
        matches!(foe, Foe::Animal(a, _) if self.animals.kind[a] == HUNTER && self.animals.hurt[a] > WARY)
    }

    /// How many blows of i it would still take, and no less than a part of one.
    pub(super) fn blows_left(&self, i: usize, foe: Foe) -> f64 {
        match foe {
            Foe::Animal(a, _) => {
                let left = TOUGH[self.animals.kind[a] as usize] * self.grown(a) - self.animals.hurt[a];
                left / (STRIKE * self.pace_at(i, HUNTING) * self.power(i)).max(0.01)
            }
            Foe::Person(j, _) => (1.0 - self.agents.hurt[j]) / (BLOW * self.power(i)).max(0.01),
        }
    }

    /// What it, or its kind beside it, would do to those who strike it: wounds for every blow that doesn't fell it.
    pub(super) fn bite_of(&self, foe: Foe) -> f64 {
        match foe {
            Foe::Animal(a, _) => {
                let kind = self.animals.kind[a] as usize;
                let back = FIGHTS_BACK[kind] * self.grown(a);
                if !self.stands || !self.circle.on {
                    return back;
                }
                let (x, y) = (self.animals.x[a], self.animals.y[a]);
                let mut near = 0;
                self.game_near.each(x, y, COMES_FROM[kind], |b| {
                    near += (b != a && self.animals.kind[b] as usize == kind && self.animals.food[b] > 0.0 && self.animals.owner[b] < 0) as usize;
                });
                let others = if near + 1 >= STANDS_FROM[kind] { near.min(COME_AT_ONCE) } else { 0 };
                let own = (kind == BOAR as usize) as usize;
                back + (others + own) as f64 * self.circle.brave[kind] * GORES[kind]
            }
            Foe::Person(j, _) => BLOW * self.power(j),
        }
    }

    /// With which act it is struck. i has an eye for it from now on.
    pub(super) fn go_for(&mut self, i: usize, foe: Foe) -> u8 {
        match foe {
            Foe::Animal(_, uid) => {
                self.agents.stalks[i] = uid;
                HUNT
            }
            Foe::Person(_, uid) => {
                self.agents.meets[i] = uid;
                HIT
            }
        }
    }

    /// Would a blow of i now go to it, or an arrow?
    pub(super) fn can_reach(&mut self, i: usize, foe: Foe) -> Option<bool> {
        self.go_for(i, foe);
        match foe {
            Foe::Animal(a, _) => self.game(i).filter(|g| g.0 == a).map(|g| g.1),
            Foe::Person(j, _) => self.enemy(i).filter(|e| e.0 == j).map(|e| e.1),
        }
    }

    pub(super) fn odds_at(&self, i: usize, foe: Foe) -> f64 {
        match foe {
            Foe::Animal(a, _) => self.odds_at_animal(i, a),
            Foe::Person(j, _) => self.odds_at_person(i, j),
        }
    }

    /// Who is coming at i right now, and from how far: the nearest.
    pub(super) fn comes_at(&self, i: usize) -> Option<(Foe, f64)> {
        let (x, y) = (self.agents.x[i], self.agents.y[i]);
        let mut best: Option<(f64, Foe)> = None;
        let mut take = |far: f64, foe: Foe| {
            if far < SEES_IT_COME && best.is_none_or(|b| far < b.0) {
                best = Some((far, foe));
            }
        };
        self.game_near.each(x, y, SEES_IT_COME, |a| {
            let w = &self.animals;
            if w.food[a] > 0.0 && w.prey[a] == i as i32 && matches!(w.mode[a], TURNED | CHASING) {
                take(self.gap2(i, a).sqrt(), self.foe_animal(a));
            }
        });
        self.crowd.each(x, y, SEES_IT_COME, |j| {
            let a = &self.agents;
            if j != i && a.energy[j] > 0.0 && a.hits[j] == i as i32 && self.tick - a.hits_at[j] < STILL_AT_IT && a.hits_at[j] > 0 {
                take(self.apart2(i, j).sqrt(), self.foe_person(j));
            }
        });
        best.map(|(far, foe)| (foe, far))
    }
}
