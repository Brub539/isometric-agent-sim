//! Spears, bows and shields: making them, taking them up and putting them down, what carrying them
//! costs, and what a shield stops.

use super::senses::direction;
use crate::constants::*;
use crate::simulation::World;
use crate::world::owners::Whose;
use crate::world::Kind;

/// What can be made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Craft {
    /// Out of stones that lie here.
    Tool,
    /// Out of reeds, or of bark.
    Bucket,
    /// Out of a load of ore, at a fire.
    Iron,
    /// Out of a rough stone that one carries.
    Blocks,
    /// Out of a load of wood that one carries, at home.
    Barrel,
    /// Out of a branch, where trees stand.
    Spear,
    /// With its arrows, out of a load of wood that one carries, and points of stone or iron.
    Bow,
    /// Out of a hide, from a kill that lies here or is in the hands.
    Shield,
    /// Out of a piece of wood that one carries: a post that says whose land it is.
    Post,
    /// Out of a load of wood that one carries, under a roof: a drum to call others with.
    Drum,
    /// Out of the same: a ladder, against a step that is too tall to climb.
    Ladder,
    /// Not a thing, but food that keeps: out of salt, at home.
    Salting,
    /// Out of a piece of wood that one carries and a sharp edge.
    Pick,
    /// Out of a hide, reeds or bark: to carry food and water in.
    Pack,
    /// For cattle that work, see goals/teams.rs: a plow, a sledge, and teaching one of them. Made only by whoever set out to.
    Plow,
    Sledge,
    Lesson,
    /// Clay for pots, at the water's edge, and the pots, at home.
    Clay,
    Pots,
}

const FOR_TEAMS: [Craft; 3] = [Craft::Plow, Craft::Sledge, Craft::Lesson];

impl World {
    /// Tiles within which a blow of i lands.
    pub fn blow_reach(&self, i: usize) -> f64 {
        REACH + (SPEAR_REACH - REACH) * self.agents.spear[i].min(1.0)
    }

    /// How many times harder than bare hands i strikes with a spear.
    pub fn spear_blow(&self, i: usize) -> f64 {
        let hands = if self.agents.shield[i] > 0.0 { ONE_HANDED } else { 1.0 };
        1.0 + SPEAR_BLOW * hands * self.agents.spear[i]
    }

    fn carries(&self, i: usize, shares: [f64; 3]) -> f64 {
        let a = &self.agents;
        let there = [a.spear[i], a.bow[i], a.shield[i]].map(|sound| (sound > 0.0) as u8 as f64);
        1.0 - there.iter().zip(shares).map(|(there, share)| there * share).sum::<f64>()
    }

    /// The share of its pace that is left to i with all it carries.
    pub fn unburdened(&self, i: usize) -> f64 {
        self.carries(i, SLOWS)
    }

    /// The most food that i can hold beside its weapons. Of grain it carries sheaves, that feed for longer.
    pub fn arms_full(&self, i: usize) -> f64 {
        if self.agents.cask[i] {
            return BARREL;
        }
        let pail = if self.agents.bucket[i] > 0.0 { PAIL_FILLS } else { 0.0 };
        self.basket(i) * self.lightness(i) * HANDS * self.agents.mass[i] * ((self.carries(i, FILLS) - pail).max(0.0) + self.pack_room(i))
    }

    /// How much more food there is in an armful of what i holds than in one of leaves or meat: grain is dry and bound in sheaves.
    pub(crate) fn lightness(&self, i: usize) -> f64 {
        1.0 + (self.sheaves - 1.0) * if self.agents.held[i] > 0.0 { self.agents.held_dry[i] } else { 0.0 }
    }

    pub fn turn_to(&mut self, i: usize, (x, y): (f64, f64)) {
        let (dx, dy) = (x - self.agents.x[i], y - self.agents.y[i]);
        if dx != 0.0 || dy != 0.0 {
            self.agents.facing[i] = direction(dx, dy) as u8;
        }
    }

