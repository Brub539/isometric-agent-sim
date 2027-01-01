//! Boats on the water: what they can carry, how wind, current and oars move them, waves, wear and sinking. What
//! a boat can do follows from its parts (BOAT_PARTS). Who builds and uses them: agent/aboard.rs.

use super::owners::Whose;
use super::Kind;
use crate::constants::*;
use crate::simulation::World;

/// What the parts of a boat come to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Able {
    pub long: f64,
    pub weight: f64,
    pub room: f64,
    pub seats: i32,
    pub oars: i32,
    pub sails: f64,
    /// The share of the waves that stays out.
    pub dry: f64,
}

/// What a boat with so many of each part can do.
pub fn able(parts: &[f64; BOAT_KINDS]) -> Able {
    let sum = |of: fn(&BoatPart) -> f64| BOAT_PARTS.iter().zip(parts).map(|(p, n)| of(p) * n).sum::<f64>();
    let long = parts[HULL];
    Able {
        long,
        weight: sum(|p| p.weight),
        room: sum(|p| p.room).max(0.0),
        seats: sum(|p| p.seats as f64) as i32,
        oars: sum(|p| p.oars as f64) as i32,
        sails: sum(|p| p.sails),
        dry: if long > 0.0 { (sum(|p| p.dry) / long).min(0.8) } else { 0.0 },
    }
}

/// The most of a part that a hull of this length takes.
pub fn most_of(part: usize, long: f64) -> f64 {
    let p = &BOAT_PARTS[part];
    if part == HULL {
        p.most as f64
    } else {
        (p.per_hull * long).ceil().min(p.most as f64)
    }
}

/// How much of a sail's best a course gives that lies so to the wind: 1 before it, 0 against it.
pub fn drives(cosine: f64, mast: bool) -> f64 {
    if mast {
        ((cosine + 0.5) / 1.2).clamp(0.0, 1.0)
    } else {
        cosine.max(0.0)
    }
}

impl World {
    pub fn able(&self, b: usize) -> Able {
        able(&self.boats.parts[b])
    }

    pub fn boat_tile(&self, b: usize) -> usize {
        self.boats.y[b] as usize * self.set.w + self.boats.x[b] as usize
    }

    /// The row of the boat with this number.
    pub fn boat_row(&self, number: i32) -> Option<usize> {
        (0..self.boats.len()).find(|&b| number >= 0 && self.boats.number[b] == number)
    }

    /// The room that all goods in boat b take, in loads.
    pub fn cargo(&self, b: usize) -> f64 {
        let v = &self.boats;
        let loose = (v.food[b] - BARREL * self.casks(b).food).max(0.0);
        v.wood[b] + v.stone[b] + v.ore[b] + loose / FOOD_LOAD + BARREL_LOAD * v.barrels[b] + self.tackle(b)
    }

    /// Everything that weighs it down, itself among it, in loads.
    pub fn burdened(&self, b: usize) -> f64 {
        let v = &self.boats;
        let a = &self.agents;
        let aboard = (0..a.len()).filter(|&i| a.boat[i] == b as i32 && a.energy[i] > 0.0);
        let people: f64 = aboard.map(|i| BODY_LOAD * a.mass[i] + a.load[i]).sum();
        let goods = v.wood[b] + v.stone[b] + v.ore[b] + (v.food[b] + v.whole[b]) / FOOD_LOAD + 0.2 * v.barrels[b];
        self.able(b).weight + people + goods + FULL_OF_WATER * v.water[b] * v.parts[b][HULL]
    }

    /// How much slower than with one person in a boat of one length this weight makes it.
    fn resists(weight: f64) -> f64 {
        let one = HULL_DRAG + BOAT_PARTS[HULL].weight + BODY_LOAD;
        ((HULL_DRAG + weight) / one).sqrt()
    }

    /// Where water carries whatever floats on tile t, in tiles a tick: rivers, and whatever else flows.
    pub fn current(&self, t: usize) -> (f64, f64) {
        if self.map.kind[t] == SEA || self.map.kind[t] == FRESH && self.tiles.wet[t] {
            self.map.carries(t)
        } else {
            (0.0, 0.0)
        }
    }

