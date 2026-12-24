//! TODO

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::agent::hands::Where;
use crate::settings::*;
use crate::simulation::World;
use crate::world::animals::{CHASING, RESTING_};
use crate::world::sunlight::brightness;
use crate::world::terrain::passable;

pub const REFLEX: u8 = 1;
pub const PLANNER: u8 = 2;
pub const NATURALIST: u8 = 4;
pub const KNOWS_PLANTS: u32 = 1;
pub const KNOWS_PLACES: u32 = 2;
pub const KNOWS_DANGER: u32 = 4;
pub const KNOWS_OTHERS: u32 = 8;
pub const KNOWS_BODY: u32 = 16;
pub const KNOWS_CALLS: u32 = 32;

const SPAN: i32 = 2 * SIGHT + 1;
const CALL_DANGER: u8 = 0;
const CALL_FOOD: u8 = 1;
const CALL_BAD: u8 = 2;

/// The naturalist's notebook: what each look of plant is worth, which look of animal hurts, and where
/// it last drank.
#[derive(Clone)]
pub struct Notes {
    belief: [f64; LOOKS],
    fear: [f64; 4],
    noted: i32,
    ate: i32,
    ill: f64,
    drank_at: i32,
    /// The tile a planner is on its way to, or -1.
    goal: i32,
    detour: i32,
}

impl Default for Notes {
    fn default() -> Self {
        Notes { belief: [0.0; LOOKS], fear: [0.0; 4], noted: -9, ate: -1, ill: 0.0, drank_at: -1, goal: -1, detour: 0 }
    }
}

#[derive(PartialEq)]
struct Node(f64, i32);
impl Eq for Node {}
impl PartialOrd for Node {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Node {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
    }
}

fn sign(v: f64) -> i32 {
    (v > 0.0) as i32 - (v < 0.0) as i32
}

impl World {
    fn aim(&self, i: usize, x: f64, y: f64) -> u8 {
        let (ex, ey) = (x - self.agents.x[i], y - self.agents.y[i]);
        let near = |e: f64| e > -0.25 && e < 0.25;
        let sx = if near(ex) { 0 } else { sign(ex) };
        let sy = if near(ey) { 0 } else { sign(ey) };
        STEP_TO_ACTION[((sx + 1) * 3 + sy + 1) as usize]
    }

    fn aim_tile(&self, i: usize, t: usize) -> u8 {
        self.aim(i, (t % self.set.w) as f64 + 0.5, (t / self.set.w) as f64 + 0.5)
    }

    /// Like aim, but after running into something go round it for a while.
    fn head_for(&mut self, i: usize, x: f64, y: f64) -> u8 {
        if self.agents.blocked[i] && self.notes[i].detour == 0 {
            self.notes[i].detour = 16;
        }
        if self.notes[i].detour > 0 {
            self.notes[i].detour -= 1;
            return self.wander_on(i);
        }
        self.aim(i, x, y)
    }

    pub fn decide(&mut self, i: usize, kind: u8, told: u32) -> u8 {
        match kind {
            REFLEX => self.reflex(i),
            PLANNER => self.planner(i, told, false),
            NATURALIST => self.planner(i, told & KNOWS_CALLS, true),
            _ => self.mind.below(N_ACTIONS) as u8,
        }
    }

    fn nearest_seen(&self, i: usize, reach: f64, wanted: impl Fn(usize) -> bool) -> Option<usize> {
        let (mut best, mut goal) = (1e18, None);
        let (px, py) = (self.agents.x[i], self.agents.y[i]);
        self.each_in_view(self.tile(i), |x, y, t| {
            if wanted(t) {
                let (ex, ey) = (x as f64 + 0.5 - px, y as f64 + 0.5 - py);
                let d2 = ex * ex + ey * ey;
                if d2 <= reach * reach && d2 < best {
                    (best, goal) = (d2, Some(t));
                }
            }
        });
        goal
    }

