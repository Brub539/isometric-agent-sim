//! What people do below ground: walk and climb, break rock and ore, set props, lay rails. And what the ground does to
//! them: roofs come down, water breaks in, the air grows bad.

use super::*;
use crate::world::Kind;

/// In `agents.face`: the way out of the block that one stands in.
pub const OUTSIDE: i32 = -2;

impl World {
    #[inline(always)]
    pub fn is_below(&self, i: usize) -> bool {
        self.agents.below[i] >= 0
    }

    /// How well i breathes in block c, from 1 down to 0 where nobody lives long.
    pub fn air_in(&self, c: usize) -> f64 {
        let b = &self.below;
        let far = b.out[c] as f64 * if b.done[c] & DUG_OUT > 0 { 1.0 } else { BREATHES };
        1.0 - ((far - STALE) / (FOUL - STALE)).clamp(0.0, 1.0)
    }

    /// What is left of the pace of i down there, by its light and the air.
    fn pace_below(&self, i: usize) -> f64 {
        let c = self.agents.below[i];
        let lit = if self.agents.torch[i] > 0.0 || c < 0 { 1.0 } else { GROPES };
        lit * if c < 0 { 1.0 } else { 1.0 - GASPS * (1.0 - self.air_in(c as usize)) }
    }

    /// One tick of light and air for whoever is below. Returns false if that was the end of it.
    pub(crate) fn bear_below(&mut self, i: usize) -> bool {
        let c = self.agents.below[i] as usize;
        self.agents.torch[i] = (self.agents.torch[i] - 1.0).max(0.0);
        if self.agents.torch[i] <= 0.0 {
            self.light_torch(i);
        }
        let bad = 1.0 - self.air_in(c);
        if bad > 0.5 {
            self.agents.hurt[i] += SMOTHERS * (2.0 * bad - 1.0);
            if self.agents.hurt[i] >= 1.0 {
                self.die(i, IN_THE_MINE);
                return false;
            }
        }
        true
    }

    pub(crate) fn light_torch(&mut self, i: usize) {
        if self.use_wood(i, TORCH_WOOD) {
            self.agents.torch[i] = TORCH;
        }
    }

    /// Goes one block on, or climbs, or steps out of doors. Returns the energy it took.
    pub(crate) fn go_below(&mut self, i: usize) -> f64 {
        let (from, face) = (self.agents.below[i], self.agents.face[i]);
        let mut climb = 1.0;
        if face == OUTSIDE {
            let Some(tile) = usize::try_from(from).ok().and_then(|c| self.below.opens_to(&self.map, c)) else { return 0.0 };
            if self.agents.steps_in[i] >= 1.0 {
                self.come_out(i, tile);
                return 0.0;
            }
        } else {
            // Whoever was called off on the way has no block in front of it.
            let Ok(to) = usize::try_from(face) else { return 0.0 };
            if !self.below.hollow(&self.map, to) || self.below.water[to] > 0 {
                return 0.0;
            }
            if from < 0 && self.agents.torch[i] < 0.5 * TORCH {
                self.light_torch(i);
            }
            let straight = from >= 0 && from as usize % self.below.tiles() == to % self.below.tiles();
            climb = if straight { LADDER } else { 1.0 };
        }
        let rails = usize::try_from(from).is_ok_and(|c| self.below.done[c] & RAILS > 0);
        let v = self.stride(i, ROCK) * self.pace_below(i) * if rails { ROLLS } else { 1.0 } / climb;
        self.agents.steps_in[i] += v;
        self.agents.moved[i] = v;
        self.agents.worked[i] = true;
        self.agents.tired[i] = (self.agents.tired[i] + TIRING).min(1.0);
        if self.agents.steps_in[i] >= 1.0 && face != OUTSIDE {
            self.agents.steps_in[i] = 0.0;
            self.agents.face[i] = -1;
            self.agents.below[i] = face;
            self.cart_comes_along(i, from, face);
            if from < 0 {
                self.below.inside += 1;
            } else if self.agents.lode[i] > 0 && self.agents.load[i] > 0.0 {
                let trod = &mut Arc::make_mut(&mut self.below.trod)[face as usize];
                *trod = trod.saturating_add(1);
                if *trod == TRAIL {
                    self.forget_finds(face as usize);
                    self.below.news += 1;
                }
            }
            let odds = STUMBLES[(self.agents.torch[i] > 0.0) as usize] * if climb > 1.0 { ON_A_LADDER } else { 1.0 };
            if self.rng.unit() < odds {
                self.agents.hurt[i] += STUMBLE * (0.5 + self.rng.unit()) * climb;
                if self.agents.hurt[i] >= 1.0 {
                    self.die(i, IN_THE_MINE);
                    return 0.0;
                }
            }
        }
        let load = self.agents.mass[i] + self.burden(i, LOAD_WEIGHT);
        WALK_COST * v * load * if climb > 1.0 { UPHILL } else { 1.0 }
    }