    /// Tiles a tick that wind and sail give a boat of this weight on a course, given as a step one tile long.
    pub fn under_sail(&self, able: &Able, weight: f64, (dx, dy): (f64, f64)) -> f64 {
        let (wx, wy) = self.wind_now();
        let hard = (wx * wx + wy * wy).sqrt();
        if hard < 0.05 {
            return 0.0;
        }
        let cosine = (dx * wx + dy * wy) / hard;
        let sails = if able.sails > 0.0 { able.sails } else { CLOAK };
        SAIL_SPEED * hard.min(1.5) * (sails / able.long.max(1.0).sqrt()).sqrt() * drives(cosine, able.sails > 0.0) / World::resists(weight)
    }

    /// Tiles a tick that rowers of so much strength together give it.
    pub fn under_oars(weight: f64, pull: f64) -> f64 {
        ROW_SPEED * pull.sqrt() / World::resists(weight)
    }

    /// What it takes to go over water from one tile to another in this boat, one rowing, by the wind as it is now:
    /// tiles, ticks, and whether the wind does the work.
    pub fn voyage_cost(&self, b: usize, from: usize, to: usize) -> Option<(f64, f64, bool)> {
        let able = self.able(b);
        let tiles = self.water_way(from, to, able.long)?;
        let ((x, y), (u, v)) = (self.map.grid.place(from), self.map.grid.place(to));
        let far = (((u - x).pow(2) + (v - y).pow(2)) as f64).sqrt().max(1.0);
        let way = ((u - x) as f64 / far, (v - y) as f64 / far);
        let weight = self.burdened(b).max(able.weight + BODY_LOAD);
        let pushed = WINDAGE * (way.0 * self.air.now[0] + way.1 * self.air.now[1]) / World::resists(weight);
        let free = self.under_sail(&able, weight, way) + pushed;
        let well = 0.5 * (GOES_WELL[0] + GOES_WELL[1]);
        let speed = if free >= well { free } else { free.max(0.0).max(World::under_oars(weight, 1.0) + free) };
        Some((tiles, tiles / speed.clamp(0.03, self.most_speed(b)), free >= well))
    }

    fn most_speed(&self, b: usize) -> f64 {
        HULL_SPEED * self.boats.parts[b][HULL].max(1.0).sqrt()
    }

    /// Whoever steers, if they are awake and still aboard.
    pub fn helmsman(&self, b: usize) -> Option<usize> {
        let i = usize::try_from(self.boats.helm[b]).ok()?;
        let a = &self.agents;
        (a.boat[i] == b as i32 && a.energy[i] > 0.0 && a.asleep[i] <= 0).then_some(i)
    }

    /// All boats go on for a tick.
    pub(crate) fn move_boats(&mut self) {
        if !self.boating {
            return;
        }
        if self.shores.stale && self.tick % self.every(SOIL_EVERY) == 0 {
            self.find_shores();
            (0..self.boats.len()).for_each(|b| self.follow_the_water(b));
        }
        for b in 0..self.boats.len() {
            if self.boats.number[b] < 0 {
                continue;
            }
            if self.boats.parts[b][HULL] < 1.0 {
                // What is left on the stocks rots.
                self.boats.sound[b] -= HULL_WEARS;
            } else {
                self.count_crew(b);
                if !self.boats.tied[b] {
                    self.sail_on(b);
                }
                self.ride_waves(b);
            }
            if self.boats.number[b] >= 0 && self.boats.sound[b] <= 0.0 {
                self.sink(b);
            }
        }
        for i in 0..self.agents.len() {
            if let Ok(b) = usize::try_from(self.agents.boat[i]) {
                if self.agents.energy[i] <= 0.0 || self.boats.number[b] < 0 {
                    self.agents.boat[i] = -1;
                } else {
                    (self.agents.x[i], self.agents.y[i]) = (self.boats.x[b], self.boats.y[b]);
                }
            }
        }
    }