    fn reflex(&mut self, i: usize) -> u8 {
        let t = self.tile(i);
        if self.agents.water[i] < 0.9 * WATER_FULL && self.can_drink(t) {
            return DRINK_UP;
        }
        if self.agents.gut[i] < 0.5 * GUT * self.agents.mass[i] && self.within_reach(i, t).is_some() {
            return EAT;
        }
        if self.agents.blocked[i] {
            return 1 + self.mind.below(8) as u8;
        }
        let thirsty = self.agents.water[i] < 0.4 * WATER_FULL;
        match self.nearest_seen(i, self.sight(), |t| if thirsty { self.tiles.wet[t] } else { self.tiles.plant_at[t] >= 0 }) {
            Some(goal) => self.aim_tile(i, goal),
            None => self.wander_on(i),
        }
    }

    fn wander_on(&mut self, i: usize) -> u8 {
        let (x, y) = (self.agents.x[i] as i32, self.agents.y[i] as i32);
        let mut a = self.agents.heading[i];
        if a == 0 || self.agents.blocked[i] || self.mind.unit() < 0.02 || !self.dry_ahead(x, y, a) {
            for _ in 0..8 {
                a = 1 + self.mind.below(8) as u8;
                if self.dry_ahead(x, y, a) {
                    break;
                }
            }
            self.agents.heading[i] = a;
        }
        a
    }

    fn dry_ahead(&self, x0: i32, y0: i32, a: u8) -> bool {
        let (x, y) = (x0 + STEP_X[a as usize], y0 + STEP_Y[a as usize]);
        passable(self.set.w, self.set.h, &self.map.level, x0, y0, x, y)
            && self.map.kind[y as usize * self.set.w + x as usize] > FRESH
    }

