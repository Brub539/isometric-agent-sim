//! When a training is over: not after so many steps, but when people no longer gain by it. Every so
//! often it is told how people fared on the islands that they learned from. As long as that rises,
//! learning goes on as it is. When it doesn't rise any more the steps get smaller, which brings some
//! more, and when even small steps bring nothing it ends (reduce on plateau).

/// Millions of steps between two looks.
pub const LOOK: f64 = 8.0;
/// Looks that are taken together, since one alone is mostly luck.
const TOGETHER: usize = 3;
/// It counts as a gain when people fared better than ever by this share, and after so many looks
/// without one the steps halve.
const GAIN: f64 = 0.03;
const WAIT: usize = 3;
/// How often they do before it ends.
const HALVINGS: i32 = 3;

/// What came of all looks so far. Told the same looks again it says the same, so a training that was
/// broken off can go on.
#[derive(Clone, Default, Debug)]
pub struct Patience {
    looks: Vec<f64>,
    best: f64,
    /// The look at which the steps halved or people last gained.
    since: usize,
    halved: i32,
}

impl Patience {
    pub fn tell(&mut self, fared: f64) {
        self.looks.push(fared);
        let n = self.looks.len();
        if n < TOGETHER {
            return;
        }
        let now = self.looks[n - TOGETHER..].iter().sum::<f64>() / TOGETHER as f64;
        if now > (1.0 + GAIN) * self.best {
            (self.best, self.since) = (now, n);
        } else if n - self.since >= WAIT {
            (self.halved, self.since) = (self.halved + 1, n);
        }
    }

    /// How large the steps are, next to the first ones.
    pub fn steps(&self) -> f32 {
        0.5f32.powi(self.halved.min(HALVINGS))
    }

    pub fn over(&self) -> bool {
        self.halved > HALVINGS
    }

    /// Millions of steps after which the next look is due, for a training that goes on after `done`. One
    /// that went on without looks has none to make up for: they would all fall on the same moment.
    pub fn next(&self, done: f64) -> f64 {
        let due = LOOK * (self.looks.len() + 1) as f64;
        if due > done {
            due
        } else {
            done + LOOK
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_on_while_people_gain_and_ends_when_smaller_steps_bring_nothing() {
        let mut p = Patience::default();
        for k in 0..20 {
            p.tell(1.0 + 0.1 * k as f64);
        }
        assert_eq!((p.steps(), p.over()), (1.0, false));
        let mut waited = 0;
        while !p.over() {
            p.tell(2.9);
            waited += 1;
        }
        // The mean of three still rises for a while.
        assert!((12..=15).contains(&waited), "{waited}");
        assert_eq!(p.steps(), 0.125);
    }

    #[test]
    fn a_training_that_had_no_looks_gets_its_first_one_in_time() {
        let mut p = Patience::default();
        assert_eq!((p.next(0.0), p.next(5.0), p.next(48.0)), (8.0, 8.0, 56.0));
        (0..3).for_each(|_| p.tell(1.0));
        assert_eq!((p.next(24.1), p.next(30.0)), (32.0, 32.0));
    }

    #[test]
    fn a_gain_through_smaller_steps_buys_time() {
        let mut p = Patience::default();
        (0..6).for_each(|_| p.tell(1.5));
        assert_eq!(p.steps(), 0.5);
        (0..4).for_each(|_| p.tell(1.7));
        assert_eq!(p.steps(), 0.5);
        p.tell(1.7);
        assert_eq!(p.steps(), 0.5);
        p.tell(1.7);
        assert_eq!(p.steps(), 0.25);
    }
}