    /// i stands in the open again, wherever that is. What was in its cart stays by the entrance.
    fn come_out(&mut self, i: usize, tile: usize) {
        self.cart_comes_along(i, self.agents.below[i], -1);
        (self.agents.x[i], self.agents.y[i]) = self.map.grid.centre(tile);
        self.leave_below(i);
        if !matches!(self.agents.goal[i], BURY | BURY_IN_BEAST | CARRY_OFF) {
            self.set_down(i);
        }
        let (some, lode) = (std::mem::take(&mut self.agents.cart[i]), self.agents.lode[i]);
        let rolled = self.cart_of(i).filter(|&k| self.lines[k].cart.cell < 0).map_or(0.0, |k| self.lines[k].cart.load);
        let borne = if lode > 0 { self.agents.load[i] } else { 0.0 };
        if rolled + borne > 0.0 {
            self.comes_out_with(i, tile, rolled + borne);
        }
        if let Some(k) = self.cart_of(i) {
            self.empty_at_mouth(k);
        }
        if some > 0.0 && lode > 0 {
            self.lay_ore(lode, tile, some, self.whose_ore(i));
        }
    }

    pub(crate) fn leave_below(&mut self, i: usize) {
        if self.is_below(i) {
            self.below.inside -= 1;
            (self.agents.below[i], self.agents.face[i], self.agents.steps_in[i]) = (-1, -1, 0.0);
        }
    }

    /// Breaks rock at the block that i faces: it goes a little further with each blow, whoever strikes it.
    pub(crate) fn cut_rock(&mut self, i: usize) -> f64 {
        let Ok(c) = usize::try_from(self.agents.face[i]) else { return 0.0 };
        let rock = self.below.rock[c];
        if rock == HOLLOW || !self.may_dig(c) {
            return 0.0;
        }
        let sound = self.agents.pick[i] >= PICK_LEAST;
        let grade = self.agents.pick_of[i];
        let loose = matches!(rock, RUBBLE | LOAM | CLAY);
        if !(sound && grade >= TAKES_HEAD[rock as usize] || loose) {
            return 0.0;
        }
        let strength = if sound { 1.0 + HEAD * grade } else { 0.25 };
        let pace = self.agents.mass[i] * strength * self.pace_at(i, if self.miners { MINING } else { STONEWORK }) * self.pace_below(i);
        self.practise(i, if self.miners { MINING } else { STONEWORK });
        let wear = PICK_WEAR * (1.0 - HEAD_LASTS * grade.min(1.0)) * if self.set.has(NATURE) { between(WEARS, self.agents.careful[i]) } else { 1.0 };
        self.agents.pick[i] = (self.agents.pick[i] - wear).max(0.0);
        self.agents.worked[i] = true;
        self.agents.tired[i] = (self.agents.tired[i] + TIRING).min(1.0);
        if self.has_wood(i, 1e-6) && rock >= FIRST_LODE {
            // What is left of the props is laid aside, to have the hands free for the ore.
            self.agents.load[i] = 0.0;
        }
        let k = self.below.begun.iter().position(|b| b.0 as usize == c).unwrap_or_else(|| {
            self.below.begun.push((c as u32, 0.0));
            self.below.begun.len() - 1
        });
        self.below.begun[k].1 += pace / BREAKS_IN[rock as usize];
        if self.below.begun[k].1 >= 1.0 {
            self.below.begun[k].1 = 0.0;
            let left = self.below.left[c].saturating_sub(1);
            Arc::make_mut(&mut self.below.left)[c] = left;
            if rock >= FIRST_LODE {
                self.win_lode(i, rock);
            }
            if left == 0 {
                self.below.begun.swap_remove(k);
                self.open_up(c);
                self.note(Kind::Delved, self.agents.uid[i], rock as i32, self.below.place(c).0);
                // The blows shake what hangs over whoever deals them, less if it can tell a bad roof by its sound.
                let shakes = SHAKES * (1.0 - if self.miners { SOUNDS_THE_ROOF * self.knack(i, MINING) } else { 0.0 });
                let own = self.agents.below[i];
                if own >= 0 && self.wants_props(own as usize) && self.rng.unit() < shakes {
                    self.cave_in(own as usize);
                }
            }
        }
        2.0 * WORK_COST
    }