    /// Does the shield of i stand between it and a point? Whoever is on the same spot is past it.
    pub fn covered(&self, i: usize, (x, y): (f64, f64)) -> bool {
        let a = &self.agents;
        let (dx, dy) = (x - a.x[i], y - a.y[i]);
        let way = a.facing[i] as usize;
        let ahead = dx * DX[way] + dy * DY[way];
        let ready = !a.drawn[i] && a.asleep[i] <= 0;
        a.shield[i] > 0.0 && ready && ahead > FRONT * (dx * dx + dy * dy).sqrt()
    }

    /// What is left of a wound that comes at i from a point, after its shield. Then i turns to where
    /// it came from.
    pub fn parry(&mut self, i: usize, wound: f64, from: (f64, f64), who: i32) -> f64 {
        if !self.set.has(WEAPONS) {
            return wound;
        }
        let stopped =
            self.covered(i, from) && self.rng.unit() < COVERS * self.agents.shield[i].min(1.0);
        self.turn_to(i, from);
        if !stopped {
            return wound;
        }
        self.agents.shield[i] = (self.agents.shield[i] - SPLINTERS * wound).max(0.0);
        self.note(Kind::Blocked, who, self.agents.uid[i], self.tile(i));
        0.0
    }

    /// The weapons that lie on tile t.
    pub fn arms_on(&self, t: usize) -> Option<usize> {
        usize::try_from(self.tiles.arms[t]).ok()
    }

    /// What i makes here. The material says what it can be, so whoever wants something else goes where
    /// that is found, or takes something else into its hands. Everything but the first stone tool takes
    /// a sharp one.
    pub fn craft(&self, i: usize, t: usize) -> Option<Craft> {
        let a = &self.agents;
        if let Some(&what) = FOR_TEAMS.iter().find(|&&what| a.makes[i] == 1 + what as u8) {
            return self.can_do_for_team(i, what).then_some(what);
        }
        let sharp = a.tool[i] >= CARVES;
        let armed = self.set.has(WEAPONS) && sharp;
        let log = self.has_wood(i, BOW_WOOD);
        let hide = |look: i8| look == MEAT as i8;
        let shield = armed && a.shield[i] < 1.0;
        let found = [
            (hide(a.held_look[i]) && shield, Craft::Shield),
            (self.can_smelt(i, t), Craft::Iron),
            (self.can_dress(i), Craft::Blocks),
            (self.can_cooper(i, t), Craft::Barrel),
            (armed && log && self.lacks_arrows(i), Craft::Bow),
            (self.can_knap(i, t), Craft::Tool),
            (hide(self.tiles.pile_look[t]) && self.home_on(t).is_none() && shield, Craft::Shield),
            (self.map.reeds_at(t) && self.can_hollow(i), Craft::Bucket),
            ((hide(a.held_look[i]) || self.home_on(t).is_none() && (hide(self.tiles.pile_look[t]) || self.map.reeds_at(t))) && self.can_sew(i), Craft::Pack),
            // A bucket of bark nobody makes by the way either.
            (self.has_buckets && a.makes[i] == 1 + Craft::Bucket as u8 && self.map.trees_at(t) && self.can_hollow(i), Craft::Bucket),
            (a.makes[i] == 1 + Craft::Pack as u8 && self.map.trees_at(t) && self.can_sew(i), Craft::Pack),
            (armed && self.map.trees_at(t) && a.spear[i] < 1.0, Craft::Spear),
            // Nobody puts one up by the way: only whoever has set out to.
            (a.makes[i] == 1 + Craft::Post as u8 && self.can_post(i, t), Craft::Post),
            (a.makes[i] == 1 + Craft::Drum as u8 && self.can_hollow_log(i, t), Craft::Drum),
            (a.makes[i] == 1 + Craft::Ladder as u8 && self.can_ladder(i), Craft::Ladder),
            (a.makes[i] == 1 + Craft::Salting as u8 && self.can_salt(i, t), Craft::Salting),
            (a.makes[i] == 1 + Craft::Pick as u8 && self.can_make_pick(i), Craft::Pick),
            (a.makes[i] == 1 + Craft::Clay as u8 && self.can_dig_clay(i, t), Craft::Clay),
            (a.makes[i] == 1 + Craft::Pots as u8 && self.can_bake(i, t), Craft::Pots),
        ];
        let makes = a.makes[i];
        let wished = |what: Craft| makes == 0 || makes == 1 + what as u8;
        found.into_iter().find(|&(can, what)| can && wished(what)).map(|(_, what)| what)
    }

