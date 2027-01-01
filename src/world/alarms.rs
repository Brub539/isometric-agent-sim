//! Warnings. Somebody on a watchtower sees danger from far off. Whoever has a horn at hand, or a log drum, can call
//! out so loud that a whole village hears it: it wakes sleepers, and those who are awake look up and know from the call
//! what comes and from where. What they do then is up to them. A horn is a rare find from a deer and goes wherever its
//! owner goes; a drum hangs where it was made, carries less far and cracks in time.

use super::Kind;
use crate::agent::weapons::Craft;
use crate::constants::*;
use crate::goals::offers::WORKS_FROM;
use crate::simulation::World;

/// What a call says.
pub const PEOPLE: u8 = 1;
pub const HUNTERS: u8 = 2;
pub const FIRE_THERE: u8 = 3;
/// In `agents.sounds`.
pub const A_DRUM: u8 = 1;
pub const A_HORN: u8 = 2;
/// Odds a tick that a sleeper wakes from the loudest call right beside it, as from any other noise [chosen].
const WAKES: f64 = 0.3;
/// How much of a call gets through a wall [chosen]: more than of other noises.
const THROUGH_WALLS: f64 = 0.7;
/// How sound a drum still is that nobody would make anew.
const STILL_GOOD: f64 = 0.3;

impl World {
    // ---- What there is to warn of ----

    /// Danger that i knows of now, what it is and where: seen from a tower, seen with its own eyes, or called out by
    /// somebody just now, so that a warning can be passed on.
    pub fn danger_known(&self, i: usize) -> Option<(u8, usize)> {
        let a = &self.agents;
        if let Ok(t) = usize::try_from(a.spies[i]) {
            return Some((a.spies_what[i], t));
        }
        let (x, y) = (a.x[i], a.y[i]);
        let (here, sight) = (self.ground(i), self.sight());
        let far = |t: usize| {
            let (tx, ty) = self.map.grid.centre(t);
            (tx - x).hypot(ty - y)
        };
        let ours = |h: usize| self.belongs(i, h) || self.homes.village[h] >= 0 && self.homes.village[h] == a.village[i];
        let raided = (0..self.homes.len()).filter(|&h| self.homes.strength[h] > 0.0 && self.raided(h) && ours(h));
        if let Some(t) = raided.map(|h| self.homes.tile[h] as usize).find(|&t| far(t) <= EARSHOT) {
            return Some((PEOPLE, t));
        }
        // A fire is seen from twice as far as other things.
        let burns = self.blazes.iter().map(|&t| t as usize).filter(|&t| far(t) <= 2.0 * sight);
        if let Some(t) = burns.min_by(|&s, &t| far(s).total_cmp(&far(t))).filter(|&t| far(t) > SIGHT as f64 || self.clear_view(here, t)) {
            return Some((FIRE_THERE, t));
        }
        let mut hunter = None;
        self.game_near.each(x, y, sight, |k| {
            let live = self.animals.kind[k] == HUNTER && self.animals.food[k] > 0.0;
            if live && hunter.is_none() && self.sees(i, self.animals.x[k], self.animals.y[k], sight).is_some() {
                hunter = Some(self.animal_tile(k));
            }
        });
        if let Some(t) = hunter {
            return Some((HUNTERS, t));
        }
        let heard = self.tick - a.alarm_new[i] <= RINGS / 2 && a.alarm_what[i] > 0;
        usize::try_from(a.alarm_from[i]).ok().filter(|_| heard).map(|t| (a.alarm_what[i], t))
    }

    /// The place that somebody's call or its own eyes on a tower draw i to.
    pub(crate) fn alarm_place(&self, i: usize) -> Option<(u8, usize)> {
        let a = &self.agents;
        if let Ok(t) = usize::try_from(a.spies[i]) {
            return Some((a.spies_what[i], t));
        }
        usize::try_from(a.alarm_from[i]).ok().filter(|_| self.tick - a.alarm[i] <= RINGS).map(|t| (a.alarm_what[i], t))
    }

    // ---- The lookout ----

