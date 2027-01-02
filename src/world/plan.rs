//! The plan of a village: lanes, and between them quarters for homes, for fields and for the green. See
//! constants/plan.rs for its measure. People choose what they do and about where; this says which place there keeps
//! homes with homes, fields with fields and the lanes free. Nobody is told to build or to sow anything.

use super::mines::Ware;
use super::squares::{Plot, Why};
use crate::constants::*;
use crate::simulation::World;

/// One quarter, by its number along x and along y.
pub(super) type Quarter = (i32, i32);

/// The quarter that a square lies in, or that the lane on its near sides belongs to.
fn quarter_at((x, y): (i32, i32)) -> Quarter {
    (x.div_euclid(BLOCK_WIDE), y.div_euclid(BLOCK_DEEP))
}

/// Where a square lies in its quarter, from 0 on, or None in a lane.
fn within((x, y): (i32, i32)) -> Option<(i32, i32)> {
    let (a, b) = (x.rem_euclid(BLOCK_WIDE), y.rem_euclid(BLOCK_DEEP));
    (a > 0 && b > 0).then_some((a - 1, b - 1))
}

/// The six lots of a quarter, each with the way that its door looks.
fn lots((qx, qy): Quarter) -> impl Iterator<Item = Plot> {
    (0..2).flat_map(move |row| {
        (0..(BLOCK_WIDE - 1) / LOT).map(move |k| Plot {
            x: qx * BLOCK_WIDE + 1 + LOT * k,
            y: qy * BLOCK_DEEP + 1 + LOT * row,
            wide: LOT,
            deep: LOT,
            way: if row == 0 { 2 } else { 0 },
        })
    })
}

/// The squares of a lot on which a home can be begun: those at the lane.
fn thresholds(lot: Plot) -> impl Iterator<Item = Plot> {
    let y = if lot.way == 0 { lot.y + LOT - 1 } else { lot.y };
    (0..LOT).map(move |k| Plot { x: lot.x + k, y, wide: 1, deep: 1, ..lot })
}

/// Where the fire of a green burns, and where each ware is stacked: wood and stone side by side, apart from the fire.
const HEARTHS: [(i32, i32); 1] = [(1, 1)];
const WOOD_STACK: [(i32, i32); 4] = [(4, 0), (5, 0), (4, 1), (5, 1)];
const STONE_STACK: [(i32, i32); 2] = [(4, 3), (5, 3)];
const EARTH_STACK: [(i32, i32); 1] = [(5, 2)];

impl World {
    fn quarters_wide(&self) -> usize {
        self.map.grid.w.div_ceil(BLOCK_WIDE as usize)
    }

    fn row_of_quarter(&self, (qx, qy): Quarter) -> Option<usize> {
        let (wide, deep) =
            (self.quarters_wide() as i32, self.map.grid.h.div_ceil(BLOCK_DEEP as usize) as i32);
        ((0..wide).contains(&qx) && (0..deep).contains(&qy)).then_some((qy * wide + qx) as usize)
    }

    /// What a quarter is for now.
    fn quarter(&self, q: Quarter) -> u8 {
        self.row_of_quarter(q).and_then(|k| self.quarters.get(k)).copied().unwrap_or(WILD)
    }

    /// The quarters that tile t touches: its own, or both beside a lane, or the four at a crossing.
    fn quarters_by(&self, t: usize) -> impl Iterator<Item = Quarter> {
        let (x, y) = self.map.grid.place(t);
        let (qx, qy) = quarter_at((x, y));
        let (left, up) = ((x % BLOCK_WIDE == 0) as i32, (y % BLOCK_DEEP == 0) as i32);
        (qy - up..=qy).flat_map(move |v| (qx - left..=qx).map(move |u| (u, v)))
    }

    pub fn in_lane(&self, t: usize) -> bool {
        self.on_plan && within(self.map.grid.place(t)).is_none()
    }

    /// Is tile t in a lane beside something that people have made?
    pub fn lane_in_use(&self, t: usize) -> bool {
        self.in_lane(t) && self.quarters_by(t).any(|q| self.quarter(q) != WILD)
    }

    /// Ground that is kept clear of whatever comes up by itself: the green, and what is set aside. Elsewhere wild plants
    /// may stand between the homes and in the lanes until feet have worn the ground: villages live on those.
    pub fn kept_clear(&self, t: usize) -> bool {
        self.meant_for(t) >= GREEN
    }

    /// What the quarter of tile t is for, if t is no lane.
    pub fn meant_for(&self, t: usize) -> u8 {
        let s = self.map.grid.place(t);
        if self.on_plan && within(s).is_some() {
            self.quarter(quarter_at(s))
        } else {
            WILD
        }
    }

    /// The squares of all fields that lie in one quarter with tile t, or just its own.
    pub(super) fn fields_around(&self, t: usize) -> Vec<usize> {
        if !self.on_plan {
            return self.block_of_field(t).collect();
        }
        if self.in_lane(t) {
            vec![t]
        } else {
            self.squares_of(quarter_at(self.map.grid.place(t))).collect()
        }
    }

    /// Which field of its quarter a square belongs to.
    pub(super) fn field_number(&self, t: usize) -> (i32, i32) {
        let [wide, deep] = self.sizes[A_FIELD].map(|n| n as i32);
        let (x, y) = self.map.grid.place(t);
        within((x, y))
            .filter(|_| self.on_plan)
            .map_or((x / wide, y / deep), |(a, b)| (a / wide, b / deep))
    }