    fn lacks_arrows(&self, i: usize) -> bool {
        let a = &self.agents;
        a.bow[i] < 1.0 || a.points[i] >= FLETCHED && a.arrows[i] + FLETCHED <= QUIVER
    }

    /// Are there stones here that i has a use for: to sharpen its tool, or for the points of arrows? An
    /// iron edge needs none.
    fn can_knap(&self, i: usize, t: usize) -> bool {
        let a = &self.agents;
        let blunt = a.tool[i] < 1.0 && (a.iron[i] <= 0.0 || a.tool[i] < CARVES);
        let points = self.set.has(WEAPONS) && a.points[i] + a.arrows[i] + KNAPPED <= QUIVER;
        self.stones_at(t) && (blunt || points && a.iron[i] <= 0.0)
    }

    /// Works on what the material at hand makes. Returns the energy it took.
    pub fn make(&mut self, i: usize, t: usize) -> f64 {
        let Some(what) = self.craft(i, t) else { return 0.0 };
        match what {
            Craft::Plow | Craft::Sledge | Craft::Lesson => return self.work_for_team(i, t, what),
            Craft::Tool => return self.make_tool(i, t),
            Craft::Bucket => return self.hollow(i),
            Craft::Iron => return self.smelt(i, t),
            Craft::Blocks => return self.dress(i),
            Craft::Barrel => return self.cooper(i, t),
            Craft::Post => return self.work_on_post(i, t),
            Craft::Drum => return self.hollow_log(i, t),
            Craft::Ladder => return self.work_on_ladder(i),
            Craft::Salting => return self.put_salt(i, t),
            Craft::Pick => return self.make_pick(i),
            Craft::Pack => return self.sew_pack(i, t),
            Craft::Clay => return self.dig_clay(i),
            Craft::Pots => return self.bake(i, t),
            Craft::Bow => self.free_hands(i, true),
            Craft::Spear | Craft::Shield => self.free_hands(i, false),
        }
        let pace = self.pace_at(i, WOODWORK);
        self.practise(i, WOODWORK);
        let a = &mut self.agents;
        match what {
            Craft::Bow => {
                a.bow[i] = (a.bow[i] + pace * BOW_WORK).min(1.0);
                if a.points[i] >= FLETCHED && a.arrows[i] + FLETCHED <= QUIVER {
                    a.arrows[i] += FLETCHED;
                    a.points[i] -= FLETCHED;
                }
            }
            Craft::Shield => a.shield[i] = (a.shield[i] + pace * SHIELD_WORK).min(1.0),
            _ => a.spear[i] = (a.spear[i] + pace * SPEAR_WORK).min(1.0),
        }
        a.worked[i] = true;
        if what == Craft::Bow {
            self.use_wood(i, BOW_WOOD);
        }
        self.blunt(i, CARVING);
        WORK_COST
    }

    /// A bow takes both hands, so nobody has one beside a spear or a shield.
    fn free_hands(&mut self, i: usize, for_bow: bool) {
        let a = &self.agents;
        if if for_bow { a.spear[i] + a.shield[i] > 0.0 } else { a.bow[i] > 0.0 } {
            self.lay_down(i);
        }
    }

    /// Do weapons lie here that are better than its own? Whoever has a bow looks for a bow, whoever has
    /// a spear or a shield for those, and whoever has nothing for the soundest. Says whether it is a
    /// bow.
    pub fn finds_arms(&self, i: usize, t: usize) -> Option<bool> {
        let k = self.arms_on(t).filter(|_| self.set.has(WEAPONS))?;
        let (a, g) = (&self.agents, &self.arms);
        let more = a.arrows[i] + 1.0 <= QUIVER && g.arrows[k] >= 1.0;
        let bow = g.bow[k] > a.bow[i] + CARVES || a.bow[i] > 0.0 && more;
        let rest = g.spear[k] > a.spear[i] + CARVES || g.shield[k] > a.shield[i] + CARVES;
        if a.bow[i] > 0.0 {
            return bow.then_some(true);
        }
        if a.spear[i] + a.shield[i] > 0.0 || g.spear[k].max(g.shield[k]) > g.bow[k] {
            return rest.then_some(false);
        }
        bow.then_some(true)
    }