    /// A boat goes out with the water that shrinks under it, and lies dry only where none is left near by.
    fn follow_the_water(&mut self, b: usize) {
        let afloat = self.boats.number[b] >= 0 && self.boats.parts[b][HULL] >= 1.0;
        if !afloat || self.shores.basin[self.boat_tile(b)] >= 0 {
            return;
        }
        let (grid, t) = (self.map.grid, self.boat_tile(b));
        let (x, y) = grid.place(t);
        let near = (-3i32..=3).flat_map(|dy| (-3i32..=3).map(move |dx| (dx, dy))).filter_map(|(dx, dy)| {
            let m = grid.tile(x + dx, y + dy)?;
            let falls = self.map.level[t] - self.map.level[m];
            (self.shores.basin[m] >= 0 && (0..=1).contains(&falls)).then_some((dx * dx + dy * dy, m))
        });
        if let Some((_, m)) = near.min() {
            (self.boats.x[b], self.boats.y[b]) = grid.centre(m);
        }
    }

    fn count_crew(&mut self, b: usize) {
        let a = &self.agents;
        self.boats.crew[b] = (0..a.len()).filter(|&i| a.boat[i] == b as i32 && a.energy[i] > 0.0 && !a.carried[i]).count() as i32;
        if self.helmsman(b).is_none() {
            self.boats.helm[b] = -1;
        }
        // A claim lapses, and whatever nobody uses is anybody's.
        if self.tick - self.boats.kept[b] > BOAT_LEFT {
            self.boats.whose[b] = Whose::Nobody.code();
        }
    }

    fn sail_on(&mut self, b: usize) {
        let t = self.boat_tile(b);
        let (able, weight) = (self.able(b), self.burdened(b));
        let steers = self.helmsman(b).is_some();
        let to = usize::try_from(self.boats.to[b]).ok().filter(|_| steers);
        let next = to.filter(|&to| to != t).and_then(|to| self.next_water(t, to, able.long)).or(to.filter(|&to| to == t));
        let (x, y) = (self.boats.x[b], self.boats.y[b]);
        let resists = World::resists(weight);
        let (wind, stream) = (self.air.now, self.current(t));
        let pushed = WINDAGE / resists;
        // Whoever fishes lets a stone down on a rope.
        let held = if self.boats.lines[b] > 0 { ANCHORED } else { 1.0 };
        let drift = (held * (stream.0 + pushed * wind[0]), held * (stream.1 + pushed * wind[1]));
        let (mut vx, mut vy, mut sail, mut far) = (drift.0, drift.1, 0.0, f64::MAX);
        if let Some(next) = next {
            let (cx, cy) = self.map.grid.centre(next);
            let (dx, dy) = (cx - x, cy - y);
            far = (dx * dx + dy * dy).sqrt();
            if far > 1e-6 {
                let way = (dx / far, dy / far);
                let blown = self.under_sail(&able, weight, way);
                let rowed = World::under_oars(weight, self.boats.pull[b]);
                let speed = (blown + rowed).min(self.most_speed(b));
                sail = blown / (blown + rowed).max(1e-9);
                (vx, vy) = (vx + way.0 * speed, vy + way.1 * speed);
                self.misses_a_mast(b, &able, way);
            }
        }
        let speed = (vx * vx + vy * vy).sqrt();
        (self.boats.sail[b], self.boats.speed[b]) = (if speed > 0.0 { sail } else { 0.0 }, speed);
        (self.boats.pull[b], self.boats.rowers[b]) = (0.0, 0);
        if speed <= 1e-6 {
            return;
        }
        // Nobody shoots past the tile that they steer for.
        let short = (far / speed).min(1.0).max(if far < 0.05 { 0.0 } else { 0.1 });
        let moved = self.slide(b, x + vx * short, y + vy * short) || self.slide(b, x + vx * short, y) || self.slide(b, x, y + vy * short);
        if moved {
            // The bow comes round by and by.
            let (bx, by) = (0.7 * self.boats.bow_x[b] + 0.3 * vx / speed, 0.7 * self.boats.bow_y[b] + 0.3 * vy / speed);
            let long = (bx * bx + by * by).sqrt();
            if long > 0.05 {
                (self.boats.bow_x[b], self.boats.bow_y[b]) = (bx / long, by / long);
            } else {
                (self.boats.bow_x[b], self.boats.bow_y[b]) = (vx / speed, vy / speed);
            }
        } else {
            self.boats.speed[b] = 0.0;
        }
    }