    fn planner(&mut self, i: usize, told: u32, learns: bool) -> u8 {
        let (x0, y0, here) = (self.agents.x[i] as i32, self.agents.y[i] as i32, self.tile(i));
        let reach = self.sight();
        let calls = told & KNOWS_CALLS != 0 && self.set.has(CALLS);
        if learns {
            if let Some(news) = self.take_note(i, here, reach, calls).filter(|_| calls) {
                return CALL + news;
            }
        }
        let full = (self.agents.energy[i] + self.agents.broth[i]) / self.agents.cap[i];
        let water = self.agents.water[i] / WATER_FULL;
        let count = self.tick + i as i32;

        let wary = if full < 0.3 { 4.0 } else { 12.0 };
        if let Some((a, close)) = self.nearest_threat(i, told, learns, reach).filter(|t| t.1 < wary) {
            if close < REACH * REACH && self.agents.company[i] > 0.5 {
                return HIT;
            }
            if calls {
                if self.friends_around(i) >= MOBBING {
                    return REST;
                }
                if count % 4 == 0 {
                    return CALL + CALL_DANGER;
                }
            }
            return self.away_from(i, self.animals.x[a], self.animals.y[a], x0, y0);
        }
        if calls && full > 0.4 {
            if let Some(j) = self.nearest_voice(i, CALL_DANGER + 1) {
                return self.aim(i, self.agents.x[j], self.agents.y[j]);
            }
        }

        if told & KNOWS_OTHERS != 0 && self.agents.held[i] > 0.0 {
            if let Some(j) = self.nearest_person(i, 9.0, World::thief) {
                let hungry = self.agents.gut[i] < 0.8 * GUT * self.agents.mass[i] && full < 1.0;
                return if hungry { EAT } else { self.away_from(i, self.agents.x[j], self.agents.y[j], x0, y0) };
            }
        }

        if water < 0.9 && self.can_drink(here) {
            return DRINK_UP;
        }
        if water < 0.45 {
            return self.to_water(i, told, learns, here, reach);
        }

        let found = self.within_reach(i, here);
        let room = self.agents.gut[i] < 0.8 * GUT * self.agents.mass[i];
        let spat = self.agents.last_action[i] == EAT && self.agents.bitter[i] > 0.0 && told & KNOWS_PLANTS == 0 && !learns;
        if let Some((from, look, _, _)) = found.filter(|f| !spat && self.promise(i, f.1, told, learns) > 0.25) {
            if room && full < if from == Where::Hands { 0.6 } else { 1.0 } {
                return if calls && !learns && count % 12 == 0 && from == Where::Plant { CALL + CALL_FOOD } else { EAT };
            }
            let free = self.agents.held[i] < 0.5 * HANDS * self.agents.mass[i] && (self.agents.held[i] == 0.0 || self.agents.held_look[i] == look as i8);
            if from != Where::Hands && free {
                return TAKE;
            }
        }
        if full < 0.7 && self.thief(i) && self.nearest_person(i, REACH * REACH, World::laden).is_some() {
            return HIT;
        }
        if full > 0.5 && self.agents.held[i] > 0.0 && self.hungry_child(i, told) {
            return GIVE;
        }
        if self.agents.mate[i] >= 0 {
            let j = self.agents.mate[i] as usize;
            return self.head_for(i, self.agents.x[j], self.agents.y[j]);
        }
        if full > 0.75 || !room || (brightness(self.tick) == 0.0 && full > 0.6) {
            return REST;
        }
        let mut goals = vec![0.0f64; (SPAN * SPAN) as usize];
        let mut n = 0;
        let (px, py) = (self.agents.x[i], self.agents.y[i]);
        self.each_in_view(here, |x, y, t| {
            let f = self.tiles.plant_at[t];
            if t == here || (f < 0 && self.tiles.pile_look[t] < 0) {
                return;
            }
            let (ex, ey) = (x as f64 + 0.5 - px, y as f64 + 0.5 - py);
            if ex * ex + ey * ey > reach * reach {
                return;
            }
            let (look, b) = if f >= 0 { (self.plants.look[f as usize], self.leaves(f as usize)) } else { (self.tiles.pile_look[t] as u8, self.tiles.pile[t]) };
            let v = self.promise(i, look, told, learns);
            if v > 0.25 && b > 0.1 {
                goals[((y as i32 - y0 + SIGHT) * SPAN + x as i32 - x0 + SIGHT) as usize] = v * PLANT_ENERGY * if b < 1.0 { b } else { 1.0 };
                n += 1;
            }
        });
        let old = std::mem::replace(&mut self.notes[i].goal, -1);
        if old >= 0 && old as usize != here {
            let w = self.set.w as i32;
            let (gx, gy, f) = (old % w - x0 + SIGHT, old / w - y0 + SIGHT, self.tiles.plant_at[old as usize]);
            let inside = (0..SPAN).contains(&gx) && (0..SPAN).contains(&gy);
            if f >= 0 && self.leaves(f as usize) > 0.1 && inside && self.promise(i, self.plants.look[f as usize], told, learns) > 0.25 {
                let v = &mut goals[(gy * SPAN + gx) as usize];
                n += (*v == 0.0) as usize;
                *v = 2.0 * PLANT_ENERGY;
            }
        }
        if n > 0 {
            if let Some((c, target)) = self.best_route(i, x0, y0, &goals, n, told) {
                self.notes[i].goal = (y0 + target / SPAN - SIGHT) * self.set.w as i32 + x0 + target % SPAN - SIGHT;
                return self.aim(i, (x0 + c % SPAN - SIGHT) as f64 + 0.5, (y0 + c / SPAN - SIGHT) as f64 + 0.5);
            }
        }
        if let Some(a) = self.nearest_prey(i, told, learns, reach) {
            let (ex, ey) = (self.animals.x[a] - px, self.animals.y[a] - py);
            return if ex * ex + ey * ey < REACH * REACH { HIT } else { self.aim(i, self.animals.x[a], self.animals.y[a]) };
        }
        if told & KNOWS_OTHERS != 0 && full < 0.4 {
            if let Some(j) = self.nearest_person(i, 64.0, World::sharer).filter(|&j| self.apart2(i, j) > 1.0) {
                return self.head_for(i, self.agents.x[j], self.agents.y[j]);
            }
        }
        if calls && full < 0.6 {
            if let Some(j) = self.nearest_voice(i, CALL_FOOD + 1) {
                return self.head_for(i, self.agents.x[j], self.agents.y[j]);
            }
        }
        if full < 0.5 {
            if told & KNOWS_PLACES != 0 {
                if let Some(f) = self.nearest_meal(i, told) {
                    return self.head_for(i, self.plants.x[f] as f64 + 0.5, self.plants.y[f] as f64 + 0.5);
                }
            }
            return self.wander_on(i);
        }
        REST
    }