    /// Everybody who is awake on a sound watchtower looks around once in a while.
    fn look_out(&mut self) {
        for i in 0..self.agents.len() {
            if self.agents.spies[i] >= 0 && !self.is_lookout(i) {
                self.agents.spies[i] = -1;
            }
        }
        for h in 0..self.homes.len() {
            if !self.is_watched_from(h) || (self.tick + h as i32) % LOOKS_OUT != 0 {
                continue;
            }
            let mut up = vec![];
            self.each_inside(h, |i| up.push(i));
            up.retain(|&i| self.is_lookout(i) && self.belongs(i, h));
            if up.is_empty() {
                continue;
            }
            let seen = self.spy_from(h);
            for i in up {
                let a = &mut self.agents;
                let Some((what, t, row)) = seen else {
                    a.spies[i] = -1;
                    continue;
                };
                if a.spies[i] < 0 || a.spies_what[i] != what || self.tick - a.spied_at[i] >= 2 * NEWS_AGAIN {
                    a.spied_at[i] = self.tick;
                }
                (a.spies[i], a.spies_what[i], a.spies_row[i]) = (t as i32, what, row);
            }
        }
    }

    pub fn is_lookout(&self, i: usize) -> bool {
        let a = &self.agents;
        let fit = a.energy[i] > 0.0 && a.asleep[i] <= 0 && a.age[i] >= WORKS_FROM && !a.carried[i];
        fit && self.home_on(self.ground(i)).is_some_and(|h| self.is_up_there(i, h))
    }

    /// The danger to its village that can be seen from tower h: strangers who come to rob or to fight, fires, and hunters
    /// near somebody of the village. What it is, where, and the row of whoever or whatever it is.
    fn spy_from(&self, h: usize) -> Option<(u8, usize, i32)> {
        let v = self.homes.village[h];
        let at = self.homes.tile[h] as usize;
        let (x, y) = self.map.grid.centre(at);
        let reach = if self.light() > 0.05 { self.facts[SEES_BY_DAY] } else { self.facts[SEES_BY_NIGHT] };
        let near = |px: f64, py: f64| {
            let far = (px - x).hypot(py - y);
            (far <= reach).then_some(far)
        };
        let a = &self.agents;
        let mut best: Option<(f64, usize)> = None;
        for j in 0..a.len() {
            if a.energy[j] <= 0.0 || a.asleep[j] > 0 || a.village[j] == v || !matches!(a.goal[j], RAID | ATTACK) || a.goal_at[j] < 0 {
                continue;
            }
            let Some(far) = near(a.x[j], a.y[j]).filter(|&far| best.is_none_or(|b| far < b.0)) else { continue };
            let at_us = if a.goal[j] == RAID {
                self.home_on(a.goal_at[j] as usize).is_some_and(|h| {
                    self.homes.village[h] == v || (0..a.len()).any(|k| a.village[k] == v && a.energy[k] > 0.0 && a.home[k] == self.homes.tile[h] as i32)
                })
            } else {
                self.goal_person(j).is_some_and(|k| a.village[k] == v)
            };
            if at_us && self.seen_from_above(at, self.ground(j)) {
                best = Some((far, j));
            }
        }
        if let Some((_, j)) = best {
            return Some((PEOPLE, self.ground(j), j as i32));
        }
        let mut fire: Option<(f64, usize)> = None;
        for &t in &self.blazes {
            let (tx, ty) = self.map.grid.centre(t as usize);
            if let Some(far) = near(tx, ty).filter(|&far| fire.is_none_or(|b| far < b.0)) {
                // Smoke rises over any hill.
                fire = Some((far, t as usize));
            }
        }
        if let Some((_, t)) = fire {
            return Some((FIRE_THERE, t, -1));
        }
        let mut hunter: Option<(f64, usize)> = None;
        for k in 0..self.animals.len() {
            if self.animals.kind[k] != HUNTER || self.animals.food[k] <= 0.0 {
                continue;
            }
            let (kx, ky) = (self.animals.x[k], self.animals.y[k]);
            let Some(far) = near(kx, ky).filter(|&far| hunter.is_none_or(|b| far < b.0)) else { continue };
            let mut prowls = false;
            self.crowd.each(kx, ky, PROWLS, |j| {
                let there = (a.x[j] - kx).hypot(a.y[j] - ky) <= PROWLS && a.energy[j] > 0.0;
                prowls |= there && a.village[j] == v && self.home_on(self.ground(j)).is_none();
            });
            if prowls && self.seen_from_above(at, self.animal_tile(k)) {
                hunter = Some((far, k));
            }
        }
        hunter.map(|(_, k)| (HUNTERS, self.animal_tile(k), k as i32))
    }

