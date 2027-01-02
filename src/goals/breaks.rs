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
/// Nor a smell of the dead like this.
const SMELT_FROM: f64 = 0.2;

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

    /// Is a hunter so near that i takes fright, or an animal that has turned on people?
    fn frightened(&self, i: usize) -> bool {
        // Whoever was sent goes on until one is really close.
        let bold = if self.miners && self.agents.sent[i] { 1.0 } else { self.agents.bold[i] };
        let own = between(FRIGHT, bold).min(self.sight());
        let reach = if self.tick - self.agents.cried_at[i] < CRY_RINGS { own.max(HEARS_A_CRY) } else { own };
        // One that lies full in the grass, or that is after a deer, is no reason to drop what the village waits for.
        let held = self.is_held(i);
        let mut there = false;
        self.game_near.each(self.agents.x[i], self.agents.y[i], reach, |a| {
            let live = self.is_dangerous(a) && self.animals.food[a] > 0.0;
            there |= live && self.gap2(i, a) <= reach * reach && (!held || self.is_after_people(a));
        });
        there && !self.safe(i, false)
    }

    /// Does i see a home burn, or smoke over its own or over the store of its village?
    fn sees_fire(&self, i: usize) -> bool {
        if !self.has_buckets || self.blazes.is_empty() {
            return false;
        }
        let here = self.tile(i);
        let theirs = |t: usize| self.agents.home[i] == t as i32 || self.village_of(i).is_some_and(|v| self.villages.tile[v] as usize == t);
        self.blazes.iter().any(|&b| {
            let t = self.heart(b as usize);
            self.tiles.home[t] >= 0 && {
                let far = self.gap_to(i, t);
                far <= self.sight() && self.clear_view(here, t) || far <= SMOKE_SEEN && theirs(t)
            }
        })
    }

    /// The bits that are looked at only now and then.
    fn alarms_now(&self, i: usize) -> u32 {
        if self.is_below(i) {
            return 0;
        }
        let home = usize::try_from(self.agents.home[i]).ok().and_then(|t| self.home_on(t));
        let raided = home.is_some_and(|h| {
            let (hx, hy) = self.map.grid.centre(self.homes.tile[h] as usize);
            self.raided(h) && (hx - self.agents.x[i]).hypot(hy - self.agents.y[i]) <= EARSHOT
        });
        // From a boat under way one sees hunters and strangers ashore, and neither comes nearer.
        let under_way = self.aboard(i).is_some_and(|b| !self.boats.tied[b]);
        (!under_way && self.frightened(i)) as u32 | (raided as u32) << 1 | self.cry(i) << 2 | ((!under_way && self.trespassed(i)) as u32) << 4 | (self.sees_fire(i) as u32) << 5
            | ((self.tiles.reek[self.tile(i)] > SMELT_FROM) as u32) << 6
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
        // Somebody who helps itself in one's field is no reason to leave a chore half done.
        // Whoever was sent to the mine stays at it, but for real danger.
        let (sent, duty) = (self.miners && a.sent[i], self.is_on_duty(i));
        let stays = sent || duty;
        if a.attack[i] < 0 && a.hurt[i] > a.felt[i] + BLOW_FELT || a.harmed[i] >= 0 || a.robbed_by[i] >= 0 && a.vexed[i] && !stays && !self.keeps_up(i) && !self.is_held(i) {
            if sent && !self.is_below(i) {
                self.beset(i);
            }
            self.startled[0] += (self.agents.job[i] >= 0) as u32;
            return Some(STARTLED);
        }
        if a.ordered[i] {
            let bears = a.bears[i] >= 0 && self.is_below(i);
            let [food, water] = if bears { TURNS_BACK } else { [0.1, 0.0] };
            let dying = a.energy[i] < food * a.cap[i] || a.water[i] <= water * WATER_FULL || a.hurt[i] > 0.6;
            return dying.then_some(IN_NEED);
        }
        // Whoever has begun to see to the dead brings that to an end, unless their own need is great.
        if matches!(a.goal[i], BURY | BURY_IN_BEAST | CARRY_OFF) || self.drives && (a.goal[i] == DRIVE && a.plan[i] != -1 || self.has_on_rope(i)) {
            let need = a.energy[i] < 0.3 * a.cap[i] || a.water[i] < 0.15 * WATER_FULL || a.hurt[i] > 0.35 || a.core[i] < CHILLED[1];
            return if need { Some(IN_NEED) } else { (self.cry(i) > 1).then_some(CALLED) };
        }
        // In an attack wounds and fright are weighed from one moment to the next: see attack/moves.rs.
        if a.attack[i] >= 0 {
            let need = a.energy[i] < 0.2 * a.cap[i] || a.water[i] < 0.15 * WATER_FULL || a.core[i] < CHILLED[1];
            return need.then_some(IN_NEED);
        }
        // A chore is soon done, and half done it is no use to anybody: whoever keeps the village in order brings one to an end before
        // it eats or drinks, and looks up only at danger and at a child that cries hard.
        if self.keeps_up(i) {
            let need = (a.energy[i] + a.broth[i]) < HUNGER[1] * a.cap[i] || a.water[i] < DRY[1] * WATER_FULL || a.core[i] < CHILLED[1] || a.tired[i] > WORN_OUT[1];
            if need {
                return Some(IN_NEED);
            }
            if (self.tick + i as i32) % LOOKS_UP == 0 {
                let (old, new) = (a.minds[i] >> ALARMS, self.alarms_now(i));
                if new & !old & 0b0100011 != 0 {
                    self.startled[1 + (new & !old & 0b0100011).trailing_zeros() as usize] += 1;
                    return Some(STARTLED);
                }
                self.agents.minds[i] = self.agents.minds[i] & ((1 << ALARMS) - 1) | new << ALARMS;
                if new >> 2 & 3 > 1 && new >> 2 & 3 > old >> 2 & 3 {
                    return Some(CALLED);
                }
            }
            if self.is_called(i) {
                return Some(CALLED);
            }
            // Nor does anybody go on with it in the dark or in a storm, when hunters are about.
            if self.minds_now(i) & !self.agents.minds[i] & 3 << FROM_HERE != 0 {
                return Some(NEW_HOUR);
            }
            return (self.tick - self.agents.got_on[i] >= self.sticks_to(i)).then_some(RESTLESS);
        }
        let (was, now) = (a.minds[i], self.minds_now(i));
        let mut eased = was;
        // Nobody gets up from a meal or from work because something begins to pinch: that waits until this is done. Cold does
        // not, and whoever feels sick stops eating: those who ate on died of it.
        let at_table = matches!(a.goal[i], MEAL | WATER | COLLECT);
        let at_work = self.steady && self.is_at_work(i);
        let held = self.is_held(i);
        let digs = matches!(a.goal[i], MINE | SHORE_UP | LAY_TRACK);
        let steady = self.steady;
        let waits = |k: usize, new: u32| new == 1 && steady && (at_table && matches!(k, 0 | 1 | 3 | 5) || at_work && k == 5 || held && k == 3);
        // Only thirst is heeded in time by whoever guards, or is still on the way: it kills within a day.
        // And whoever has coal or ore on its shoulder for the smithy brings it there first.
        let laden = duty && a.goal[i] == SMITH && a.load[i] >= 0.5 && (a.coal[i] || a.ore[i]);
        let thirsts = stays && !laden && (a.goal[i] == GUARD || !self.is_below(i));
        // So does whoever has ore in its cart, out of the mine or to the store.
        let brings = self.brings_a_cart(i);
        for k in 0..NEEDS {
            let (old, new) = (was >> (3 * k) & 7, now >> (3 * k) & 7);
            // Whoever was sent somewhere does not turn back at the first pang.
            if new > old && waits(k, new) {
                continue;
            }
            if new > old && brings && new < 3 {
                self.heads_out(i);
                continue;
            }
            if new > old && (new > 1 || !(self.agents.sent[i] || duty) || k == 1 && thirsts) {
                return Some(IN_NEED);
            }
            // What got better can get worse again.
            eased = eased & !(7 << (3 * k)) | new << (3 * k);
        }
        self.agents.minds[i] = eased;
        // Whoever was sent leaves off when it gets dark, and lets the weather be weather. So does whoever is at work for the village, and
        // what it bears it brings where it goes before the night.
        let bears = held && matches!(self.agents.goal[i], CARRY | BRING_WATER);
        let hour = if bears { 0 } else if stays || held { now & !was & 1 << FROM_HERE } else { (was ^ now) & 3 << FROM_HERE };
        if hour != 0 && brings {
            self.heads_out(i);
        } else if hour != 0 && !laden {
            return Some(NEW_HOUR);
        }
        if (self.tick + i as i32) % LOOKS_UP == 0 && !self.is_below(i) {
            let (old, new) = (was >> ALARMS, self.alarms_now(i));
            // Strangers on their land and a smell of the dead don't stop those who are at work: that waits until the step is done.
            let heeds = if stays || self.has_chores && self.is_at_work(i) || self.steady && (at_table || digs) { 0b0100011 } else { 0b1110011 };
            if new & !old & heeds != 0 {
                let what = (new & !old & heeds).trailing_zeros() as usize;
                if sent && what == 0 {
                    self.beset(i);
                }
                self.startled[1 + what] += (self.agents.job[i] >= 0) as u32;
                return Some(STARTLED);
            }
            if new >> 2 & 3 > old >> 2 & 3 && !(held && new >> 2 & 3 == 1) {
                return Some(CALLED);
            }
            self.agents.minds[i] = self.agents.minds[i] & ((1 << ALARMS) - 1) | new << ALARMS;
        }
        if self.is_called(i) || self.is_warned(i) || self.is_hailed(i) {
            return Some(CALLED);
        }
        let a = &self.agents;
        // Nobody is restless who sees the work grow under their hands.
        (self.tick - a.got_on[i] >= self.sticks_to(i)).then_some(RESTLESS)
    }

    /// i was struck or chased off where its village had sent it. The next ones don't go alone.
    fn beset(&mut self, i: usize) {
        if let Some(v) = self.village_of(i) {
            self.villages.beset[v] = self.tick;
        }
    }

    /// Did somebody just give to i, or does somebody court it who was not courting before?
    fn is_called(&self, i: usize) -> bool {
        let a = &self.agents;
        let courted = usize::try_from(a.mate[i]).is_ok_and(|j| {
            let near = self.apart2(i, j) <= MATE_REACH * MATE_REACH;
            near && a.wants[j] == WOOING - 1 && a.meets[j] == a.uid[i] && a.goal[i] != COURT
        });
        // Whoever was sent to work is not courted away from it.
        courted && !(self.miners && a.sent[i] && a.goal[i] != GUARD || self.is_on_duty(i)) || a.helped[i] >= 0 && !self.is_held(i)
    }

    /// Is i at work for its village, where only a real danger or need makes it stop? What others took from it, a first yawn, a storm, a
    /// child that whimpers and a gift wait until the piece is done.
    fn is_held(&self, i: usize) -> bool {
        self.carries_on && self.agents.job[i] >= 0
    }

    /// Ticks for which i stays with something before it asks itself whether to go on.
    fn sticks_to(&self, i: usize) -> i32 {
        let a = &self.agents;
        let long = between(PATIENCE, a.patient[i]);
        let long = match a.goal[i] {
            NAP => return i32::MAX,
            // Whoever has a load for the wall of its village on its shoulder brings it there.
            WALL if a.load[i] >= RING_BEGUN && a.goal_at[i] >= 0 && self.raises_ring(i, a.goal_at[i] as usize) => return i32::MAX,
            MINE | SHORE_UP | LAY_TRACK if a.job[i] >= 0 || a.sent[i] => return i32::MAX,
            GUARD if self.miners && a.sent[i] => return i32::MAX,
            VISIT if self.is_healing(i) => return i32::MAX,
            _ if self.is_on_duty(i) => return i32::MAX,
            IDLE | VISIT => long * LINGERS,
            ATTACK | RAID => long * FIGHTS_ON,
            // Who is hired walks to the work and back again before asking whether to go on.
            // And who works for the village for as long as it takes, unless nothing comes of it at all.
            _ if self.is_held(i) => long * HELD_STAYS,
            _ if a.job[i] >= 0 || a.serves[i] || self.has_chores && a.chore[i] >= 0 && self.at_chore(i) => long * HIRED_STAYS,
            _ => long,
        };
        long as i32
    }
}