    /// A load of ore is loose. It goes on the shoulder, or into the cart.
    fn win_lode(&mut self, i: usize, rock: u8) {
        self.below.won[(rock - FIRST_LODE) as usize] += 1;
        if rock == FLINT {
            // It is knapped where it is found.
            let a = &mut self.agents;
            (a.tool[i], a.iron[i], a.goal_had[i]) = (1.0, a.iron[i].max(FLINT_EDGE), 1.0);
            self.add_points(i, FLINT_POINTS, false);
            return;
        }
        let whose = self.whose_ore(i);
        let a = &mut self.agents;
        a.goal_had[i] = 1.0;
        if a.load[i] > 0.0 && a.lode[i] == rock {
            a.cart[i] = (a.cart[i] + 1.0).min(CART);
        } else {
            (a.load[i], a.rock[i], a.ore[i], a.earth[i], a.cut[i], a.lode[i]) = (1.0, true, true, false, 0.0, rock);
            a.load_whose[i] = whose.code();
        }
    }

    /// Block c is hollow from now on. Who breaks into water lets it in.
    pub fn open_up(&mut self, c: usize) {
        let b = &mut self.below;
        Arc::make_mut(&mut b.rock)[c] = HOLLOW;
        Arc::make_mut(&mut b.left)[c] = 0;
        Arc::make_mut(&mut b.done)[c] |= DUG_OUT;
        b.dug += 1;
        if !b.hollows.contains(&(c as u32)) {
            b.hollows.push(c as u32);
        }
        let mut lake = false;
        b.around(c, |d, _| lake |= b.water[d] > 0 && b.rock[d] == HOLLOW);
        if lake {
            self.let_in_water(c);
        }
        self.ground_changed(c);
    }

    fn ground_changed(&mut self, c: usize) {
        self.below.find_ways_out(&self.map);
        self.list_doors();
        self.forget_finds(c);
    }

    /// The land over these tiles is higher or lower than it was. A cave there may open or close, and whoever stood in a
    /// block that is no more stands in the open.
    pub(crate) fn moved_above(&mut self, tiles: &[usize]) {
        if !self.below.on {
            return;
        }
        let (n, grid) = (self.below.tiles(), self.map.grid);
        let mut near = tiles.to_vec();
        tiles.iter().for_each(|&t| grid.sides(t, |s| near.push(s)));
        if !self.below.hollows.iter().any(|&c| near.contains(&(c as usize % n))) {
            return;
        }
        self.below.find_ways_out(&self.map);
        self.list_doors();
        for i in 0..self.agents.len() {
            let c = self.agents.below[i];
            if c >= 0 && self.agents.energy[i] > 0.0 && !self.below.hollow(&self.map, c as usize) {
                self.leave_below(i);
            }
        }
    }

    /// Water runs in, down and along, until it has spread.
    fn let_in_water(&mut self, c: usize) {
        let (_, high) = self.below.place(c);
        let (mut line, mut k) = (vec![c], 0);
        while k < line.len() && line.len() < BREAKS_INTO {
            let b = &self.below;
            b.around(line[k], |d, _| {
                if b.place(d).1 <= high && b.hollow(&self.map, d) && b.water[d] == 0 && !line.contains(&d) && b.opens_to(&self.map, d).is_none() {
                    line.push(d);
                }
            });
            k += 1;
        }
        line.truncate(BREAKS_INTO);
        for &d in &line {
            Arc::make_mut(&mut self.below.water)[d] = 1;
        }
        self.note(Kind::Flooded, -1, -1, self.below.place(c).0);
        for i in self.those_in(|d| line.contains(&d)) {
            self.wound_below(i, SWEPT);
        }
    }