    fn thief(&self, i: usize) -> bool {
        self.agents.genes[i][BOND] < 0.3
    }

    fn laden(&self, i: usize) -> bool {
        self.agents.held[i] > 0.0
    }

    fn sharer(&self, i: usize) -> bool {
        self.agents.genes[i][BOND] > 0.6 && self.agents.held[i] > 0.0
    }

    fn nearest_person(&self, i: usize, reach2: f64, kind: fn(&World, usize) -> bool) -> Option<usize> {
        let (mut best, mut found) = (reach2, None);
        for j in 0..self.agents.x.len() {
            if j != i && self.agents.energy[j] > 0.0 && self.apart2(i, j) < best && kind(self, j) {
                (best, found) = (self.apart2(i, j), Some(j));
            }
        }
        found
    }

    fn promise(&self, i: usize, look: u8, told: u32, learns: bool) -> f64 {
        if look == MEAT {
            return 1.6;
        }
        if learns {
            return self.notes[i].belief[look as usize];
        }
        if told & KNOWS_PLANTS == 0 {
            return 0.7;
        }
        let n = self.facts.nature[look as usize];
        if n == HEALER {
            return if self.agents.poison[i] > 0.4 || self.agents.sick[i] > 40 || self.agents.hurt[i] > 0.4 { 2.0 } else { 0.0 };
        }
        let d = if told & KNOWS_BODY != 0 { self.agents.genes[i][DIET] } else { 0.5 };
        NATURES[n as usize][0] * World::digests(d, n) - 0.8 * NATURES[n as usize][1] * (1.0 - DETOX * d)
    }

    fn take_note(&mut self, i: usize, here: usize, reach: f64, calls: bool) -> Option<u8> {
        let mut s = std::mem::take(&mut self.notes[i]);
        if self.agents.age[i] != s.noted + 1 {
            s = Notes { belief: [0.7; LOOKS], goal: s.goal, detour: s.detour, ..Notes::default() };
        }
        s.noted = self.agents.age[i];
        let known = |k: i32| (0..LOOKS as i32).contains(&k);
        if self.agents.last_action[i] == EAT && self.agents.sweet[i] > 0.0 && known(s.ate) {
            let b = &mut s.belief[s.ate as usize];
            let felt = self.agents.sweet[i] - 1.5 * self.agents.bitter[i];
            *b += if *b > 0.0 { 0.05 * (felt - *b) } else { 0.0 };
        }
        let mut news = None;
        let worse = self.agents.poison[i] > s.ill;
        s.ill = self.agents.poison[i];
        if worse && known(s.ate) && s.belief[s.ate as usize] > 0.0 {
            s.belief[s.ate as usize] = -1.0;
            news = Some(CALL_BAD);
        }
        if calls {
            for &j in &self.speakers {
                if j != i && self.agents.energy[j] > 0.0 && self.agents.voice[j] > CALL_FOOD {
                    let f = self.tiles.plant_at[self.tile(j)];
                    if f >= 0 && self.sees_point(i, self.agents.x[j], self.agents.y[j], reach).is_some() {
                        let b = &mut s.belief[self.plants.look[f as usize] as usize];
                        if self.agents.voice[j] == CALL_BAD + 1 {
                            *b = -1.0;
                        } else if *b > 0.0 && *b < 1.0 {
                            *b = 1.0;
                        }
                    }
                }
            }
        }
        if let Some((_, look, _, _)) = self.within_reach(i, here) {
            s.ate = look as i32;
            let good = known(s.ate) && s.belief[look as usize] > 0.75;
            if good && news.is_none() && self.agents.last_action[i] == EAT && (self.tick + i as i32) % 12 == 0 {
                news = Some(CALL_FOOD);
            }
        }
        if self.agents.last_action[i] == DRINK_UP && self.can_drink(here) {
            s.drank_at = here as i32;
        }
        if self.agents.hurt[i] - self.agents.felt[i] > 0.1 {
            for a in 0..self.animals.x.len() {
                if self.animals.food[a] > 0.0 && self.sees_point(i, self.animals.x[a], self.animals.y[a], 2.0).is_some() {
                    s.fear[self.facts.animal_look[self.animals.kind[a] as usize] as usize] = 1.0;
                }
            }
        }
        self.notes[i] = s;
        news
    }