    /// Can the ground of tile t be made a field? Among homes what is free can be a garden, except before a door: people
    /// live on what grows close to where they sleep.
    pub fn may_till(&self, t: usize) -> bool {
        let free = || self.home_on(t).is_none() && self.site_on(t).is_none() && !self.before_a_door(t);
        let may = !self.on_plan
            || !self.in_lane(t)
                && match self.meant_for(t) {
                    HOMES_HERE => free(),
                    what => matches!(what, WILD | FIELDS_HERE),
                };
        may && self.keeps_bed(t)
    }

    /// Why the plan keeps this building off tile t.
    pub(super) fn off_plan(&self, what: usize, t: usize) -> Why {
        let taken = match what {
            _ if !self.on_plan => false,
            A_WALL if self.ring_on(t) != NO_RING => true, // that is for the village to build
            A_WALL | A_TOWER => {
                self.lane_in_use(t) && !self.on_edge(t)
                    || matches!(self.meant_for(t), HOMES_HERE | GREEN | PENS | GRAVES | CENTER_HERE)
            }
            A_FIELD => !self.may_till(t),
            A_WINDBREAK..=A_HOUSE => {
                self.lane_in_use(t) || !matches!(self.meant_for(t), WILD | HOMES_HERE)
            }
            A_CENTER => self.in_lane(t) || matches!(self.meant_for(t), PENS | GRAVES | HOMES_HERE),
            _ => self.in_lane(t) || matches!(self.meant_for(t), PENS | GRAVES | CENTER_HERE),
        };
        if taken {
            Why::Lane
        } else {
            Why::Free
        }
    }

    /// Something new stands on tile t: if the quarter was for nothing yet, it is for this now.
    pub(super) fn takes_quarter(&mut self, t: usize, what: u8) {
        let s = self.map.grid.place(t);
        if !self.on_plan || within(s).is_none() || self.quarter(quarter_at(s)) != WILD {
            return;
        }
        if let Some(k) = self.row_of_quarter(quarter_at(s)) {
            self.quarters[k] = what;
        }
    }