    fn misses_a_mast(&mut self, b: usize, able: &Able, (dx, dy): (f64, f64)) {
        let helps = dx * self.air.now[0] + dy * self.air.now[1];
        if able.sails < most_of(MAST, able.long) && helps > 0.3 {
            self.boats.missed[b][MAST] += 0.02;
        }
    }

    /// Moves boat b there if that is water at its level, or one level lower: down a fall, which breaks it.
    fn slide(&mut self, b: usize, x: f64, y: f64) -> bool {
        let from = self.boat_tile(b);
        let Some(to) = self.map.grid.tile(x.floor() as i32, y.floor() as i32) else { return false };
        let falls = self.map.level[from] - self.map.level[to];
        if to != from && (!self.floats(to) || !(0..=1).contains(&falls)) {
            return false;
        }
        if falls == 1 {
            self.boats.sound[b] -= FALL_BREAKS;
            self.boats.water[b] += 0.2;
        }
        (self.boats.x[b], self.boats.y[b]) = (x, y);
        true
    }

    /// How high the waves are on tile t: with the square of the wind, and with the distance from the shore.
    pub fn waves(&self, t: usize) -> f64 {
        let [x, y] = self.air.now;
        let open = (self.shores.out[t].saturating_sub(1) as f64 / OPEN_WATER).min(1.0);
        (x * x + y * y) * open
    }

    /// Waves come over the side, the more the fuller it is and the shorter; old hulls leak.
    fn ride_waves(&mut self, b: usize) {
        let t = self.boat_tile(b);
        let (able, waves) = (self.able(b), self.waves(t));
        let crowd = (self.boats.crew[b] - able.seats).max(0) as f64;
        let full = (self.cargo(b) + crowd) / able.room.max(0.5);
        let comes = waves * (1.0 - able.dry) * (0.45 + LOW_IN_THE_WATER * full * full) / able.long.max(1.0).sqrt();
        let over = (comes - RIDES).max(0.0);
        if over > 0.0 && self.boats.crew[b] > 0 {
            self.boats.missed[b][HULL] += 0.01 * over;
        }
        let leaks = if self.boats.sound[b] < LEAKS { LEAKING } else { 0.0 };
        let crew = self.boats.crew[b] > 0;
        // What lies tied up dries out by itself, and rain fills whatever nobody looks after.
        let dries = if waves < 0.2 && !crew && leaks == 0.0 { 1.0 / 400.0 } else { 0.0 };
        self.boats.water[b] = (self.boats.water[b] + SHIPS_WATER * over + leaks - dries).max(0.0);
        let strains = if self.weather[0] > 0 { 1.0 + (STORM_STRAINS - 1.0) * (waves / 3.0).min(1.0) } else { 1.0 };
        self.boats.sound[b] -= HULL_WEARS * strains;
        self.goods_spoil(b, able.dry);
        if self.boats.water[b] >= 1.0 {
            self.sink(b);
        }
    }

    pub(crate) fn settle_cargo(&mut self, b: usize) {
        if self.boats.food[b] < WITHERED {
            (self.boats.food[b], self.boats.look[b]) = (0.0, -1);
        }
        self.boats.cured[b] = self.boats.cured[b].min(self.boats.food[b]);
    }

    /// Boat b goes down with everything in it. Whoever was aboard has to swim.
    fn sink(&mut self, b: usize) {
        let t = self.boat_tile(b);
        let afloat = self.boats.parts[b][HULL] >= 1.0;
        for i in 0..self.agents.len() {
            if self.agents.boat[i] == b as i32 {
                self.agents.boat[i] = -1;
                self.agents.cask[i] = false;
            }
        }
        if afloat {
            let who = match Whose::from(self.boats.whose[b]) {
                Whose::House(h) => (0..self.agents.len()).find(|&i| self.agents.energy[i] > 0.0 && self.agents.house[i] == h),
                _ => None,
            };
            self.note(Kind::Sank, who.map_or(-1, |i| self.agents.uid[i]), -1, t);
        }
        self.boats.clear(b);
    }
}
