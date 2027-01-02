//! An attack: who goes for whom or what, how they set about it, and what each of them does from one moment to the next.
//! It is not about animals alone. A hunt uses it, and guards, raids and sieges can: they say whom they go for, call
//! `begin_attack`, and ask `next_in_attack` what comes next.
//!
//! To set out, and to go along, is for people to choose. The course is laid down here, and it is made of small
//! decisions that each of them takes by what it sees, its wounds and its character: strike, hold, step aside, help, call it
//! off. Whether a blow lands and what it does is never decided here: that is up to the world, as for any other blow.

pub mod course;
pub mod foe;
pub mod moves;

use crate::constants::*;
use crate::simulation::World;
pub use foe::Foe;

/// How far an attack has come.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Those who were called come, and each goes to its own side of it. Nobody strikes yet.
    Gathers,
    Fights,
    /// It runs, and they go after it.
    Follows,
}

/// How one ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Won,
    GotAway,
    /// Too strong for those who are there.
    CalledOff,
    /// Nobody is left at it.
    Left,
    /// It came for them, and has had enough.
    DrivenOff,
}

/// What somebody is there for, by what it has in its hands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    Strikes,
    /// Keeps away and shoots.
    Shoots,
    /// Stands where it would run to.
    Blocks,
}

/// What somebody did last, for whoever watches and counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Move {
    Comes,
    Waits,
    Closes,
    Strikes,
    Shoots,
    /// Stands behind its shield.
    Holds,
    StepsAside,
    /// Gets out of reach of its hooves before the first blow.
    StepsBack,
    Helps,
    GoesAfter,
    BreaksOff,
}
pub const MOVES: usize = 11;
pub const ENDS: usize = 5;

#[derive(Clone, Copy, Debug)]
pub struct Fighter {
    pub row: usize,
    pub uid: i32,
    pub role: Role,
    pub post: (f64, f64),
    pub there: bool,
    pub last: Move,
}

#[derive(Clone, Debug)]
pub struct Attack {
    pub foe: Foe,
    /// Who called the others.
    pub leader: i32,
    pub step: Step,
    pub since: i32,
    pub step_since: i32,
    pub fighters: Vec<Fighter>,
    /// Where any of them saw it last, and when. What one sees all know.
    pub seen: (f64, f64),
    pub seen_at: i32,
    /// When somebody struck last, or the attack began.
    pub struck_at: i32,
    /// How many would do, as far as whoever called could tell.
    pub needs: usize,
    /// Did it begin because the animal came at somebody? Then it is over when that leaves them be.
    pub defends: bool,
}

/// In `agents.attack` beside the rows of `attacks`.
pub const NO_ATTACK: i32 = -1;
pub const LOST: i32 = -2;

impl World {
    /// The attack that i takes part in.
    pub fn attack_of(&self, i: usize) -> Option<usize> {
        let q = usize::try_from(self.agents.attack[i]).ok()?;
        let on = self.attacks.get(q)?.as_ref()?;
        on.fighters.iter().any(|f| f.row == i && f.uid == self.agents.uid[i]).then_some(q)
    }

    /// Is i one of several who fight together?
    pub fn fights_beside(&self, i: usize) -> usize {
        self.attack_of(i).map_or(0, |q| self.attacks[q].as_ref().unwrap().fighters.len() - 1)
    }

    /// How hurt i can be before it has had enough: the bold stand more.
    pub(crate) fn nerve(&self, i: usize) -> f64 {
        between(NERVE, self.agents.bold[i])
    }
}