    fn those_in(&self, there: impl Fn(usize) -> bool) -> Vec<usize> {
        let a = &self.agents;
        (0..a.len()).filter(|&i| a.below[i] >= 0 && a.energy[i] > 0.0 && there(a.below[i] as usize)).collect()
    }

    fn wound_below(&mut self, i: usize, by: f64) {
        self.agents.hurt[i] += by;
        if self.agents.hurt[i] >= 1.0 {
            self.die(i, IN_THE_MINE);
        }
    }

    pub(crate) fn set_props(&mut self, i: usize) -> f64 {
        self.furnish(i, PROPPED, PROPS_WOOD, PROPS_WORK)
    }

    pub(crate) fn lay_rails(&mut self, i: usize) -> f64 {
        self.furnish(i, RAILS, RAILS_WOOD, RAILS_WORK)
    }

    /// Works wood into the block that i stands in. A piece is begun and done by the same hands.
    fn furnish(&mut self, i: usize, what: u8, wood: f64, ticks: f64) -> f64 {
        let Ok(c) = usize::try_from(self.agents.below[i]) else { return 0.0 };
        if self.below.done[c] & what > 0 || !self.has_wood(i, wood) {
            return 0.0;
        }
        self.agents.steps_in[i] += self.agents.mass[i] * self.pace_at(i, if self.miners { MINING } else { WOODWORK }) * self.pace_below(i) / ticks;
        self.practise(i, if self.miners { MINING } else { WOODWORK });
        self.agents.worked[i] = true;
        if self.agents.steps_in[i] >= 1.0 {
            self.agents.steps_in[i] = 0.0;
            self.agents.goal_had[i] = 1.0;
            self.use_wood(i, wood);
            Arc::make_mut(&mut self.below.done)[c] |= what;
            self.below.news += 1;
            self.forget_finds(c);
        }
        WORK_COST
    }

    /// Do rails lead from block c all the way out?
    pub fn rails_out(&self, c: usize) -> bool {
        let b = &self.below;
        let mut at = c;
        while b.out[at] > 0 {
            if b.done[at] & RAILS == 0 || b.out[at] == SHUT_IN {
                return false;
            }
            let mut next = at;
            b.around(at, |d, _| {
                if b.out[d] < b.out[next] && (b.out[next] == b.out[at] || b.done[d] & RAILS > 0) {
                    next = d;
                }
            });
            at = next;
        }
        true
    }

    /// The same to the entrance on this tile: can a cart get out there?
    pub(crate) fn rails_lead_out(&self, c: usize, mouth: usize) -> bool {
        let b = &self.below;
        let mut at = c;
        loop {
            if b.done[at] & RAILS == 0 || b.out[at] == SHUT_IN {
                return false;
            }
            if b.out[at] == 0 {
                return b.opens_to(&self.map, at) == Some(mouth);
            }
            let mut next = at;
            b.around(at, |d, _| {
                if b.out[d] < b.out[at] && next == at && b.done[d] & RAILS > 0 {
                    next = d;
                }
            });
            if next == at {
                return false;
            }
            at = next;
        }
    }

    /// Now and then a roof that nothing holds comes down, on whoever is under it. Close under the grass that takes
    /// what is built there along.
    pub(crate) fn settle_mines(&mut self) {
        let every = self.every(SOIL_EVERY);
        if self.below.dug == 0 || self.tick % every != 0 {
            return;
        }
        let dug = self.below.hollows[self.below.natural..].iter().chain(&self.below.hollows[..self.below.natural]);
        let dug: Vec<usize> = dug.map(|&c| c as usize).filter(|&c| self.below.done[c] & DUG_OUT > 0).collect();
        for c in dug {
            let b = &self.below;
            let (t, z) = b.place(c);
            if b.rock[c] != HOLLOW {
                continue;
            }
            let Some(roof) = b.roof(&self.map, c).filter(|&roof| roof != HOLLOW) else { continue };
            let mut open = 0;
            b.grid.sides(t, |n| open += b.hollow(&self.map, b.cell(n, z).unwrap()) as i32);
            let holds = ROOF_STANDS[roof as usize]
                * if b.done[c] & PROPPED > 0 { PROPS_HOLD } else { 1.0 }
                / if open >= 3 { ROOM_FALLS } else { 1.0 };
            if self.rng.unit() < every as f64 / holds {
                self.cave_in(c);
            }
        }
    }