    /// Can somebody on the platform of a tower on tile `from` see a person on tile `to`, as far as hills, walls and
    /// roofs go?
    pub fn seen_from_above(&self, from: usize, to: usize) -> bool {
        let ((x0, y0), (x1, y1)) = (self.map.grid.place(from), self.map.grid.place(to));
        let eye = self.map.level[from] as f64 + LOOKOUT + 1.0;
        let head = self.map.level[to] as f64 + 1.0;
        let n = (x1 - x0).abs().max((y1 - y0).abs());
        (1..n).all(|k| {
            let x = x0 + (2 * (x1 - x0) * k + n).div_euclid(2 * n);
            let y = y0 + (2 * (y1 - y0) * k + n).div_euclid(2 * n);
            let t = self.map.grid.tile(x, y).unwrap();
            if self.heart(t) == from {
                return true;
            }
            let roof = if self.roof(t) >= HUT { 1.0 } else { 0.0 };
            let top = self.map.level[t] as f64 + self.rise(t).max(roof);
            top <= eye + (head - eye) * k as f64 / n as f64
        })
    }

    // ---- Horns and drums ----

    /// What i can sound where it stands: its horn, one that lies there, or a drum that hangs there.
    pub fn instrument_at(&self, i: usize) -> Option<u8> {
        if !self.has_cores || self.agents.age[i] < WORKS_FROM {
            return None;
        }
        if self.agents.horn[i] > 0.0 {
            return Some(A_HORN);
        }
        self.hangs_at(i, self.tile(i))
    }

    /// The horn or the drum that i could use on tile t.
    pub fn hangs_at(&self, i: usize, t: usize) -> Option<u8> {
        let home = self.home_on(t);
        if home.is_some_and(|h| !self.belongs(i, h)) {
            return None;
        }
        if self.arms_on(t).is_some_and(|k| self.arms.horn[k] > 0.0) {
            return Some(A_HORN);
        }
        home.filter(|&h| self.homes.drum[h] > 0.0).map(|_| A_DRUM)
    }

    /// Tiles from which this can just be heard.
    pub fn carries_to(&self, with: u8) -> f64 {
        self.facts[if with == A_HORN { HORN_REACH } else { DRUM_REACH }]
    }

    /// i blows or beats what is at hand.
    pub fn sound(&mut self, i: usize) -> f64 {
        let Some(with) = self.instrument_at(i) else { return 0.0 };
        if self.tick - self.agents.sounded[i] > 2 {
            self.note(Kind::Alarm, self.agents.uid[i], -1, self.tile(i));
        }
        (self.agents.sounds[i], self.agents.sounded[i], self.agents.worked[i]) = (with, self.tick, true);
        WORK_COST
    }