    fn nearest_threat(&self, i: usize, told: u32, learns: bool, reach: f64) -> Option<(usize, f64)> {
        let mut found: Option<(usize, f64)> = None;
        for a in 0..self.animals.x.len() {
            if self.animals.food[a] <= 0.0 {
                continue;
            }
            let kind = self.animals.kind[a];
            let bad = if learns {
                self.notes[i].fear[self.facts.animal_look[kind as usize] as usize] > 0.0
            } else if told & KNOWS_DANGER != 0 {
                kind <= CHASER || (kind == BOAR && self.animals.mode[a] == CHASING)
            } else {
                true
            };
            if bad {
                if let Some(d2) = self.sees_animal(i, a, reach).filter(|&d| found.is_none_or(|f| d < f.1)) {
                    found = Some((a, d2));
                }
            }
        }
        found
    }

    fn nearest_prey(&self, i: usize, told: u32, learns: bool, reach: f64) -> Option<usize> {
        if !(told & KNOWS_DANGER != 0 || learns) || self.agents.age[i] < ADULT {
            return None;
        }
        let (mut best, mut found) = (16.0, None);
        for a in 0..self.animals.x.len() {
            if self.animals.food[a] > 0.0 && self.animals.kind[a] == GRAZER && self.animals.mode[a] == RESTING_ {
                if let Some(d2) = self.sees_animal(i, a, reach).filter(|&d| d < best) {
                    (best, found) = (d2, Some(a));
                }
            }
        }
        found
    }

    fn nearest_voice(&self, i: usize, sound: u8) -> Option<usize> {
        let (mut best, mut found) = (if sound == CALL_DANGER + 1 { 49.0 } else { VOICE * VOICE }, None);
        for j in 0..self.agents.x.len() {
            if j != i && self.agents.voice[j] == sound && self.agents.energy[j] > 0.0 {
                let d2 = self.apart2(i, j);
                if 1.0 < d2 && d2 < best {
                    (best, found) = (d2, Some(j));
                }
            }
        }
        found
    }

    fn away_from(&self, i: usize, x: f64, y: f64, x0: i32, y0: i32) -> u8 {
        let (mut best, mut act) = (-1e18, REST);
        let (w, h) = (self.set.w, self.set.h);
        for a in 1..9 {
            if passable(w, h, &self.map.level, x0, y0, x0 + STEP_X[a], y0 + STEP_Y[a]) {
                let t = (y0 + STEP_Y[a]) as usize * w + (x0 + STEP_X[a]) as usize;
                let (ex, ey) = (self.agents.x[i] + STEP_X[a] as f64 - x, self.agents.y[i] + STEP_Y[a] as f64 - y);
                let v = ex * ex + ey * ey - if self.map.kind[t] == SEA || self.tiles.wet[t] { 6.0 } else { 0.0 };
                if v > best {
                    (best, act) = (v, a as u8);
                }
            }
        }
        act
    }

    fn to_water(&mut self, i: usize, told: u32, learns: bool, here: usize, reach: f64) -> u8 {
        if told & KNOWS_PLACES != 0 && self.facts.oasis[here] >= 0 {
            return self.aim_tile(i, self.facts.oasis[here] as usize);
        }
        let mut goal = self.nearest_seen(i, reach, |t| self.tiles.wet[t]).map_or(-1, |t| t as i32);
        if goal < 0 && learns {
            goal = self.notes[i].drank_at;
            if goal == here as i32 {
                goal = -1;
                self.notes[i].drank_at = -1;
            }
        }
        if goal < 0 {
            return self.wander_on(i);
        }
        let w = self.set.w as i32;
        self.head_for(i, (goal % w) as f64 + 0.5, (goal / w) as f64 + 0.5)
    }

