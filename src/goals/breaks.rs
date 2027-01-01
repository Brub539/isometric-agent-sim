//! What makes people look up from what they are at. It never says what to do then: that is up to them, and
//! to go on is one of the choices.

use super::*;

/// How bad things are, in steps. Each is noted when one thinks, and one thinks again when one of them is
/// worse than it was.
const HUNGER: [f64; 3] = [0.6, 0.35, 0.15];
const DRY: [f64; 3] = [0.5, 0.25, 0.08];
const CHILLED: [f64; 2] = [36.2, 35.0];
const WORN_OUT: [f64; 2] = [0.6, 0.85];
const POISONED_BY: [f64; 2] = [0.15, 0.5];
const WOUNDS: [f64; 3] = [0.15, 0.35, 0.6];
const CRIES: [f64; 2] = [0.3, 0.7];
/// Three bits for each.
const NEEDS: usize = 6;
const FROM_HERE: u32 = 3 * NEEDS as u32;
/// Where the bits begin that are looked at only now and then.
const ALARMS: u32 = 22;
/// A wound that nobody overlooks. The kick of a deer is less.
const BLOW_FELT: f64 = 0.08;

/// How many of these steps have been taken, downwards or upwards.
fn below(steps: &[f64], v: f64) -> u32 {
    steps.iter().filter(|&&s| v < s).count() as u32
}
fn above(steps: &[f64], v: f64) -> u32 {
    steps.iter().filter(|&&s| v > s).count() as u32
}

impl World {
    /// Everything that could stir i, packed.
    fn minds_now(&self, i: usize) -> u32 {
        let a = &self.agents;
        let needs = [
            below(&HUNGER, (a.energy[i] + a.broth[i]) / a.cap[i]),
            below(&DRY, a.water[i] / WATER_FULL),
            below(&CHILLED, a.core[i]),
            above(&WORN_OUT, a.tired[i]),
            above(&POISONED_BY, a.poison[i]),
            above(&WOUNDS, a.hurt[i]),
        ];
        let packed = needs.iter().enumerate().fold(0, |sum, (k, n)| sum | n << (3 * k));
        let dark = (self.light() < 0.05) as u32;
        let storm = (self.weather[0] > 0) as u32;
        packed | dark << FROM_HERE | storm << (FROM_HERE + 1)
    }

    /// How loud the own children of i cry within earshot, in steps.
    fn cry(&self, i: usize) -> u32 {
        if self.agents.children[i] == 0 && self.agents.age[i] < ADULT {
            return 0;
        }
        let mut most = 0.0f32;
        self.crowd.each(self.agents.x[i], self.agents.y[i], SIGHT as f64, |j| {
            if self.parent_of(i, j) {
                most = most.max(self.cries(j));
            }
        });
        above(&CRIES, most as f64)
    }

    /// Is a hunter so near that i takes fright?
    fn frightened(&self, i: usize) -> bool {
        let reach = between(FRIGHT, self.agents.bold[i]).min(self.sight());
        let mut there = false;
        self.game_near.each(self.agents.x[i], self.agents.y[i], reach, |a| {
            let live = self.animals.kind[a] == HUNTER && self.animals.food[a] > 0.0;
            there |= live && self.gap2(i, a) <= reach * reach;
        });
        there && !self.safe(i, false)
    }

    /// The bits that are looked at only now and then.
    fn alarms_now(&self, i: usize) -> u32 {
        let home = usize::try_from(self.agents.home[i]).ok().and_then(|t| self.home_on(t));
        let raided = home.is_some_and(|h| {
            let (hx, hy) = self.map.grid.centre(self.homes.tile[h] as usize);
            self.raided(h) && (hx - self.agents.x[i]).hypot(hy - self.agents.y[i]) <= EARSHOT
        });
        self.frightened(i) as u32 | (raided as u32) << 1 | self.cry(i) << 2 | (self.trespassed(i) as u32) << 4
    }

    /// i has thought about how things are.
    pub fn settle_mind(&mut self, i: usize, why: u8) {
        self.agents.minds[i] = self.minds_now(i) | self.alarms_now(i) << ALARMS;
        (self.agents.goal_asked[i], self.agents.goal_why[i]) = (self.tick, why);
        self.agents.got_on[i] = self.tick;
    }

    /// Why i looks up from what it is at in this tick, if it does.
    pub fn stirred(&mut self, i: usize) -> Option<u8> {
        let a = &self.agents;
        if a.hurt[i] > a.felt[i] + BLOW_FELT || a.harmed[i] >= 0 || a.robbed_by[i] >= 0 && a.vexed[i] {
            return Some(STARTLED);
        }
        if a.ordered[i] {
            let dying = a.energy[i] < 0.1 * a.cap[i] || a.water[i] <= 0.0 || a.hurt[i] > 0.6;
            return dying.then_some(IN_NEED);
        }
        let (was, now) = (a.minds[i], self.minds_now(i));
        let mut eased = was;
        for k in 0..NEEDS {
            let (old, new) = (was >> (3 * k) & 7, now >> (3 * k) & 7);
            if new > old {
                return Some(IN_NEED);
            }
            // What got better can get worse again.
            eased = eased & !(7 << (3 * k)) | new << (3 * k);
        }
        self.agents.minds[i] = eased;
        if (was ^ now) >> FROM_HERE & 3 != 0 {
            return Some(NEW_HOUR);
        }
        if (self.tick + i as i32) % LOOKS_UP == 0 {
            let (old, new) = (was >> ALARMS, self.alarms_now(i));
            if new & !old & 0b10011 != 0 {
                return Some(STARTLED);
            }
            if new >> 2 & 3 > old >> 2 & 3 {
                return Some(CALLED);
            }
            self.agents.minds[i] = self.agents.minds[i] & ((1 << ALARMS) - 1) | new << ALARMS;
        }
        if self.is_called(i) {
            return Some(CALLED);
        }
        let a = &self.agents;
        // Nobody is restless who sees the work grow under their hands.
        (self.tick - a.got_on[i] >= self.sticks_to(i)).then_some(RESTLESS)
    }

    /// Did somebody just give to i, or does somebody court it who was not courting before?
    fn is_called(&self, i: usize) -> bool {
        let a = &self.agents;
        let courted = usize::try_from(a.mate[i]).is_ok_and(|j| {
            let near = self.apart2(i, j) <= MATE_REACH * MATE_REACH;
            near && a.wants[j] == WOOING - 1 && a.meets[j] == a.uid[i] && a.goal[i] != COURT
        });
        courted || a.helped[i] >= 0
    }

    /// Ticks for which i stays with something before it asks itself whether to go on.
    fn sticks_to(&self, i: usize) -> i32 {
        let a = &self.agents;
        let long = between(PATIENCE, a.patient[i]);
        let long = match a.goal[i] {
            NAP => return i32::MAX,
            IDLE | VISIT => long * LINGERS,
            ATTACK | RAID => long * FIGHTS_ON,
            _ => long,
        };
        long as i32
    }
}