    /// Everybody within reach hears those who call. Sleepers may wake, and whoever is awake takes note.
    pub(crate) fn hear_alarms(&mut self) {
        if !self.has_cores {
            return;
        }
        self.look_out();
        for i in 0..self.agents.len() {
            let with = std::mem::take(&mut self.agents.sounds[i]);
            if with == 0 || self.agents.energy[i] <= 0.0 {
                continue;
            }
            let (what, from) = self.danger_known(i).unwrap_or((0, self.tile(i)));
            let (reach, uid, here) = (self.carries_to(with), self.agents.uid[i], self.tile(i));
            for j in 0..self.agents.len() {
                let far = self.apart2(i, j).sqrt();
                if j == i || self.agents.energy[j] <= 0.0 || far >= reach {
                    continue;
                }
                let wall = if self.walled(here, self.tile(j)) { THROUGH_WALLS } else { 1.0 };
                let level = wall * (1.0 - far / reach);
                if self.agents.asleep[j] > 0 {
                    if self.rng.unit() >= WAKES * level * level {
                        continue;
                    }
                    self.agents.asleep[j] = 0;
                }
                let a = &mut self.agents;
                if self.tick - a.alarm[j] > NEWS_AGAIN {
                    a.alarm_new[j] = self.tick;
                } else if a.alarm_loud[j] > level as f32 && a.alarm_by[j] != uid && a.alarm[j] == self.tick {
                    continue; // a louder one drowns it
                }
                (a.alarm[j], a.alarm_loud[j], a.alarm_by[j]) = (self.tick, level as f32, uid);
                (a.alarm_from[j], a.alarm_what[j]) = (from as i32, what);
            }
        }
    }

    /// Is there anything new that i has seen or heard, so that it looks up?
    pub(crate) fn is_warned(&self, i: usize) -> bool {
        let last = self.tick - 1;
        self.has_cores && (self.agents.alarm_new[i] == last || self.agents.spies[i] >= 0 && self.agents.spied_at[i] == last)
    }

    pub(crate) fn feel_alarm(&self, i: usize, me: &mut [f32; SELF]) {
        if !self.has_cores {
            return;
        }
        let a = &self.agents;
        me[S_HORN] = (a.horn[i] > 0.0) as u8 as f32;
        me[S_COAL] = if a.coal[i] { a.load[i] as f32 } else { 0.0 };
        let ago = self.tick - a.alarm[i];
        if ago <= RINGS {
            me[S_ALARM] = (0.3 + 0.7 * a.alarm_loud[i]) * (1.0 - ago as f32 / (RINGS + 1) as f32);
            let ours = self.row_of(a.alarm_by[i]).is_some_and(|j| a.village[j] >= 0 && a.village[j] == a.village[i] || self.akin(i, j));
            me[S_OUR_ALARM] = ours as u8 as f32;
        }
    }

    /// The place that a warning is about.
    pub(crate) fn offer_alarm(&self, i: usize, here: usize, out: &mut crate::agent::senses::Senses) {
        if !self.has_cores {
            return;
        }
        let Some((what, t)) = self.alarm_place(i).filter(|&(what, t)| what > 0 && t != here) else { return };
        let near = self.offer(out, ALARM_AT, (i, here), t, self.clear_view(here, t));
        let place = &mut out.places[ALARM_AT];
        match what {
            PEOPLE => place[P_RAIDED] = near,
            HUNTERS => place[P_ANIMAL + HUNTER as usize] = near,
            _ => place[P_BLAZE] = near,
        }
    }

    /// The same for somebody by itself.
    pub fn offer_alarm_to(&self, i: usize, out: &mut crate::agent::senses::Senses) {
        self.offer_alarm(i, self.tile(i), out);
    }

    // ---- Where horns come from and go ----

    /// Now and then a grown deer that somebody brings down leaves a horn, which lies there with its meat.
    pub(crate) fn may_leave_horn(&mut self, i: usize, a: usize) {
        if !self.has_cores || self.animals.kind[a] != GRAZER || self.grown(a) < 0.95 {
            return;
        }
        if self.rng.unit() < self.facts[HORN_ODDS] {
            let t = self.animal_tile(a);
            self.lay_horn(i, t);
            self.note(Kind::HornFound, self.agents.uid[i], -1, t);
        }
    }

    /// A horn lies on tile t from now on, and is that of i or of whoever lives there.
    fn lay_horn(&mut self, i: usize, t: usize) {
        let k = self.arms_row(t);
        self.arms.horn[k] = 1.0;
        let whose = self.home_on(t).map_or(crate::world::owners::Whose::Person(self.agents.uid[i]), |h| self.whose_home(h));
        (self.arms.whose[k], self.arms.since[k]) = (whose.code(), self.tick);
    }