    fn hungry_child(&self, i: usize, told: u32) -> bool {
        (0..self.agents.x.len()).any(|j| {
            j != i
                && self.agents.energy[j] > 0.0
                && self.agents.energy[j] < 0.5 * self.agents.cap[j]
                && self.apart2(i, j) < REACH * REACH
                && ((self.agents.mother[j] == self.agents.uid[i] && self.agents.age[j] < 2 * NURSING)
                    || (self.agents.genes[i][BOND] > 0.6 && !(told & KNOWS_OTHERS != 0 && self.thief(j))))
        })
    }

    fn nearest_meal(&self, i: usize, told: u32) -> Option<usize> {
        let (mut best, mut found) = (1e18, None);
        for f in 0..self.plants.x.len() {
            if self.plants.x[f] >= 0 && self.leaves(f) > 0.2 && self.promise(i, self.plants.look[f], told, false) > 0.25 {
                let (ex, ey) = (self.plants.x[f] as f64 + 0.5 - self.agents.x[i], self.plants.y[f] as f64 + 0.5 - self.agents.y[i]);
                let d2 = ex * ex + ey * ey;
                if d2 < best {
                    (best, found) = (d2, Some(f));
                }
            }
        }
        found
    }

    fn best_route(&self, i: usize, x0: i32, y0: i32, goals: &[f64], mut left: usize, told: u32) -> Option<(i32, i32)> {
        let (w, level) = (self.set.w, &self.map.level);
        let start = SIGHT * SPAN + SIGHT;
        let mut dist = vec![1e18f64; goals.len()];
        let mut prev = vec![-1i32; goals.len()];
        let mut heap = BinaryHeap::new();
        dist[start as usize] = 0.0;
        heap.push(Node(0.0, start));
        let (mut best, mut target) = (-1e18, None);
        let (legs, climbs) = if told & KNOWS_BODY != 0 { (self.agents.genes[i][BIPEDALISM], self.agents.genes[i][HACNS1]) } else { (0.5, 0.5) };
        while left > 0 {
            let Some(Node(d, c)) = heap.pop() else { break };
            if d > dist[c as usize] {
                continue;
            }
            if goals[c as usize] > 0.0 {
                left -= 1;
                if goals[c as usize] - d > best {
                    best = goals[c as usize] - d;
                    target = Some(c);
                }
            }
            let (cx, cy) = (c % SPAN, c / SPAN);
            let (x, y) = (x0 + cx - SIGHT, y0 + cy - SIGHT);
            let t = y as usize * w + x as usize;
            let kind = self.ground_at(t);
            let speed = BASE_SPEED * SPEED[kind as usize] * if kind == GRASS || kind == SAND { 0.65 + 0.7 * legs } else { 1.35 - 0.7 * legs };
            let (still, flat) = (1.5 * BASAL_COST / speed, WALK_COST * EFFORT[kind as usize]);
            for a in [1, 3, 5, 7] {
                let (nx, ny) = (cx + STEP_X[a], cy + STEP_Y[a]);
                if nx < 0 || ny < 0 || nx >= SPAN || ny >= SPAN || !passable(w, self.set.h, level, x, y, x + STEP_X[a], y + STEP_Y[a]) {
                    continue;
                }
                let up = level[(y + STEP_Y[a]) as usize * w + (x + STEP_X[a]) as usize] - level[t];
                let nd = d + still + flat * if up > 0 { 1.0 + (UPHILL - 1.0) * (1.9 - 1.6 * climbs) } else { 1.0 };
                let k = (ny * SPAN + nx) as usize;
                if nd < dist[k] {
                    dist[k] = nd;
                    prev[k] = c;
                    heap.push(Node(nd, k as i32));
                }
            }
        }
        let target = target?;
        let mut c = target;
        while prev[c as usize] != start && c != start {
            c = prev[c as usize];
        }
        Some((c, target))
    }
}