    /// Ground for graves or pens that somebody at tile t sets aside: the quarter that is there for it already, if one is
    /// near, or else a wild one, for graves well away from homes, fields and water, for pens beside a field. Returns a
    /// tile in it.
    pub fn quarter_for(&mut self, what: u8, t: usize) -> Option<usize> {
        if !self.on_plan {
            return None;
        }
        let near: Vec<(i32, Quarter)> = self
            .quarters_near(t, ASIDE_WITHIN)
            .filter(|&(_, q)| self.row_of_quarter(q).is_some())
            .collect();
        let old = near.iter().filter(|&&(_, q)| self.quarter(q) == what).min().map(|n| n.1);
        let q = old.or_else(|| {
            let dry = |q: Quarter| {
                self.squares_of(q)
                    .filter(|&t| {
                        self.map.kind[t] > FRESH && self.map.kind[t] != SNOW && !self.tiles.wet[t]
                    })
                    .count()
            };
            let wild =
                near.iter().filter(|&&(_, q)| self.quarter(q) == WILD && dry(q) >= ASIDE_DRY);
            let costs = wild.map(|&(far, q)| (far as f64 + self.ill_placed(what, q), q));
            costs.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|c| c.1)
        })?;
        let k = self.row_of_quarter(q)?;
        self.quarters[k] = what;
        self.squares_of(q).find(|&t| self.map.kind[t] > FRESH && !self.tiles.wet[t])
    }

    /// Does a pen on these squares keep to the plan? It may take open land and lanes that lead nowhere.
    pub(super) fn has_ground_for_pen(&self, pen: Plot) -> bool {
        let open = |t: usize| if self.in_lane(t) { !self.lane_in_use(t) } else { self.meant_for(t) == WILD };
        !self.on_plan || pen.squares().all(|(x, y)| self.map.grid.tile(x, y).is_some_and(open))
    }

    /// The quarters that a pen on these squares lies in are for pens from now on, or for nothing any more.
    pub(super) fn takes_pen(&mut self, pen: Plot, stays: bool) {
        for t in self.tiles_of(pen).collect::<Vec<_>>() {
            if stays {
                self.takes_quarter(t, PENS);
            } else if self.meant_for(t) == PENS {
                self.give_up_quarter(t);
            }
        }
    }

    /// The quarter that begins on this square is for this from now on.
    pub(super) fn set_quarter(&mut self, corner: (i32, i32), what: u8) {
        if let Some(k) = self.row_of_quarter(quarter_at(corner)).filter(|&k| k < self.quarters.len()) {
            self.quarters[k] = what;
        }
    }

    /// The quarter of tile t is for nothing any more.
    pub fn give_up_quarter(&mut self, t: usize) {
        if let Some(k) = self.row_of_quarter(quarter_at(self.map.grid.place(t))) {
            self.quarters[k] = WILD;
        }
    }

    /// How much there is against setting a quarter aside for this, in tiles that it might as well lie further off.
    fn ill_placed(&self, what: u8, q: Quarter) -> f64 {
        let middle = (q.0 * BLOCK_WIDE + BLOCK_WIDE / 2, q.1 * BLOCK_DEEP + BLOCK_DEEP / 2);
        if what != GRAVES {
            let fields = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .iter()
                .any(|&(a, b)| self.quarter((q.0 + a, q.1 + b)) == FIELDS_HERE);
            return if fields { 0.0 } else { TOO_NEAR };
        }
        let r = GRAVES_APART;
        let around = (-r..=r).flat_map(|b| (-r..=r).map(move |a| (a, b)));
        let near = around.filter_map(|(a, b)| {
            let t = self.map.grid.tile(middle.0 + a, middle.1 + b)?;
            let lived = self.home_on(t).is_some() || self.is_field(t) || self.map.kind[t] <= FRESH;
            lived.then_some(a.abs().max(b.abs()))
        });
        near.min().map_or(0.0, |near| TOO_NEAR * (r + 1 - near) as f64)
    }

    /// Counts anew what stands in each quarter. One where nothing is left is wild again.
    pub fn look_over_quarters(&mut self) {
        if !self.on_plan || self.tick % self.every(SOIL_EVERY) != 0 {
            return;
        }
        let mut has = vec![[0u16; 2]; self.quarters.len()];
        for t in 0..self.tiles.tilled.len() {
            let (home, bed) = (self.tiles.home[t] >= 0, self.is_field(t));
            if home || bed {
                let s = self.map.grid.place(t);
                if within(s).is_some() {
                    has[self.row_of_quarter(quarter_at(s)).unwrap()][(!home) as usize] += 1;
                }
            }
        }
        for (k, [homes, beds]) in has.iter().enumerate() {
            let still = match self.quarters[k] {
                HOMES_HERE => *homes > 0,
                FIELDS_HERE => *beds > 0,
                WILD => false,
                _ => true,
            };
            if !still {
                self.quarters[k] = if *homes > 0 {
                    HOMES_HERE
                } else if *beds > 0 {
                    FIELDS_HERE
                } else {
                    WILD
                };
            }
        }
        self.lay_greens(&has);
        self.lay_pen_grounds();
    }

    /// Ground for pens: the two quarters from q on, one behind the other, and the lane between them.
    fn pen_ground(&self, q: Quarter) -> Plot {
        let (x, y) = (q.0 * BLOCK_WIDE + 1, q.1 * BLOCK_DEEP + 1);
        Plot { x, y, wide: BLOCK_WIDE - 1, deep: 2 * BLOCK_DEEP - 1, way: 0 }
    }

    /// Does somebody have a pen on these squares?
    fn has_pen(&self, ground: Plot) -> bool {
        self.pens.iter().any(|p| p.house >= 0 && p.plot.squares().any(|s| ground.covers(s)))
    }

    /// Each village keeps ground at its edge where the next pen can go, before homes and fields take all there is. Its
    /// people choose whether they make one.
    fn lay_pen_grounds(&mut self) {
        if !self.circle.on {
            return;
        }
        let wide = self.quarters_wide() as i32;
        let place = |k: usize| (k as i32 % wide, k as i32 / wide);
        let all = |w: &World, what: u8| (0..w.quarters.len()).filter(|&k| w.quarters[k] == what).map(place).collect::<Vec<_>>();
        let greens = all(self, GREEN);
        let middle = |q: Quarter| (q.0 * BLOCK_WIDE + BLOCK_WIDE / 2, q.1 * BLOCK_DEEP + BLOCK_DEEP / 2);
        for q in all(self, PENS) {
            let used = [-1, 0].iter().any(|&b| self.has_pen(self.pen_ground((q.0, q.1 + b))));
            if !used && greens.iter().all(|&g| apart_from(q, middle(g)) > PENS_WITHIN) {
                self.quarters[(q.1 * wide + q.0) as usize] = WILD;
            }
        }
        for g in greens {
            let t = self.map.grid.tile(middle(g).0, middle(g).1);
            let Some(t) = t.filter(|&t| self.free_pen_ground(t).next().is_none()) else { continue };
            let near: Vec<(i32, Quarter)> = self.quarters_near(t, PENS_WITHIN).collect();
            let fit = near.into_iter().filter(|&(_, q)| {
                let wild = [q, (q.0, q.1 + 1)].iter().all(|&q| self.row_of_quarter(q).is_some() && self.quarter(q) == WILD);
                wild && self.best_pen_in(self.pen_ground(q)).is_some()
            });
            let costs = fit.map(|(far, q)| (far as f64 + if self.open_side(q).is_some() { 0.0 } else { SHUT_IN }, q));
            if let Some((_, q)) = costs.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))) {
                for b in 0..2 {
                    self.quarters[((q.1 + b) * wide + q.0) as usize] = PENS;
                }
            }
        }
    }

    /// The pieces of ground for pens within reach of tile t on which nobody has one yet.
    fn free_pen_ground(&self, t: usize) -> impl Iterator<Item = Plot> + '_ {
        let all = self.quarters_near(t, PENS_WITHIN).filter(|&(_, q)| self.quarter(q) == PENS && self.quarter((q.0, q.1 + 1)) == PENS);
        all.map(|(_, q)| self.pen_ground(q)).filter(|&ground| !self.has_pen(ground))
    }

    /// Where the next pen would go on the ground that a village near this home keeps for it.
    pub(super) fn ground_for_pen(&self, home: usize) -> Option<Plot> {
        let (x, y) = self.map.grid.place(home);
        let far = |p: &Plot| (p.heart().0 - x).abs().max((p.heart().1 - y).abs());
        let all = self.free_pen_ground(home).filter_map(|ground| self.best_pen_in(ground));
        all.filter(|_| self.on_plan).min_by_key(|p| (far(p), p.x, p.y))
    }

    /// A side of ground for pens on which there is open land, as a step along x and y.
    fn open_side(&self, q: Quarter) -> Option<(i32, i32)> {
        let sides = [(-1, 0), (1, 0), (0, -1), (0, 2)];
        sides.into_iter().find(|&(a, b)| {
            let rows = if b == 0 { 0..2 } else { 0..1 };
            rows.clone().all(|k| {
                let n = (q.0 + a, q.1 + b + k);
                self.row_of_quarter(n).is_some()
                    && self.quarter(n) == WILD
                    && self.squares_of(n).filter(|&t| self.map.kind[t] > FRESH && !self.tiles.wet[t]).count() >= ASIDE_DRY
            })
        })
    }

    /// Where on this ground a pen fits best.
    fn best_pen_in(&self, ground: Plot) -> Option<Plot> {
        let [wide, deep] = [PEN[1], PEN[0]];
        let all = (0..=ground.deep - deep).flat_map(move |b| (0..=ground.wide - wide).map(move |a| (a, b)));
        let all = all.map(|(a, b)| Plot { x: ground.x + a, y: ground.y + b, wide, deep, way: 1 });
        let fit = all.filter_map(|plot| self.grass_in_pen(plot).map(|grass| (grass, plot)));
        fit.max_by_key(|&(grass, plot)| (grass, -plot.x, -plot.y)).filter(|f| f.0 >= PEN_GRASS).map(|f| f.1)
    }

    /// Tiles of grass inside a pen on these squares, or None where none can stand.
    fn grass_in_pen(&self, plot: Plot) -> Option<usize> {
        let inside = |(x, y): (i32, i32)| x > plot.x && x < plot.x + plot.wide - 1 && y > plot.y && y < plot.y + plot.deep - 1;
        let mut grass = 0;
        for s in plot.squares() {
            let t = self.map.grid.tile(s.0, s.1)?;
            let taken = self.home_on(t).is_some() || self.site_on(t).is_some() || self.work_on(t).is_some() || self.is_field(t) || self.before_a_door(t);
            if taken || self.map.kind[t] <= FRESH || self.map.kind[t] == SNOW || self.tiles.rest[t] || self.tiles.grave[t] {
                return None;
            }
            for (dx, dy) in [(1, 0), (0, 1)] {
                let n = self.map.grid.tile(s.0 + dx, s.1 + dy).filter(|_| plot.covers((s.0 + dx, s.1 + dy)));
                if n.is_some_and(|n| (self.map.height(n) - self.map.height(t)).abs() > WALKED) {
                    return None;
                }
            }
            grass += (inside(s) && self.map.kind[t] == GRASS) as usize;
        }
        Some(grass)
    }

    /// Homes that stand together get a green in their middle, and one without homes around it is given up.
    fn lay_greens(&mut self, has: &[[u16; 2]]) {
        let wide = self.quarters_wide() as i32;
        let place = |k: usize| (k as i32 % wide, k as i32 / wide);
        let mut homes = vec![0usize; has.len()];
        for h in (0..self.homes.len()).filter(|&h| self.homes.strength[h] > 0.0) {
            let q = quarter_at(self.map.grid.place(self.homes.tile[h] as usize));
            homes[self.row_of_quarter(q).unwrap()] += 1;
        }
        let around = |(x, y): Quarter, r: i32| {
            (-r..=r).flat_map(move |b| (-r..=r).map(move |a| (x + a, y + b)))
        };
        let near = |w: &World, q: Quarter, r: i32| -> usize {
            around(q, r).filter_map(|q| w.row_of_quarter(q)).map(|k| homes[k]).sum()
        };
        for k in 0..has.len() {
            if self.quarters[k] == GREEN && near(self, place(k), 1) < HOMES_FOR_A_GREEN / 2 {
                self.quarters[k] = WILD;
            }
        }
        let mut free: Vec<(usize, usize)> = (0..has.len())
            .filter(|&k| self.quarters[k] == WILD && near(self, place(k), 1) >= HOMES_FOR_A_GREEN)
            .map(|k| (near(self, place(k), 1), k))
            .collect();
        free.sort_by_key(|&(n, k)| (std::cmp::Reverse(n), k));
        for (_, k) in free {
            let q = place(k);
            let other = around(q, 2).any(|q| self.quarter(q) == GREEN);
            let dry = self
                .squares_of(q)
                .filter(|&t| {
                    self.map.kind[t] > FRESH && !self.tiles.wet[t] && self.map.kind[t] != SNOW
                })
                .count();
            if !other && dry >= GREEN_DRY && self.hearth_of(q).is_some() {
                self.quarters[k] = GREEN;
            }
        }
    }

    /// The tiles of a quarter without its lanes.
    fn squares_of(&self, (qx, qy): Quarter) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = (qx * BLOCK_WIDE + 1, qy * BLOCK_DEEP + 1);
        let all =
            (0..BLOCK_DEEP - 1).flat_map(move |b| (0..BLOCK_WIDE - 1).map(move |a| (x + a, y + b)));
        all.filter_map(|(x, y)| self.map.grid.tile(x, y))
    }

    fn square_in(&self, (qx, qy): Quarter, (a, b): (i32, i32)) -> Option<usize> {
        self.map.grid.tile(qx * BLOCK_WIDE + 1 + a, qy * BLOCK_DEEP + 1 + b)
    }

    /// The quarters no further than so many tiles from tile t, with how far each is.
    pub(super) fn quarters_near(&self, t: usize, reach: i32) -> impl Iterator<Item = (i32, Quarter)> {
        let (x, y) = self.map.grid.place(t);
        let (from, to) = (quarter_at((x - reach, y - reach)), quarter_at((x + reach, y + reach)));
        let all = (from.1..=to.1).flat_map(move |v| (from.0..=to.0).map(move |u| (u, v)));
        all.map(move |q| (apart_from(q, (x, y)), q)).filter(move |&(far, _)| far <= reach)
    }

    fn hearth_of(&self, q: Quarter) -> Option<usize> {
        let dry = |&t: &usize| {
            self.map.kind[t] > FRESH && !self.tiles.wet[t] && self.work_on(t).is_none()
        };
        HEARTHS.iter().filter_map(|&s| self.square_in(q, s)).find(dry)
    }

    /// Where somebody lights a fire who would light one at tile t: in the hearth of the home there, or on the green if
    /// that is near, or else on the nearest square that is no lane and no field.
    pub fn fire_place(&self, t: usize) -> usize {
        if self.home_on(t).is_some() || !self.on_plan {
            return t;
        }
        let green = self.quarters_near(t, AT_HAND).filter(|&(_, q)| self.quarter(q) == GREEN).min();
        let (x, y) = self.map.grid.place(t);
        let at_hand = |&n: &usize| {
            let (u, v) = self.map.grid.place(n);
            (u - x).abs().max((v - y).abs()) <= AT_HAND
        };
        if let Some(hearth) = green.and_then(|(_, q)| self.hearth_of(q)).filter(at_hand) {
            return hearth;
        }
        let free = |n: usize| {
            let dry = self.map.kind[n] > FRESH
                && !self.tiles.wet[n]
                && self.work_on(n).is_none()
                && self.home_on(n).is_none();
            dry && !self.before_a_door(n)
                && !self.on_track(n)
                && !self.beside_ring(n)
                && !matches!(self.meant_for(n), FIELDS_HERE | PENS | GRAVES | CENTER_HERE)
        };
        let near = (-2..=2).flat_map(|b| (-2..=2).map(move |a| (a, b))).filter_map(
            |(a, b): (i32, i32)| {
                self.map
                    .grid
                    .tile(x + a, y + b)
                    .filter(|&n| free(n))
                    .map(|n| (a.abs().max(b.abs()) + self.lane_in_use(n) as i32, n))
            },
        );
        near.min().map_or(t, |n| n.1)
    }

    /// Where a load ends up that somebody puts down on tile t: on the stacks of the green if those are at hand, or beside
    /// the field or the lane, a few steps off. Those steps are not counted: whoever has just dropped it goes on there.
    pub fn puts_it(&self, ware: Ware, t: usize) -> usize {
        if !self.on_plan || self.home_on(t).is_some() {
            return t;
        }
        let (x, y) = self.map.grid.place(t);
        let far = |n: usize| {
            let (u, v) = self.map.grid.place(n);
            (u - x).abs().max((v - y).abs())
        };
        let spots: &[(i32, i32)] = match ware {
            Ware::Wood => &WOOD_STACK,
            Ware::Stone | Ware::Ore | Ware::Lode | Ware::Coal => &STONE_STACK,
            Ware::Earth => &EARTH_STACK,
        };
        let free = |n: usize| {
            let dry = self.map.kind[n] > FRESH && !self.tiles.wet[n] && self.tiles.fire[n] <= 0;
            dry && self.home_on(n).is_none()
                && self.work_on(n).is_none()
                && self.heap_of(ware, n) + 1.0 <= HEAP
        };
        let greens = self.quarters_near(t, AT_HAND).filter(|&(_, q)| self.quarter(q) == GREEN);
        let stacks =
            greens.flat_map(|(_, q)| spots.iter().filter_map(move |&s| self.square_in(q, s)));
        if let Some(stack) =
            stacks.filter(|&n| far(n) <= AT_HAND && free(n)).min_by_key(|&n| (far(n), n))
        {
            return stack;
        }
        let in_the_way = |n: usize| {
            self.lane_in_use(n) || self.meant_for(n) == FIELDS_HERE || self.before_a_door(n) || self.on_track(n)
        };
        if !in_the_way(t) {
            return t;
        }
        let near = -AT_HAND..=AT_HAND;
        let all = near.clone().flat_map(|b| near.clone().map(move |a| (a, b)));
        let all = all.filter_map(|(a, b)| self.map.grid.tile(x + a, y + b));
        // On to a heap that is there already, if there is one.
        let best = all
            .filter(|&n| free(n) && !in_the_way(n))
            .min_by_key(|&n| (!self.lies_a_heap(n), far(n), n));
        best.unwrap_or(t)
    }

    /// The stack of this ware on the green nearest to the store of village v that has room for more.
    pub(super) fn stack_for(&self, v: usize, ware: Ware) -> Option<usize> {
        let store = self.villages.tile[v] as usize;
        let spots: &[(i32, i32)] = if ware == Ware::Wood { &WOOD_STACK } else { &STONE_STACK };
        let free = |n: usize| {
            let dry = self.map.kind[n] > FRESH && !self.tiles.wet[n] && self.tiles.fire[n] <= 0;
            dry && self.home_on(n).is_none() && self.work_on(n).is_none() && self.heap_of(ware, n) + 1.0 <= HEAP
        };
        let greens = self.quarters_near(store, TIDIES_WITHIN).filter(|&(_, q)| self.quarter(q) == GREEN);
        let all = greens.flat_map(|(far, q)| spots.iter().filter_map(move |&s| self.square_in(q, s)).map(move |n| (far, n)));
        all.filter(|&(_, n)| free(n)).min().map(|(_, n)| n)
    }

    /// The lot that a home on this plot may grow into.
    pub(super) fn lot_of(&self, plot: Plot) -> Option<Plot> {
        if !self.on_plan {
            return None;
        }
        lots(quarter_at((plot.x, plot.y)))
            .find(|lot| plot.squares().all(|s| lot.covers(s)) && plot.way == lot.way)
    }

    /// The lot whose home is begun on tile t.
    pub(super) fn begun_on(&self, t: usize) -> Option<Plot> {
        let s = self.map.grid.place(t);
        lots(quarter_at(s)).flat_map(thresholds).find(|&plot| {
            self.on_plan && plot.covers(s) && self.fits_on(A_WINDBREAK, plot, None).is_ok()
        })
    }

    /// Can a home be begun on this square of a lot where nobody lives yet?
    fn free_lot(&self, lot: Plot, plot: Plot) -> bool {
        lot.squares()
            .all(|(x, y)| self.map.grid.tile(x, y).is_none_or(|t| self.home_on(t).is_none()))
            && self.fits_on(A_WINDBREAK, plot, None).is_ok()
    }

    /// The home that i goes on with who would begin one on tile t: its own if that is no hut yet and not far, or one close
    /// by that others have given up.
    pub(super) fn begun_home(&self, i: usize, t: usize) -> Option<usize> {
        if !self.on_plan {
            return None;
        }
        let (x, y) = self.map.grid.place(t);
        let far = |h: usize| {
            let (u, v) = self.map.grid.place(self.homes.tile[h] as usize);
            (u - x).abs().max((v - y).abs())
        };
        let begun = |h: usize| {
            self.homes.strength[h] > 0.0
                && self.homes.strength[h] < HUT
                && self.could_be(h) >= SOUND_HUT
        };
        let own = usize::try_from(self.agents.home[i]).ok().and_then(|t| self.home_on(t));
        let own = own.filter(|&h| {
            far(h) <= GOES_BACK && begun(h) && self.belongs(i, h) && self.homes.owner[h] >= 0
        });
        // A whole hut comes before one that is only begun.
        let whole = |h: usize| self.homes.strength[h] >= HUT;
        let others = || {
            let near = (0..self.homes.len()).filter(|&h| self.homes.strength[h] > 0.0);
            let near = near.filter(|&h| far(h) <= if whole(h) { MOVES_IN } else { LOTS_WITHIN });
            let all = near.filter(|&h| (whole(h) || begun(h)) && self.is_ruin(h) && !self.shut(h));
            all.min_by_key(|&h| (!whole(h), far(h), h))
        };
        own.or_else(others).map(|h| self.homes.tile[h] as usize)
    }

    /// Is there a lot about here on which a home could be begun?
    pub(crate) fn has_lot(&self, t: usize) -> bool {
        self.quarters_near(t, LOT_SEEN).any(|(_, q)| {
            let enough = match self.quarter(q) {
                HOMES_HERE => 1,
                WILD => LOTS_ENOUGH,
                _ => return false,
            };
            lots(q)
                .filter(|&lot| thresholds(lot).any(|plot| self.free_lot(lot, plot)))
                .nth(enough - 1)
                .is_some()
        })
    }

    /// Tiles from here to the next wood, up to a few.
    fn wood_from(&self, t: usize) -> i32 {
        let Ok(wood) = usize::try_from(self.map.wood[t]) else { return WOOD_ANYWHERE };
        let ((x, y), (u, v)) = (self.map.grid.place(t), self.map.grid.place(wood));
        (x - u).abs().max((y - v).abs()).min(WOOD_ANYWHERE)
    }

    /// The best lot for a home that i, or anybody, would begin about here.
    pub(super) fn best_lot(&self, i: Option<usize>, t: usize) -> Option<Plot> {
        self.best_lot_within(LOTS_WITHIN, i, t, |_| true)
    }

    /// The same among those no further off than `reach` that begin on a tile which will do.
    pub(super) fn best_lot_within(
        &self,
        reach: i32,
        i: Option<usize>,
        t: usize,
        will_do: impl Fn(usize) -> bool,
    ) -> Option<Plot> {
        let (tx, ty) = self.map.grid.place(t);
        let here = Plot { x: tx, y: ty, wide: 1, deep: 1, way: 0 };
        let mut best: Option<(f64, Plot)> = None;
        for (_, q) in self.quarters_near(t, reach) {
            let what = self.quarter(q);
            if !matches!(what, WILD | HOMES_HERE) {
                continue;
            }
            let beside = |a: i32, b: i32| self.quarter((q.0 + a, q.1 + b));
            let mut of_all = -AMONG_HOMES;
            if what == WILD {
                if lots(q)
                    .filter(|&lot| thresholds(lot).any(|plot| self.free_lot(lot, plot)))
                    .count()
                    < LOTS_ENOUGH
                {
                    continue;
                }
                let next = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                    .iter()
                    .any(|&(a, b)| matches!(beside(a, b), HOMES_HERE | GREEN));
                let hard = self
                    .squares_of(q)
                    .filter(|&t| self.why_not(A_HUT, t, None) != Why::Free)
                    .count();
                let green = self.squares_of(q).filter(|&t| self.tiles.plant_at[t] >= 0).count();
                of_all = NO_LOT * hard as f64 + PLANTS_THERE * green as f64
                    - if next { NEXT_TO_HOMES } else { 0.0 };
            }
            for (lot, plot) in lots(q).flat_map(|lot| thresholds(lot).map(move |plot| (lot, plot)))
            {
                let far = plot.apart(here) + !plot.covers((tx, ty)) as i32;
                let mut cost = far as f64 + of_all;
                if best.is_some_and(|b| cost - FACES_HOMES - AT_A_FIRE >= b.0)
                    || !self.free_lot(lot, plot)
                {
                    continue;
                }
                let stands = self.map.grid.tile(plot.x, plot.y).unwrap();
                if !will_do(stands) {
                    continue;
                }
                cost -= if self.map.wood_at(stands) { WOOD_THERE } else { 0.0 };
                cost += WOOD_FAR * self.wood_from(stands) as f64;
                let faces = beside(0, if lot.way == 0 { 1 } else { -1 });
                cost -= if matches!(faces, HOMES_HERE | GREEN) { FACES_HOMES } else { 0.0 };
                cost -= if self.tiles.fire[stands] > 0 { AT_A_FIRE } else { 0.0 };
                cost += if self.fits_on(A_HOUSE, lot, None).is_err() { NO_ROOM_LATER } else { 0.0 };
                cost += if i.is_some_and(|i| self.others_hold(i, stands)) {
                    ON_THEIR_LAND
                } else {
                    0.0
                };
                if best.is_none_or(|b| cost < b.0) {
                    best = Some((cost, plot));
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Does a new field on the wild quarter of tile t go on with one that is there? In long lines first: what is plowed is
    /// plowed along x.
    fn goes_on_with_fields(&self, t: usize) -> Option<f64> {
        let (qx, qy) = quarter_at(self.map.grid.place(t));
        let is = |a: i32, b: i32| self.quarter((qx + a, qy + b)) == FIELDS_HERE;
        if is(-1, 0) || is(1, 0) {
            Some(0.0)
        } else {
            (is(0, -1) || is(0, 1)).then_some(BESIDE_FIELDS)
        }
    }

    /// Is tile t bare ground in a wild quarter beside fields, where a new one can be begun?
    pub(super) fn opens_field(&self, t: usize) -> bool {
        self.on_plan
            && !self.in_lane(t)
            && self.meant_for(t) == WILD
            && self.tiles.plant_at[t] < 0
            && self.vacant(t)
            && self.carries_plant(t)
            && self.map.kind[t] > FRESH
            && self.goes_on_with_fields(t).is_some()
            && self.keeps_bed(t)
    }

    /// The bed that somebody works who set out for tile t. That is the plant there if it stands where a field or a garden
    /// can be. Else a field near by that wants work comes first, then a wild plant from which one can begin, then bare
    /// ground beside fields.
    pub(super) fn best_bed(&self, t: usize) -> usize {
        if self.may_till(t) && self.tiles.plant_at[t] >= 0 {
            return t;
        }
        let (x, y) = self.map.grid.place(t);
        let cost = |n: usize| {
            let (u, v) = self.map.grid.place(n);
            let far = (u - x).abs().max((v - y).abs());
            if far > FIELDS_WITHIN || self.work_on(n).is_some_and(|k| !self.works.gate[k]) {
                return None;
            }
            let f = if self.keeps_bed(n) { self.tiles.plant_at[n] } else { -1 };
            let more = if self.meant_for(n) == FIELDS_HERE {
                let wants =
                    f >= 0 && (self.plants.care[f as usize] < 0.5 || self.tiles.tilled[n] < DUG);
                (wants || self.joins_field(n)).then_some(0.0)
            } else if f >= 0 {
                Some(NEW_FIELD + self.goes_on_with_fields(n).unwrap_or(2.0 * BESIDE_FIELDS))
            } else {
                self.goes_on_with_fields(n)
                    .filter(|_| self.opens_field(n))
                    .map(|more| 2.0 * NEW_FIELD + more)
            };
            more.map(|more| far as f64 + more)
        };
        let near = self
            .quarters_near(t, FIELDS_WITHIN)
            .filter(|&(_, q)| matches!(self.quarter(q), FIELDS_HERE | WILD));
        let all =
            near.flat_map(|(_, q)| self.squares_of(q)).filter_map(|n| cost(n).map(|c| (c, n)));
        all.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map_or(t, |b| b.1)
    }

    /// Is tile t at the edge of a village, where a wall can stand: in a lane that has something of the village on one side
    /// and nothing on the other? At crossings the way out stays open.
    pub fn on_edge(&self, t: usize) -> bool {
        let (x, y) = self.map.grid.place(t);
        let crossing = x % BLOCK_WIDE == 0 && y % BLOCK_DEEP == 0;
        if !self.in_lane(t) || crossing {
            return false;
        }
        let (mut used, mut wild) = (false, false);
        for q in self.quarters_by(t) {
            let is = self.quarter(q) != WILD;
            (used, wild) = (used | is, wild | !is);
        }
        used && wild
    }

    /// The best place at the edge of the village for a piece of wall that i would set down about here.
    pub(super) fn wall_at_edge(&self, i: usize, t: usize) -> Option<usize> {
        let grid = self.map.grid;
        let (x, y) = grid.place(t);
        let near = -EDGE_WITHIN..=EDGE_WITHIN;
        let wall = |x: i32, y: i32| grid.tile(x, y).is_some_and(|n| self.work_on(n).is_some());
        let mut best: Option<(f64, usize)> = None;
        for (dx, dy) in near.clone().flat_map(|dy| near.clone().map(move |dx| (dx, dy))) {
            let Some(n) = grid.tile(x + dx, y + dy).filter(|&n| self.on_edge(n)) else { continue };
            if self.work_on(n).is_some() || self.tiles.wet[n] || !self.may_raise(i, n) {
                continue;
            }
            let (nx, ny) = grid.place(n);
            let sides = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .filter(|&&(a, b)| wall(nx + a, ny + b))
                .count();
            // Across a gate is as good as on with the line.
            let on = [(2, 0), (-2, 0), (0, 2), (0, -2)].iter().any(|&(a, b)| wall(nx + a, ny + b));
            let joins = if sides > 0 {
                JOINS
            } else if on {
                GOES_ON
            } else {
                0.0
            };
            let cost = FAR_TO_JOIN * dx.abs().max(dy.abs()) as f64 - joins;
            if best.is_none_or(|b| cost < b.0) {
                best = Some((cost, n));
            }
        }
        best.map(|b| b.1)
    }

    /// How many times as fast as others this piece of wall falls: one that the village has grown past stands in the way,
    /// and one that nothing holds up is blown over.
    pub(super) fn falls_faster(&self, k: usize) -> f64 {
        if !self.on_plan {
            return 1.0;
        }
        let t = self.works.tile[k] as usize;
        if self.works.rails[k] && self.fences_pen(t) {
            return 1.0;
        }
        let mut held = self.works.gate[k] && self.tiles.plant_at[t] >= 0;
        self.map.grid.sides(t, |n| held |= self.work_on(n).is_some() || self.home_on(n).is_some());
        if self.ring_on(t) != NO_RING {
            return 1.0;
        }
        let in_the_way = self.lane_in_use(t) && !self.on_edge(t)
            || matches!(self.meant_for(t), HOMES_HERE | GREEN | GRAVES);
        if in_the_way || !held {
            STRAYS_FALL
        } else {
            1.0
        }
    }

    /// Have the people of home h given it up, so that it comes down and anybody may take its wood?
    pub fn is_ruin(&self, h: usize) -> bool {
        self.on_plan
            && self.homes.strength[h] > 0.0
            && self.homes.village[h] < 0
            && self.given_up(h)
            && self.guards(h) == 0
    }

    /// A ruin on tile t with loose wood in it. A sound hut is left for whoever would move in.
    pub fn loose_wood(&self, t: usize) -> Option<usize> {
        self.home_on(t).filter(|&h| self.homes.strength[h] < HUT && self.is_ruin(h))
    }

    /// The nearest of these that i can see.
    pub fn ruin_near(&self, i: usize, reach: f64) -> Option<usize> {
        if !self.on_plan {
            return None;
        }
        let (x, y) = (self.agents.x[i], self.agents.y[i]);
        let there = (0..self.homes.len())
            .filter(|&h| self.homes.strength[h] > 0.0)
            .map(|h| self.homes.tile[h] as usize);
        let far = |t: usize| {
            let (hx, hy) = self.map.grid.centre(t);
            (hx - x).hypot(hy - y)
        };
        let near = there
            .map(|t| (far(t), t))
            .filter(|&(far, t)| far <= reach && self.loose_wood(t).is_some());
        near.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|h| h.1)
            .filter(|&t| self.clear_view(self.tile(i), t))
    }

    /// i pulls wood out of the ruin on tile t. Returns how much of a load.
    pub(super) fn pull_out(&mut self, h: usize, most: f64) -> f64 {
        let holds = self.homes.strength[h] * BRUSHWOOD.max(PULLS_OUT) / WINDBREAK;
        let some = most.min(PULLS_OUT).min(holds);
        self.homes.strength[h] -= some * WINDBREAK / BRUSHWOOD.max(PULLS_OUT);
        some
    }
}

/// Tiles from a square to the nearest one of a quarter, 0 in it.
fn apart_from((qx, qy): Quarter, (x, y): (i32, i32)) -> i32 {
    let (left, up) = (qx * BLOCK_WIDE + 1, qy * BLOCK_DEEP + 1);
    let gap = |v: i32, from: i32, long: i32| (from - v).max(v - (from + long - 1)).max(0);
    gap(x, left, BLOCK_WIDE - 1).max(gap(y, up, BLOCK_DEEP - 1))
}