    /// i puts its horn down: at home into a barrel if there is one, on a tower onto its hook.
    pub(crate) fn hang_horn(&mut self, i: usize) {
        if self.agents.horn[i] > 0.0 {
            self.agents.horn[i] = 0.0;
            self.lay_horn(i, self.tile(i));
            self.agents.worked[i] = true;
        }
    }

    /// Is there a horn on tile t that i doesn't see, since it lies in a barrel of others?
    pub fn is_hidden_from(&self, i: usize, t: usize) -> bool {
        self.home_on(t).is_some_and(|h| self.homes.barrels[h] >= 1.0 && !self.belongs(i, h))
    }

    /// Is there a horn here that i could take up? What hangs under its own roof, or its village's, is in its place.
    pub fn finds_horn(&self, i: usize, t: usize) -> bool {
        let there = self.arms_on(t).is_some_and(|k| self.arms.horn[k] > 0.0);
        let in_place = || self.home_on(t).is_some_and(|h| self.belongs(i, h));
        there && self.agents.horn[i] <= 0.0 && self.agents.age[i] >= WORKS_FROM && !in_place()
    }

    /// Is i robbing a home with barrels in which something could be hidden?
    pub fn may_search(&self, i: usize, t: usize) -> bool {
        self.has_cores && self.agents.goal[i] == RAID && self.agents.horn[i] <= 0.0 && self.is_hidden_from(i, t)
    }

    /// Takes the horn here, or goes through the barrels of others for one. Returns the energy it took.
    pub(crate) fn take_horn(&mut self, i: usize, t: usize) -> f64 {
        self.agents.worked[i] = true;
        let hidden = self.is_hidden_from(i, t);
        if hidden && self.rng.unit() >= self.facts[HORN_FOUND] || !self.finds_horn(i, t) {
            return WORK_COST;
        }
        let k = self.tiles.arms[t] as usize;
        self.arms.horn[k] = 0.0;
        self.agents.horn[i] = 1.0;
        let whose = crate::world::owners::Whose::from(self.arms.whose[k]);
        self.watch_goods(i, t, whose);
        0.0
    }

    // ---- The drum ----

    /// Would a drum be of use at home h, and is there none that is still good?
    pub fn wants_drum(&self, h: usize) -> bool {
        let horn = self.arms_on(self.homes.tile[h] as usize).is_some_and(|k| self.arms.horn[k] > 0.0);
        self.has_cores && !horn && self.homes.drum[h] < STILL_GOOD && self.homes.strength[h] >= WINDBREAK && self.is_roofed(h)
            && (self.homes.what[h] > 0 || self.homes.strength[h] >= HUT)
    }

    /// Can i hollow out a log here, for whoever this roof belongs to?
    pub fn can_hollow_log(&self, i: usize, t: usize) -> bool {
        let home = self.home_on(t).filter(|&h| self.belongs(i, h) && self.homes.owner[h] >= 0);
        self.agents.tool[i] >= CARVES && self.has_wood(i, 1e-3) && home.is_some_and(|h| self.wants_drum(h))
    }

    /// One more tick of work on the log. What has been begun can be gone on with by anybody of the house.
    pub(crate) fn hollow_log(&mut self, i: usize, t: usize) -> f64 {
        let Some(h) = self.home_on(t) else { return 0.0 };
        self.makes_of_wood(i);
        let some = (0.5 + 0.5 * self.edge(i)) * self.pace_at(i, WOODWORK) / DRUM_WORK;
        let takes = some * self.facts[DRUM_WOOD];
        let some = if takes > self.agents.load[i] { some * self.agents.load[i] / takes } else { some };
        self.use_wood(i, takes.min(self.agents.load[i]));
        // Below 0 it is only begun.
        let begun = -self.homes.drum[h].min(0.0) + some;
        self.homes.drum[h] = if begun >= 0.98 { 1.0 } else { -begun };
        self.agents.worked[i] = true;
        WORK_COST
    }

    fn makes_of_wood(&mut self, i: usize) {
        self.practise(i, WOODWORK);
        self.blunt(i, CARVING / 2.0);
        debug_assert!(self.agents.makes[i] == 1 + Craft::Drum as u8);
    }
}