    pub fn cave_in(&mut self, c: usize) {
        let (t, z) = self.below.place(c);
        let under = self.those_in(|d| d == c);
        let b = &mut self.below;
        Arc::make_mut(&mut b.rock)[c] = RUBBLE;
        Arc::make_mut(&mut b.done)[c] = 0;
        Arc::make_mut(&mut b.trod)[c] = 0;
        b.hollows.retain(|&d| d as usize != c);
        b.natural = b.natural.min(b.hollows.len());
        b.fallen += 1;
        self.note(Kind::CavedIn, -1, -1, t);
        // Whoever lives through it gets away to a block beside, if there is one.
        for i in under {
            let mut aside = None;
            self.below.around(c, |d, _| {
                if aside.is_none() && self.below.hollow(&self.map, d) && self.below.water[d] == 0 {
                    aside = Some(d);
                }
            });
            let by = between(CRUSHES, self.rng.unit());
            self.wound_below(i, if aside.is_some() { by } else { 1.0 });
            if self.agents.energy[i] > 0.0 {
                (self.agents.below[i], self.agents.face[i], self.agents.steps_in[i]) = (aside.unwrap() as i32, -1, 0.0);
            }
        }
        if self.map.level[t] as i32 - z <= FOOTINGS + 1 {
            if let Some(h) = self.home_on(t) {
                self.homes.strength[h] = (self.homes.strength[h] - SUBSIDES).max(0.1);
                self.count_loads(h);
                self.mark(t);
            }
        }
        self.ground_changed(c);
    }

    // What comes of the ore.

    /// Are these two tiles next to each other, or the same?
    pub(crate) fn is_beside(&self, t: usize, n: usize) -> bool {
        let ((x, y), (u, v)) = (self.map.grid.place(t), self.map.grid.place(n));
        (x - u).abs().max((y - v).abs()) <= 1 || self.tiles_of_home(n).any(|m| {
            let (u, v) = self.map.grid.place(m);
            (x - u).abs().max((y - v).abs()) <= 1
        })
    }