    /// Takes up what lies here where it is better, and leaves its own.
    pub fn take_arms(&mut self, i: usize, t: usize) {
        let Some(bow) = self.finds_arms(i, t) else { return };
        let k = self.tiles.arms[t] as usize;
        let (a, g) = (&mut self.agents, &mut self.arms);
        let trade = |mine: &mut f64, there: &mut f64| {
            if *there > *mine + CARVES {
                std::mem::swap(mine, there);
            }
        };
        if bow {
            trade(&mut a.bow[i], &mut g.bow[k]);
            let some = g.arrows[k].min(QUIVER - a.arrows[i]);
            a.arrows[i] += some;
            g.arrows[k] -= some;
        } else {
            trade(&mut a.spear[i], &mut g.spear[k]);
            trade(&mut a.shield[i], &mut g.shield[k]);
        }
        a.worked[i] = true;
        self.watch_goods(i, t, Whose::from(self.arms.whose[k]));
    }

    pub fn is_armed(&self, i: usize) -> bool {
        let a = &self.agents;
        a.spear[i] > 0.0 || a.bow[i] > 0.0 || a.shield[i] > 0.0
    }

    /// The row for what lies on tile t, a new one if there is none.
    pub(crate) fn arms_row(&mut self, t: usize) -> usize {
        self.arms_on(t).unwrap_or_else(|| {
            let k = self.arms_free.pop().map_or_else(|| self.arms.push(), |k| k as usize);
            self.arms.clear(k);
            self.arms.tile[k] = t as u32;
            self.tiles.arms[t] = k as i32;
            k
        })
    }

    /// Everything goes to the ground. Of two of a kind only the better one is worth keeping.
    pub fn lay_down(&mut self, i: usize) {
        if !self.set.has(WEAPONS) || !self.is_armed(i) {
            return;
        }
        let t = self.tile(i);
        let k = self.arms_row(t);
        let a = &self.agents;
        let better = a.spear[i].max(a.bow[i]).max(a.shield[i]);
        let there = self.arms.spear[k].max(self.arms.bow[k]).max(self.arms.shield[k]);
        if better > there || self.arms.whose[k] == 0 {
            (self.arms.whose[k], self.arms.since[k]) = (Whose::Person(a.uid[i]).code(), self.tick);
        }
        let (a, g) = (&mut self.agents, &mut self.arms);
        g.spear[k] = g.spear[k].max(a.spear[i]);
        g.bow[k] = g.bow[k].max(a.bow[i]);
        g.shield[k] = g.shield[k].max(a.shield[i]);
        g.arrows[k] = (g.arrows[k] + a.arrows[i]).min(2.0 * QUIVER);
        (a.spear[i], a.bow[i], a.shield[i], a.arrows[i]) = (0.0, 0.0, 0.0, 0.0);
        a.worked[i] = true;
    }

    /// Wood dries, warps and rots, in the hand and on the ground, but not under a roof.
    pub fn wear_arms(&mut self) {
        if !self.set.has(WEAPONS) {
            return;
        }
        let worn = |sound: &mut f64| *sound = (*sound - WEATHERS).max(0.0);
        for i in 0..self.agents.len() {
            let a = &mut self.agents;
            [&mut a.spear[i], &mut a.bow[i], &mut a.shield[i]].into_iter().for_each(worn);
        }
        for k in 0..self.arms.len() {
            let t = self.arms.tile[k] as usize;
            if self.tiles.arms[t] != k as i32 {
                continue;
            }
            let roofed = self.sheltered(t);
            let g = &mut self.arms;
            let mut each = [&mut g.spear[k], &mut g.bow[k], &mut g.shield[k]];
            if !roofed {
                each.iter_mut().for_each(|sound| worn(sound));
            }
            if each.iter().all(|sound| **sound <= 0.0) && g.horn[k] <= 0.0 {
                self.tiles.arms[t] = -1;
                self.arms_free.push(k as u32);
            }
        }
    }
}