    fn tiles_of_home(&self, t: usize) -> impl Iterator<Item = usize> + '_ {
        self.home_on(t).into_iter().flat_map(|h| self.tiles_of(self.plot_of(h)))
    }

    /// Is this ore smelted for its metal?
    pub fn is_metal(lode: u8) -> bool {
        matches!(lode, COPPER | IRONSTONE)
    }

    /// Lifts a load off what lies at an entrance, or puts by at home what i carries of coal, salt, clay or treasure.
    pub(crate) fn handle_ore(&mut self, i: usize) -> f64 {
        if let Some(cost) = self.handle_cart(i) {
            return cost;
        }
        let t = self.tile(i);
        let lode = self.agents.lode[i];
        let digs = self.miners && matches!(self.agents.goal[i], MINE | SHORE_UP | LAY_TRACK) && self.agents.seam[i] > -2;
        if digs && self.agents.load[i] <= 0.0 {
            // Wood for its work, off the pile by the wall.
            let Some(h) = self.woodpile_for(i).filter(|&h| self.is_beside(t, self.homes.tile[h] as usize)) else { return 0.0 };
            self.homes.wood[h] -= 1.0;
            let a = &mut self.agents;
            (a.load[i], a.rock[i], a.ore[i], a.earth[i], a.cut[i], a.lode[i], a.load_whose[i]) = (1.0, false, false, false, 0.0, 0, 0);
            a.worked[i] = true;
            return WORK_COST;
        }
        if self.agents.load[i] <= 0.0 && self.agents.goal[i] == SMITH {
            let at = self.agents.goal_at[i].max(0) as usize;
            let here = |n: &usize| *n == t || self.home_on(*n).is_some() && self.is_beside(t, *n);
            let Some(n) = self.iron_for(i, at).filter(here) else { return 0.0 };
            let some = self.take_ore(IRONSTONE, n, 1.0);
            let a = &mut self.agents;
            (a.load[i], a.rock[i], a.ore[i], a.earth[i], a.cut[i], a.lode[i], a.load_whose[i]) = (some, true, true, false, 0.0, IRONSTONE, 0);
            a.worked[i] = true;
            return WORK_COST;
        }
        if self.agents.load[i] <= 0.0 {
            let Some(kind) = self.agents.seam[i].checked_add(2).filter(|&k| k <= 0).map(|k| -k as usize) else { return 0.0 };
            let good = FIRST_LODE + kind as u8;
            if self.home_on(t).is_some() || self.ore_at(good, t) < 0.5 {
                return 0.0;
            }
            self.take_ore(good, t, 1.0);
            let whose = self.whose_ore(i);
            let a = &mut self.agents;
            (a.load[i], a.rock[i], a.ore[i], a.earth[i], a.cut[i], a.lode[i]) = (1.0, true, true, false, 0.0, good);
            a.load_whose[i] = whose.code();
            (a.goal_had[i], a.worked[i]) = (1.0, true);
            return WORK_COST;
        }
        // Where it is full inside it is handed in at the door.
        let for_whom = self.works_for(i).or_else(|| self.village_of(i).filter(|_| self.needs_smithy(i)));
        let store = for_whom.and_then(|v| self.storehouse(v)).map(|h| self.homes.tile[h] as i32);
        let own = usize::try_from(store.unwrap_or(self.agents.home[i])).ok().filter(|&h| self.is_beside(t, h));
        let smithy = || {
            let h = self.village_of(i).filter(|_| self.ironwork && lode == IRONSTONE).and_then(|v| self.core_of(v, 2))?;
            self.is_beside(t, self.homes.tile[h] as usize).then_some(h)
        };
        let there = self.home_on(t).filter(|&h| self.belongs(i, h)).or_else(smithy).or_else(|| own.and_then(|h| self.home_on(h)));
        let Some(h) = there.filter(|_| lode > 0) else { return 0.0 };
        let some = self.agents.load[i];
        self.stow_ore(h, lode, some);
        let a = &mut self.agents;
        (a.load[i], a.ore[i], a.lode[i], a.load_whose[i], a.worked[i]) = (0.0, false, 0, 0, true);
        self.note(Kind::Hauled, self.agents.uid[i], lode as i32, t);
        WORK_COST
    }

    /// How good an edge the ore on the shoulder of i can make at this fire: with coal at hand it is steel.
    pub(crate) fn best_edge(&mut self, i: usize, fire: usize) -> f64 {
        let edge = match self.agents.lode[i] {
            COPPER => return COPPER_EDGE,
            IRONSTONE => RICH_EDGE,
            _ => 1.0,
        };
        let hearth = [fire, self.tile(i)].into_iter().find_map(|t| self.home_on(t)).map(|h| self.homes.tile[h] as usize);
        match hearth.filter(|&t| self.ore_at(COAL, t) >= 1.0) {
            Some(t) => {
                self.take_ore(COAL, t, 1.0);
                edge + STEEL
            }
            None => edge,
        }
    }

    pub(crate) fn can_make_pick(&self, i: usize) -> bool {
        self.agents.pick[i] < 0.95 && self.agents.tool[i] >= CARVES && self.has_wood(i, PICK_WOOD / PICK_WORK)
    }

    /// A handle of wood, and a head as good as the edge of the tool that i has.
    pub(crate) fn make_pick(&mut self, i: usize) -> f64 {
        let some = (0.5 + 0.5 * self.edge(i)) * self.pace_at(i, WOODWORK) / PICK_WORK;
        self.practise(i, WOODWORK);
        self.use_wood(i, (PICK_WOOD * some).min(self.agents.load[i]));
        let a = &mut self.agents;
        a.pick_of[i] = if a.pick[i] < PICK_LEAST { a.iron[i].min(1.0) } else { a.pick_of[i].max(a.iron[i].min(1.0)) };
        (a.pick[i], a.worked[i]) = ((a.pick[i] + some).min(1.0), true);
        self.blunt(i, CARVING);
        WORK_COST
    }
}
