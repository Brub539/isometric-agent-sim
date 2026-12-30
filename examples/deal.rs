//! deal STOCK...: what does it bring to do it, and when does the gain come? In a moment that fits, the island is copied twice with the same dice. On one copy the person
//! is made to do the thing and then left to its own brain, on the other it is left to its own brain from the start. What each tick brings the doer (its own body, and half of its
//! children, exactly what training pays) is added up, a later tick counting .998 of the one before. N islands, CASES=1,2,.. , PER pairs for each island and case.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;
type F = fn(&World, usize) -> bool;
/// What to do in the k-th tick since: an act, Free for its own choice this tick, or Done.
enum Do { Act(u8), Free, Own, Done }
type P = fn(&World, usize, i32, &mut [i32; 4]) -> Do;
struct Case { name: &'static str, fits: F, make: fn(&mut World, usize), plan: P, last: i32 }
/// Free gifts to one of the two copies: the most that the thing itself could be worth.
fn gift(w: &mut World, i: usize, what: &str) {
    let t = w.tile(i);
    match what {
        "armful" => hand(w, i, 1.0),
        "spear" | "spear HABIT" => w.agents.spear[i] = 1.0,
        "belly" => { w.agents.energy[i] = 0.98 * w.agents.cap[i]; w.agents.gut[i] = 0.9 * w.agents.mass[i] * 0.8; w.agents.broth[i] = 20.0; }
        "meat" => w.lay(t, isosim_engine::agent::hands::Food { look: MEAT, amount: 1.5, toxin: 0.0, bitter: 0.0 }),
        "pit" | "pit HABIT" => { w.agents.pits[i] = [-1; KNOWN_PITS]; w.agents.pits[i][0] = t as i32; w.tiles.pit[t] = 4.0; w.tiles.pit_look[t] = 0; w.tiles.pit_by[t] = w.agents.uid[i]; }
        "larder" | "larder HABIT" => { let h = w.agents.home[i] as usize; let look = if w.tiles.pile_look[h] >= 0 { w.tiles.pile_look[h] as u8 } else { 0 }; w.lay(h, isosim_engine::agent::hands::Food { look, amount: 4.0, toxin: 0.0, bitter: 0.0 }); }
        "coat" => w.agents.cloak[i] = 12.0,
        "tame" => { let (x, y) = (w.agents.x[i], w.agents.y[i]); let mut near: Vec<(f64, usize)> = (0..w.animals.len()).filter(|&a| w.animals.kind[a] == GRAZER && w.animals.food[a] > 0.0).map(|a| ((w.animals.x[a] - x).hypot(w.animals.y[a] - y), a)).collect(); near.sort_by(|a, b| a.0.total_cmp(&b.0)); for &(_, a) in near.iter().take(2) { if std::env::var("INMILK").is_ok() { w.animals.milk[a] = IN_MILK; w.animals.food[a] = w.animals.food[a].max(100.0); } w.animals.calm[a] = 1.0; w.animals.keeper[a] = w.agents.uid[i]; w.animals.keeper_row[a] = i as i32; } }
        "hut" => { for _ in 0..80 { if w.roof(t) >= HUT { break; } w.agents.load[i] = 1.0; w.agents.rock[i] = false; w.build(i, t); } w.agents.load[i] = 0.0; }
        "house" => { let h = w.home_on(w.agents.home[i] as usize).unwrap(); w.homes.strength[h] = HOUSE; w.homes.timber[h] = 6.0; w.homes.rock[h] = 6.0; w.homes.door[h] = w.sound_door(h); }
        "field" => { let g = w.map.grid; let (x, y) = g.place(t); for a in -1..=1 { for b in -1..=1 { if let Some(q) = g.tile(x + a, y + b) { if w.tiles.plant_at[q] < 0 && w.vacant(q) { w.sprout(q, isosim_engine::world::plants::Seed { look: 0, toxin: 0.0, bitter: 0.0 }, 0.5, -1); } let f = w.tiles.plant_at[q]; if f >= 0 { w.tiles.tilled[q] = 1.0; w.plants.care[f as usize] = 1.0; w.plants.toxin[f as usize] = 0.0; } } } } }
        "heal" => w.agents.hurt[i] = 0.0,
        _ => {}
    }
}
fn full(w: &World, i: usize) -> f64 { (w.agents.energy[i] + w.agents.broth[i]) / w.agents.cap[i] }
fn grown(w: &World, i: usize) -> bool { w.agents.age[i] >= ADULT }
fn y(w: &World) -> i32 { w.tick % YEAR }
fn grazer(w: &World, i: usize) -> bool { w.wild_neighbour(i).is_some_and(|a| w.animals.kind[a] == GRAZER) }
fn dist(w: &World, s: usize, t: usize) -> i32 { let ((x, y), (a, b)) = (w.map.grid.place(s), w.map.grid.place(t)); (x - a).abs().max((y - b).abs()) }
fn home_near(w: &World, i: usize, far: i32) -> bool { usize::try_from(w.agents.home[i]).is_ok_and(|t| t != w.tile(i) && w.roof(t) >= HUT && dist(w, t, w.tile(i)) <= far) }
fn cold(w: &World, i: usize) -> bool { w.air(w.tile(i), w.light()) < w.critical(i) - 5.0 }
fn night(w: &World) -> bool { w.tick % DAY > (DAYLIGHT * DAY as f64) as i32 }
fn plant(w: &World, i: usize, leaves: f64) -> bool { let q = w.tiles.plant_at[w.tile(i)]; q >= 0 && w.plants.toxin[q as usize] < 0.2 && w.leaves(q as usize) > leaves }
fn nothing(_: &mut World, _: usize) {}
fn child(w: &World, i: usize) -> bool { w.neighbour(i).is_some_and(|j| w.parent_of(i, j) && w.agents.age[j] < ADULT && !w.agents.carried[j] && w.agents.age[j] > NURSING) }
fn hand(w: &mut World, j: usize, amount: f64) { w.agents.held_look[j] = 0; (w.agents.held[j], w.agents.held_toxin[j], w.agents.held_bitter[j]) = (amount, 0.0, 0.0); }
fn starve_child(w: &mut World, i: usize) { let j = w.neighbour(i).unwrap(); w.agents.energy[j] = 0.2 * w.agents.cap[j]; w.agents.gut[j] = 0.0; w.agents.broth[j] = 0.0; hand(w, i, 1.0); }
fn spear(w: &mut World, i: usize) { w.agents.spear[i] = 1.0; }
/// Strikes, runs after, goes to the meat and eats it.
fn hunt(w: &World, i: usize, k: i32, s: &mut [i32; 4]) -> Do {
    let here = w.tile(i);
    if k == 0 { s[0] = w.wild_neighbour(i).map_or(-1, |a| w.animals.uid[a]); s[1] = -1; }
    if s[1] >= 0 { // the meat lies there
        let t = s[1] as usize;
        if w.tiles.pile_look[t] != MEAT as i8 || w.tiles.pile[t] < 0.05 { return Do::Done; }
        if here != t { return w.step_towards(i, t).map_or(Do::Done, Do::Act); }
        return if w.can(i, EAT) && full(w, i) < 0.98 { Do::Act(EAT) } else { Do::Done };
    }
    match (0..w.animals.len()).find(|&a| w.animals.uid[a] == s[0] && w.animals.food[a] > 0.0) {
        Some(a) => {
            s[2] = w.animal_tile(a) as i32;
            if w.wild_neighbour(i) == Some(a) { return Do::Act(HUNT); }
            if dist(w, here, s[2] as usize) > 8 { return Do::Done; }
            w.step_towards(i, s[2] as usize).map_or(Do::Act(HUNT), Do::Act)
        }
        None => { // it is down
            let near = |t: &usize| w.tiles.pile_look[*t] == MEAT as i8 && w.tiles.pile[*t] > 0.3;
            let g = w.map.grid; let (x, y) = g.place(s[2].max(0) as usize);
            let found = (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))).filter_map(|(a, b)| g.tile(x + a, y + b)).find(near);
            match found { Some(t) if s[2] >= 0 => { s[1] = t as i32; hunt(w, i, k.max(1), s) } _ => Do::Done }
        }
    }
}
fn go_home(w: &World, i: usize) -> Option<u8> { w.step_towards(i, w.agents.home[i].max(0) as usize) }
fn armful(w: &World, i: usize, keep: bool, s: &mut [i32; 4]) -> Do {
    if s[0] == 0 { if plant(w, i, 0.05) && w.takes_food(i, w.within_reach(i, w.tile(i))) { return Do::Act(TAKE); } s[0] = 1; }
    if keep && y(w) < 1100 && y(w) > 500 && full(w, i) > 0.5 && w.agents.held[i] > 0.0 { s[1] = 1; return Do::Free; }
    Do::Done
}
/// Buries what is in the hands, lives on, and comes back for it. s: 0 the tile plus one, 1 done burying, 2 eating.
fn hoard(w: &World, i: usize, s: &mut [i32; 4], pick: bool) -> Do {
    let here = w.tile(i);
    if s[1] == 0 {
        if pick && s[3] == 0 { if plant(w, i, 0.05) && w.takes_food(i, w.within_reach(i, here)) { return Do::Act(TAKE); } s[3] = 1; }
        if no_pit(w, i, here) { s[0] = here as i32 + 1; return Do::Act(LAY_BY); }
        s[1] = 1; if s[0] == 0 { return Do::Done; }
    }
    let t = s[0] as usize - 1;
    if !w.knows_pit(i, t) && here == t { return Do::Done; }
    let f = full(w, i);
    if s[2] == 0 && (y(w) > 850 && f < 0.5 || y(w) < 500 || f < 0.15) { s[2] = 1; }
    if s[2] == 1 {
        if here != t { return if dist(w, here, t) > 30 { Do::Own } else { w.step_towards(i, t).map_or(Do::Own, Do::Act) }; }
        if f < 0.95 && w.can(i, EAT) { return Do::Act(EAT); }
        s[2] = 0;
    }
    Do::Own
}
/// The habit as a whole: fills a store from late summer on whenever it is full and stands on a good plant, and eats from it in winter. In a pit or in its hut.
fn keeper(w: &World, i: usize, s: &mut [i32; 4], pit: bool) -> Do {
    let (here, f, now) = (w.tile(i), full(w, i), y(w));
    let spot = if pit { s[0] - 1 } else { let h = w.agents.home[i]; if h >= 0 && w.roof(h as usize) >= HUT { h } else { -1 } };
    let has = |t: usize| if pit { if w.knows_pit(i, t) { w.tiles.pit[t] } else { 0.0 } } else { w.tiles.pile[t] };
    if now < 800 && now > 400 {
        if f < 0.6 { return Do::Own; }
        let held = w.agents.held[i]; let more = plant(w, i, 0.1) && w.takes_food(i, w.within_reach(i, here));
        if held > 0.0 && !(more && held < 0.9) {
            if spot < 0 { if pit && no_pit(w, i, here) { s[0] = here as i32 + 1; return Do::Act(LAY_BY); } return Do::Own; }
            let t = spot as usize;
            if here == t { return if w.can(i, LAY_BY) { Do::Act(LAY_BY) } else { Do::Own }; }
            if dist(w, here, t) > 15 { if pit { s[0] = 0; } return Do::Own; }
            return w.step_towards(i, t).map_or(Do::Own, Do::Act);
        }
        let near = spot < 0 && pit || spot >= 0 && dist(w, here, spot as usize) <= 10 && has(spot as usize) < 4.0;
        if more && near && plant(w, i, 0.3) || more && held > 0.0 { return Do::Act(TAKE); }
        return Do::Own;
    }
    if spot < 0 { return Do::Own; }
    let t = spot as usize;
    if s[2] == 0 && has(t) > 0.05 && (now > 800 && f < 0.5 || now < 400 || f < 0.15) { s[2] = 1; }
    if s[2] == 1 {
        if here != t { if dist(w, here, t) > 30 || has(t) < 0.05 { s[2] = 0; return Do::Own; } return w.step_towards(i, t).map_or(Do::Own, Do::Act); }
        if f < 0.95 && has(t) > 0.05 && w.can(i, EAT) { return Do::Act(EAT); }
        s[2] = 0;
    }
    Do::Own
}
fn seen(w: &World, i: usize) -> bool { (0..w.agents.len()).any(|j| j != i && w.agents.energy[j] > 0.0 && w.agents.asleep[j] <= 0 && !w.akin(i, j) && w.agents.age[j] > 300 && (w.agents.x[i] - w.agents.x[j]).hypot(w.agents.y[i] - w.agents.y[j]) < PIT_SEEN + 0.5) }
fn no_pit(_: &World, _: usize, _: usize) -> bool { false }
const fn once(a: u8) -> u8 { a }
/// Opens the door of others in one way or the other, goes in and eats there. s: 0 the tile plus one.
fn raid(w: &World, i: usize, k: i32, s: &mut [i32; 4], act: u8) -> Do {
    if k == 0 { s[0] = w.strange_home(i).map_or(0, |h| w.homes.tile[h] as i32 + 1); }
    if s[0] == 0 || k > 120 { return Do::Done; }
    let t = (s[0] - 1) as usize;
    if w.tile(i) == t { return if w.can(i, EAT) && full(w, i) < 0.95 { Do::Act(EAT) } else { Do::Done }; }
    if w.strange_home(i).is_some_and(|h| w.homes.tile[h] as usize == t) { return if w.can(i, act) { Do::Act(act) } else { Do::Done }; }
    w.step_towards(i, t).map_or(Do::Done, Do::Act)
}
/// The nearest tile with trees or an own roof, for whoever is not on one.
fn shade(w: &World, i: usize) -> Option<usize> { let here = w.tile(i); let ok = |t: usize| w.map.kind[t] == FOREST; if ok(here) { return None; } let (x, y) = w.map.grid.place(here); (1..=6).find_map(|r: i32| (-r..=r).flat_map(|b| (-r..=r).map(move |a| (a, b))).filter_map(|(a, b)| w.map.grid.tile(x + a, y + b)).find(|&t| ok(t))) }
fn lie_up(w: &World, i: usize, k: i32, s: &mut [i32; 4]) -> Do { if k == 0 { s[0] = shade(w, i).map_or(-1, |t| t as i32); } if k > 60 || s[0] < 0 { return Do::Done; } if w.map.kind[w.tile(i)] == FOREST { return Do::Act(REST); } w.step_towards(i, s[0] as usize).map_or(Do::Done, Do::Act) }
fn far_child(w: &World, i: usize, far: f64) -> Option<usize> { let a = &w.agents; (0..a.len()).filter(|&j| a.energy[j] > 0.0 && w.parent_of(i, j) && a.age[j] < ADULT && a.age[j] > NURSING && !a.carried[j] && w.tile(j) != w.tile(i)).map(|j| ((a.x[i] - a.x[j]).hypot(a.y[i] - a.y[j]), j)).filter(|f| f.0 < far).min_by(|x, y| x.0.total_cmp(&y.0)).map(|f| f.1) }
/// Brings what it holds to the child it began with, picking first if asked to. s: 0 the child's number plus one, 1 done picking, 2 handfuls given.
fn bring(w: &World, i: usize, k: i32, s: &mut [i32; 4], pick: bool) -> Do {
    let a = &w.agents;
    if k == 0 { s[0] = far_child(w, i, 9.0).map_or(0, |j| a.uid[j] + 1); }
    let Some(j) = (0..a.len()).find(|&j| a.energy[j] > 0.0 && a.uid[j] + 1 == s[0]) else { return Do::Done };
    if pick && s[1] == 0 { if plant(w, i, 0.05) && w.takes_food(i, w.within_reach(i, w.tile(i))) && k < 10 { return Do::Act(TAKE); } s[1] = 1; }
    if a.held[i] <= 0.0 || full(w, j) > 0.9 || k > 80 { return Do::Done; }
    if (a.x[i] - a.x[j]).hypot(a.y[i] - a.y[j]) < REACH - 0.2 && w.neighbour(i) == Some(j) { return Do::Act(GIVE); }
    w.step_towards(i, w.tile(j)).map_or(if w.can(i, GIVE) { Do::Act(GIVE) } else { Do::Done }, Do::Act)
}
/// For as long as the plan lasts: whenever that child is under .6 fed, takes it what the hands hold, and picks for it when they are empty and a good plant is here.
fn nurse(w: &World, i: usize, k: i32, s: &mut [i32; 4]) -> Do {
    let a = &w.agents;
    if k == 0 { s[0] = far_child(w, i, 9.0).map_or(0, |j| a.uid[j] + 1); }
    let Some(j) = (0..a.len()).find(|&j| a.energy[j] > 0.0 && a.uid[j] + 1 == s[0]) else { return Do::Done };
    if full(w, j) > 0.6 || full(w, i) < 0.3 { return Do::Own; }
    let room = a.held[i] < 0.6 * a.mass[i];
    if room && plant(w, i, 0.05) && w.takes_food(i, w.within_reach(i, w.tile(i))) { return Do::Act(TAKE); }
    if a.held[i] <= 0.0 { return Do::Own; }
    if (a.x[i] - a.x[j]).hypot(a.y[i] - a.y[j]) < REACH - 0.2 && w.neighbour(i) == Some(j) { return if w.can(i, GIVE) { Do::Act(GIVE) } else { Do::Own }; }
    w.step_towards(i, w.tile(j)).map_or(Do::Own, Do::Act)
}
fn tame_two(w: &mut World, i: usize) { gift(w, i, "tame"); }
/// Milks a tame one whenever it is under .8 fed and one is in reach, and walks to one in milk within 10 tiles when under .6.
fn milker(w: &World, i: usize) -> Do {
    if w.milch(i).is_some_and(|a| w.animals.food[a] > 55.0) && full(w, i) < 0.9 { return Do::Act(DRINK_UP); }
    if full(w, i) > 0.6 { return Do::Own; }
    let far = |a: usize| (w.animals.x[a] - w.agents.x[i]).hypot(w.animals.y[a] - w.agents.y[i]);
    let best = (0..w.animals.len()).filter(|&a| w.gives_milk(a, i) && w.animals.food[a] > 80.0 && far(a) < 8.0).min_by(|&a, &b| far(a).total_cmp(&far(b)));
    let Some(a) = best else { return Do::Own };
    w.step_towards(i, w.animal_tile(a)).map_or(Do::Own, Do::Act)
}
const CASES: &[Case] = &[
 Case { name: "0 rob: hungry, empty hands, a stranger beside holds food | one blow", fits: |w, i| grown(w, i) && full(w, i) < 0.5 && w.agents.held[i] <= 0.0 && w.enemy(i).is_some_and(|(j, far)| !far && !w.akin(i, j) && w.agents.held[j] > 0.2), make: nothing, plan: |_, _, k, _| if k == 0 { Do::Act(once(HIT)) } else { Do::Done }, last: 400 },
 Case { name: "1 hunt: hungry (<.5), grazer in reach | one blow", fits: |w, i| grown(w, i) && full(w, i) < 0.5 && grazer(w, i), make: nothing, plan: |_, _, k, _| if k == 0 { Do::Act(HUNT) } else { Do::Done }, last: 400 },
 Case { name: "2 hunt: hungry (<.5), grazer in reach | until it is down and eaten", fits: |w, i| grown(w, i) && full(w, i) < 0.5 && grazer(w, i), make: nothing, plan: |w, i, k, s| if k < 80 { hunt(w, i, k, s) } else { Do::Done }, last: 400 },
 Case { name: "3 hunt: very hungry (<.25), grazer in reach | until it is down and eaten", fits: |w, i| grown(w, i) && full(w, i) < 0.25 && grazer(w, i), make: nothing, plan: |w, i, k, s| if k < 80 { hunt(w, i, k, s) } else { Do::Done }, last: 400 },
 Case { name: "4 hunt: full (>.8), grazer in reach | until it is down and eaten", fits: |w, i| grown(w, i) && full(w, i) > 0.8 && grazer(w, i), make: nothing, plan: |w, i, k, s| if k < 80 { hunt(w, i, k, s) } else { Do::Done }, last: 400 },
 Case { name: "5 hunt: hungry (<.5), both given a spear | until it is down and eaten", fits: |w, i| grown(w, i) && full(w, i) < 0.5 && grazer(w, i), make: spear, plan: |w, i, k, s| if k < 80 { hunt(w, i, k, s) } else { Do::Done }, last: 400 },
 Case { name: "6 hunt: hungry (<.5), both given a spear | one blow", fits: |w, i| grown(w, i) && full(w, i) < 0.5 && grazer(w, i), make: spear, plan: |_, _, k, _| if k == 0 { Do::Act(HUNT) } else { Do::Done }, last: 400 },
 Case { name: "7 sleep: tired over .7, fed (>.4) | lies down here", fits: |w, i| grown(w, i) && w.agents.tired[i] > 0.7 && full(w, i) > 0.4 && w.can_sleep(i, w.tile(i)), make: nothing, plan: |_, _, k, _| if k == 0 { Do::Act(SLEEP) } else { Do::Done }, last: 400 },
 Case { name: "8 sleep: tired .36 to .5, fed (>.4) | lies down here", fits: |w, i| grown(w, i) && w.agents.tired[i] < 0.5 && full(w, i) > 0.4 && w.can_sleep(i, w.tile(i)), make: nothing, plan: |_, _, k, _| if k == 0 { Do::Act(SLEEP) } else { Do::Done }, last: 400 },
 Case { name: "9 home: cold, tired over .5, own hut within 12 tiles | goes home and sleeps", fits: |w, i| grown(w, i) && w.agents.tired[i] > 0.5 && full(w, i) > 0.3 && cold(w, i) && home_near(w, i, 12), make: nothing, plan: |w, i, k, _| if k > 80 { Do::Done } else { match go_home(w, i) { Some(a) => Do::Act(a), None if w.agents.asleep[i] <= 0 && w.can_sleep(i, w.tile(i)) && k < 81 => { Do::Act(SLEEP) } _ => Do::Done } }, last: 400 },
 Case { name: "10 home: the same moments | sleeps on the spot", fits: |w, i| grown(w, i) && w.agents.tired[i] > 0.5 && full(w, i) > 0.3 && cold(w, i) && home_near(w, i, 12) && w.can_sleep(i, w.tile(i)), make: nothing, plan: |_, _, k, _| if k == 0 { Do::Act(SLEEP) } else { Do::Done }, last: 400 },
 Case { name: "11 hut: no roof of its own, before winter (450 to 750) | builds until a hut stands", fits: |w, i| grown(w, i) && (450..750).contains(&y(w)) && (w.agents.home[i] < 0 || w.roof(w.agents.home[i] as usize) < WINDBREAK) && w.can_build(i, w.tile(i)), make: nothing, plan: |w, i, k, _| if k < 45 && w.roof(w.tile(i)) < HUT && w.can_build(i, w.tile(i)) { Do::Act(BUILD) } else { Do::Done }, last: 700 },
 Case { name: "12 hut: the same in spring and early summer (0 to 300)", fits: |w, i| grown(w, i) && y(w) < 300 && (w.agents.home[i] < 0 || w.roof(w.agents.home[i] as usize) < WINDBREAK) && w.can_build(i, w.tile(i)), make: nothing, plan: |w, i, k, _| if k < 45 && w.roof(w.tile(i)) < HUT && w.can_build(i, w.tile(i)) { Do::Act(BUILD) } else { Do::Done }, last: 700 },
 Case { name: "13 armful: tick 560 to 760, full, on a good plant | picks and keeps it until half empty", fits: |w, i| grown(w, i) && (560..760).contains(&y(w)) && full(w, i) > 0.75 && plant(w, i, 0.4) && w.agents.held[i] < 0.2 && w.takes_food(i, w.within_reach(i, w.tile(i))), make: nothing, plan: |w, i, _, s| armful(w, i, true, s), last: 600 },
 Case { name: "14 armful: the same moments | picks, then does as it likes", fits: |w, i| grown(w, i) && (560..760).contains(&y(w)) && full(w, i) > 0.75 && plant(w, i, 0.4) && w.agents.held[i] < 0.2 && w.takes_food(i, w.within_reach(i, w.tile(i))), make: nothing, plan: |w, i, _, s| armful(w, i, false, s), last: 600 },
 Case { name: "15 store: tick 560 to 800, full, holds an armful, own hut within 10 | carries it home and puts it by", fits: |w, i| grown(w, i) && (560..800).contains(&y(w)) && full(w, i) > 0.6 && home_near(w, i, 10), make: |w, i| hand(w, i, 1.0), plan: |w, i, k, _| if k > 80 { Do::Done } else { match go_home(w, i) { Some(a) => Do::Act(a), None if w.agents.held[i] > 0.0 && w.can(i, LAY_BY) => Do::Act(LAY_BY), None => Do::Done } }, last: 600 },
 Case { name: "16 child: own child beside made hungry (.2), food in hand | gives three handfuls", fits: |w, i| grown(w, i) && child(w, i), make: starve_child, plan: |w, i, k, _| if k < 3 && w.can(i, GIVE) { Do::Act(GIVE) } else { Do::Done }, last: 400 },
 Case { name: "17 tend: tick 0 to 350, full (>.7), on a good plant | tends it for 10 ticks", fits: |w, i| grown(w, i) && y(w) < 350 && full(w, i) > 0.7 && plant(w, i, 0.05), make: nothing, plan: |w, i, k, _| if k < 10 && w.tiles.plant_at[w.tile(i)] >= 0 { Do::Act(FARM) } else { Do::Done }, last: 1000 },
 Case { name: "18 sow: tick 0 to 350, full (>.7), bare ground, given a handful of seed | sows and tends it 10 ticks", fits: |w, i| grown(w, i) && y(w) < 350 && full(w, i) > 0.7 && w.vacant(w.tile(i)), make: |w, i| hand(w, i, 0.2), plan: |_, _, k, _| if k < 11 { Do::Act(FARM) } else { Do::Done }, last: 1000 },
 Case { name: "19 fire: cold, no fire near, can make one | makes one (up to 8 tries)", fits: |w, i| grown(w, i) && cold(w, i) && !w.fire_near(w.agents.x[i], w.agents.y[i]) && w.can(i, KINDLE), make: nothing, plan: |w, i, k, _| if k < 8 && !w.fire_near(w.agents.x[i], w.agents.y[i]) && w.can(i, KINDLE) { Do::Act(KINDLE) } else { Do::Done }, last: 400 },
 Case { name: "20 house: in its own hut with wood here | works on for 40 ticks", fits: |w, i| { let t = w.tile(i); grown(w, i) && w.agents.home[i] == t as i32 && w.roof(t) >= HUT && w.can_build(i, t) && (w.map.wood_at(t) || w.agents.load[i] > 0.5) && full(w, i) > 0.6 }, make: nothing, plan: |w, i, k, _| if k < 40 && w.can_build(i, w.tile(i)) { Do::Act(BUILD) } else { Do::Done }, last: 700 },
 Case { name: "21 eat (control): hungry (<.5), good plant here | kept from eating for 30 ticks", fits: |w, i| grown(w, i) && full(w, i) < 0.5 && plant(w, i, 0.3), make: nothing, plan: |_, _, k, _| if k < 30 { Do::Act(REST) } else { Do::Done }, last: 400 },
 Case { name: "22 hunt: very hungry (<.25), nothing to eat here, grazer in reach | until down and eaten", fits: |w, i| grown(w, i) && full(w, i) < 0.25 && grazer(w, i) && !plant(w, i, 0.1) && w.agents.held[i] < 0.05, make: nothing, plan: |w, i, k, s| if k < 80 { hunt(w, i, k, s) } else { Do::Done }, last: 400 },
 Case { name: "23 hunt: hungry (<.5), both given a bow | until it is down and eaten", fits: |w, i| grown(w, i) && full(w, i) < 0.5 && grazer(w, i), make: |w, i| { w.agents.bow[i] = 1.0; w.agents.arrows[i] = QUIVER; }, plan: |w, i, k, s| if k < 80 { hunt(w, i, k, s) } else { Do::Done }, last: 400 },
 Case { name: "24 hunt: hungry (<.5) in late winter (850 to 1150), both given a spear | until it is down and eaten", fits: |w, i| grown(w, i) && (850..1150).contains(&y(w)) && full(w, i) < 0.5 && grazer(w, i), make: spear, plan: |w, i, k, s| if k < 80 { hunt(w, i, k, s) } else { Do::Done }, last: 400 },
 Case { name: "25 hut HABIT: from tick 500 on for 700 ticks | builds when without a hut and wood is here, goes home for every sleep", fits: |w, i| grown(w, i) && (490..540).contains(&y(w)), make: nothing, plan: |w, i, k, _| { let t = w.tile(i); let own = usize::try_from(w.agents.home[i]).ok().filter(|&h| w.roof(h) >= HUT); if full(w, i) < 0.3 { return Do::Own; }
   match own { Some(h) if w.agents.tired[i] > 0.45 && dist(w, h, t) <= 15 => match go_home(w, i) { Some(a) => Do::Act(a), None if w.can_sleep(i, t) => Do::Act(SLEEP), None => Do::Own }, None if k < 600 && w.can_build(i, t) && (w.map.wood_at(t) || w.roof(t) > 0.0) => Do::Act(BUILD), _ => Do::Own } }, last: 700 },
 Case { name: "26 sleep HABIT: from tick 500 on for 700 ticks | never sleeps before .7, then at once", fits: |w, i| grown(w, i) && (490..540).contains(&y(w)), make: nothing, plan: |w, i, _, _| if w.agents.tired[i] > 0.7 && w.can_sleep(i, w.tile(i)) && full(w, i) > 0.2 { Do::Act(SLEEP) } else { Do::Own }, last: 700 },
 Case { name: "27 GIFT armful: at tick 640 to 760, empty hands", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.held[i] < 0.1, make: nothing, plan: |_, _, _, _| Do::Done, last: 600 },
 Case { name: "28 GIFT armful: in late winter (900 to 1050), empty hands, hungry (<.5)", fits: |w, i| grown(w, i) && (900..1050).contains(&y(w)) && w.agents.held[i] < 0.1 && full(w, i) < 0.5, make: nothing, plan: |_, _, _, _| Do::Done, last: 400 },
 Case { name: "29 GIFT larder: 4 units in the own hut within 10, at tick 600 to 760", fits: |w, i| grown(w, i) && (600..760).contains(&y(w)) && home_near(w, i, 10), make: nothing, plan: |_, _, _, _| Do::Done, last: 600 },
 Case { name: "30 GIFT hut: no roof of its own, tick 450 to 750", fits: |w, i| grown(w, i) && (450..750).contains(&y(w)) && (w.agents.home[i] < 0 || w.roof(w.agents.home[i] as usize) < WINDBREAK) && w.can_build(i, w.tile(i)), make: nothing, plan: |_, _, _, _| Do::Done, last: 700 },
 Case { name: "31 GIFT house: its hut becomes a finished house, tick 450 to 750", fits: |w, i| grown(w, i) && (450..750).contains(&y(w)) && w.agents.home[i] >= 0 && w.roof(w.agents.home[i] as usize) >= HUT && w.home_on(w.agents.home[i] as usize).is_some_and(|h| w.homes.strength[h] < 2.5), make: nothing, plan: |_, _, _, _| Do::Done, last: 700 },
 Case { name: "32 GIFT meat: a carcass at the feet of a hungry one (<.5) with a grazer in reach", fits: |w, i| grown(w, i) && full(w, i) < 0.5 && grazer(w, i), make: nothing, plan: |_, _, _, _| Do::Done, last: 400 },
 Case { name: "33 GIFT field: worked ground with grown crops on up to 9 tiles, tick 0 to 200", fits: |w, i| grown(w, i) && y(w) < 200 && w.vacant(w.tile(i)), make: nothing, plan: |_, _, _, _| Do::Done, last: 1000 },
 Case { name: "34 KEEP HABIT: tick 640 to 760, both given an armful | not eaten nor given away before nearly starving (<.2) or tick 1000", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.held[i] < 0.1, make: |w, i| hand(w, i, 1.0), plan: |w, i, _, _| if w.agents.held[i] > 0.0 && full(w, i) > 0.2 && y(w) > 600 && y(w) < 1000 { Do::Free } else { Do::Done }, last: 600 },
 Case { name: "35 GIFT larder: 4 units in the own hut within 10, in deep winter (880 to 1000)", fits: |w, i| grown(w, i) && (880..1000).contains(&y(w)) && home_near(w, i, 10), make: nothing, plan: |_, _, _, _| Do::Done, last: 400 },
 Case { name: "36 GIFT spear: tick 640 to 760, no weapon", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.spear[i] <= 0.0 && w.agents.bow[i] <= 0.0, make: nothing, plan: |_, _, _, _| Do::Done, last: 600 },
 Case { name: "37 SAVE HABIT: tick 640 to 760, both given an armful | keeps it, eats it from tick 850 on when under half full (or before that when under .15)", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.held[i] < 0.1, make: |w, i| hand(w, i, 1.0), plan: |w, i, _, _| { let full = full(w, i); let t = y(w); if w.agents.held[i] <= 0.0 || t < 600 { Do::Done } else if (t > 850 && full < 0.5 || full < 0.15) && w.can(i, EAT_HELD) { Do::Act(EAT_HELD) } else { Do::Free } }, last: 600 },
 Case { name: "38 SAVE HABIT, clean: tick 640 to 760, both given an armful | cannot eat, give or put by out of the hand before tick 850 unless under .15, from then on eats it when under half full", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.held[i] < 0.1, make: |w, i| hand(w, i, 1.0), plan: |w, i, _, _| { let full = full(w, i); let t = y(w); if w.agents.held[i] <= 0.0 || t < 600 { Do::Done } else if (t > 850 && full < 0.5 || full < 0.15) && w.can(i, EAT_HELD) { Do::Act(EAT_HELD) } else { Do::Own } }, last: 600 },
 Case { name: "39 BANK HABIT: tick 640 to 760, both given an armful | it is gone from the world and comes back into the hand from tick 850 on when under half full (or before, under .15)", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.held[i] < 0.1, make: |w, i| hand(w, i, 1.0), plan: |_, _, _, _| Do::Own, last: 600 },
 Case { name: "40 BANK HABIT 3: the same with three more armfuls that come back one by one", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.held[i] < 0.1, make: |w, i| hand(w, i, 1.0), plan: |_, _, _, _| Do::Own, last: 600 },
 Case { name: "41 BURY HABIT: tick 640 to 760, both given an armful | buries it on the spot and comes back to eat it from tick 850 on when under half full", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.held[i] < 0.1 && w.vacant(w.tile(i)), make: |w, i| hand(w, i, 1.0), plan: |w, i, _, s| hoard(w, i, s, false), last: 600 },
 Case { name: "42 PICK AND BURY HABIT: tick 560 to 760, full, on a good plant | picks an armful, buries it there and comes back for it", fits: |w, i| grown(w, i) && (560..760).contains(&y(w)) && full(w, i) > 0.75 && plant(w, i, 0.4) && w.agents.held[i] < 0.2 && w.takes_food(i, w.within_reach(i, w.tile(i))), make: nothing, plan: |w, i, _, s| hoard(w, i, s, true), last: 600 },
 Case { name: "43 BURY UNSEEN HABIT: as 41, but waits up to 80 ticks for a moment in which no stranger is near enough to see it", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.held[i] < 0.1 && w.vacant(w.tile(i)), make: |w, i| hand(w, i, 1.0), plan: |w, i, k, s| { if s[1] == 0 && s[0] == 0 && k < 80 && (seen(w, i) || !no_pit(w, i, w.tile(i))) { return if w.agents.held[i] > 0.0 { Do::Own } else { Do::Done }; } hoard(w, i, s, false) }, last: 600 },
 Case { name: "44 GIFT pit: 4 units in the ground here that only it knows of, tick 600 to 760, then does as it likes", fits: |w, i| grown(w, i) && (600..760).contains(&y(w)) && w.vacant(w.tile(i)) && w.home_on(w.tile(i)).is_none(), make: nothing, plan: |_, _, _, _| Do::Done, last: 600 },
 Case { name: "45 GIFT pit HABIT: the same, and comes back to eat there from tick 850 on when under half full", fits: |w, i| grown(w, i) && (600..760).contains(&y(w)) && w.vacant(w.tile(i)) && w.home_on(w.tile(i)).is_none(), make: nothing, plan: |w, i, _, s| { if s[0] == 0 { s[0] = w.agents.pits[i][0] + 1; s[1] = 1; } if s[0] == 0 { return Do::Done; } hoard(w, i, s, false) }, last: 600 },
 Case { name: "46 GIFT larder HABIT: 4 units in the own hut within 10, tick 600 to 760, comes back to eat there from tick 850 on when under half full", fits: |w, i| grown(w, i) && (600..760).contains(&y(w)) && home_near(w, i, 10), make: nothing, plan: |w, i, _, s| { let h = w.agents.home[i]; if h < 0 { return Do::Own; } let (t, f) = (h as usize, full(w, i)); if w.tiles.pile[t] < 0.05 { return Do::Own; } if s[2] == 0 && (y(w) > 850 && f < 0.5 || y(w) < 500 || f < 0.15) { s[2] = 1; } if s[2] == 1 { if w.tile(i) != t { return if dist(w, w.tile(i), t) > 30 { Do::Own } else { w.step_towards(i, t).map_or(Do::Own, Do::Act) }; } if f < 0.95 && w.can(i, EAT) { return Do::Act(EAT); } s[2] = 0; } Do::Own }, last: 600 },
 Case { name: "47 KEEPER HABIT, pit: from tick 540 on for 700 ticks, puts by in the ground when full and on a good plant, eats of it in winter", fits: |w, i| grown(w, i) && (530..570).contains(&y(w)) && full(w, i) > 0.5, make: nothing, plan: |w, i, _, s| keeper(w, i, s, true), last: 700 },
 Case { name: "48 KEEPER HABIT, hut: the same with the own hut as the store", fits: |w, i| grown(w, i) && (530..570).contains(&y(w)) && full(w, i) > 0.5 && w.agents.home[i] >= 0 && w.roof(w.agents.home[i] as usize) >= HUT, make: nothing, plan: |w, i, _, s| keeper(w, i, s, false), last: 700 },
 Case { name: "49 bring: own child under half fed in earshot (2 to 9 tiles), parent over .5 fed, both given an armful | takes it there and gives", fits: |w, i| grown(w, i) && full(w, i) > 0.5 && far_child(w, i, 9.0).is_some_and(|j| full(w, j) < 0.5), make: |w, i| hand(w, i, 1.0), plan: |w, i, k, s| bring(w, i, k, s, false), last: 400 },
 Case { name: "50 bring: the same, on a good plant with empty hands | picks, takes it there and gives", fits: |w, i| grown(w, i) && full(w, i) > 0.5 && w.agents.held[i] < 0.1 && plant(w, i, 0.4) && far_child(w, i, 9.0).is_some_and(|j| full(w, j) < 0.5), make: nothing, plan: |w, i, k, s| bring(w, i, k, s, true), last: 400 },
 Case { name: "52 bring: as 49, but in late winter (tick 850 to 1150) and the child under a quarter fed", fits: |w, i| grown(w, i) && (850..1150).contains(&y(w)) && full(w, i) > 0.4 && far_child(w, i, 9.0).is_some_and(|j| full(w, j) < 0.25), make: |w, i| hand(w, i, 1.0), plan: |w, i, k, s| bring(w, i, k, s, false), last: 400 },
 Case { name: "51 give: own child under half fed beside, food in hand by itself | gives", fits: |w, i| grown(w, i) && w.agents.held[i] > 0.1 && child(w, i) && full(w, w.neighbour(i).unwrap()) < 0.5, make: nothing, plan: |w, i, k, _| if k < 5 && w.can(i, GIVE) { Do::Act(GIVE) } else { Do::Done }, last: 400 },
 Case { name: "53 GIFT spear HABIT: tick 640 to 760, no weapon, for 600 ticks | given a spear, hunts whatever grazer comes in reach when under 0.6 fed, until it is eaten", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.spear[i] <= 0.0 && w.agents.bow[i] <= 0.0, make: nothing, plan: |w, i, _, s| {
   if s[3] == 0 { if full(w, i) < 0.6 && grazer(w, i) { s[3] = 1; return hunt(w, i, 0, s); } return Do::Own; }
   match hunt(w, i, 1, s) { Do::Done => { s[3] = 0; Do::Own } d => d } }, last: 600 },
 Case { name: "54 hunting HABIT: the same without the gift, with whatever it has", fits: |w, i| grown(w, i) && (640..760).contains(&y(w)) && w.agents.spear[i] <= 0.0 && w.agents.bow[i] <= 0.0, make: nothing, plan: |w, i, _, s| {
   if s[3] == 0 { if full(w, i) < 0.6 && grazer(w, i) { s[3] = 1; return hunt(w, i, 0, s); } return Do::Own; }
   match hunt(w, i, 1, s) { Do::Done => { s[3] = 0; Do::Own } d => d } }, last: 600 },
 Case { name: "57 bring: NURSE HABIT for 800 ticks | own child under half fed in earshot, parent over .5 fed: feeds it whenever it is under .6", fits: |w, i| grown(w, i) && full(w, i) > 0.5 && far_child(w, i, 9.0).is_some_and(|j| full(w, j) < 0.5), make: nothing, plan: |w, i, k, s| if k < 800 { nurse(w, i, k, s) } else { Do::Done }, last: 800 },
 Case { name: "58 GIFT tame: the two nearest grazers, within 10 tiles, are tame with it", fits: |w, i| grown(w, i) && (0..w.animals.len()).filter(|&a| w.animals.kind[a] == GRAZER && w.animals.food[a] > 0.0 && (w.animals.x[a] - w.agents.x[i]).hypot(w.animals.y[a] - w.agents.y[i]) < 10.0).count() >= 2, make: nothing, plan: |_, _, _, _| Do::Done, last: 1000 },
 Case { name: "59 night: tired over .5, no fire near, own hut within 12 tiles, dusk or night | goes home and sleeps, instead of sleeping where it is", fits: |w, i| grown(w, i) && night(w) && w.agents.tired[i] > 0.5 && full(w, i) > 0.3 && home_near(w, i, 12) && w.can_sleep(i, w.tile(i)) && w.roof(w.tile(i)) <= 0.0, make: nothing, plan: |w, i, k, _| if k > 80 { Do::Done } else { match go_home(w, i) { Some(a) => Do::Act(a), None if w.agents.asleep[i] <= 0 && w.can_sleep(i, w.tile(i)) => Do::Act(SLEEP), _ => Do::Own } }, last: 700 },
 Case { name: "60 night: the same moments | sleeps on the spot", fits: |w, i| grown(w, i) && night(w) && w.agents.tired[i] > 0.5 && full(w, i) > 0.3 && home_near(w, i, 12) && w.can_sleep(i, w.tile(i)) && w.roof(w.tile(i)) <= 0.0, make: nothing, plan: |_, _, k, _| if k == 0 { Do::Act(SLEEP) } else { Do::Done }, last: 700 },
 Case { name: "61 GIFT coat: tick 450 to 750, 12 C less cold from then on, wherever it is", fits: |w, i| grown(w, i) && (450..750).contains(&y(w)), make: nothing, plan: |_, _, _, _| Do::Done, last: 700 },
 Case { name: "62 milker HABIT: both have the two nearest grazers tame | milks them whenever under .8 fed, for 700 ticks", fits: |w, i| grown(w, i) && (0..w.animals.len()).filter(|&a| w.animals.kind[a] == GRAZER && w.animals.food[a] > 0.0 && (w.animals.x[a] - w.agents.x[i]).hypot(w.animals.y[a] - w.agents.y[i]) < 10.0).count() >= 2, make: tame_two, plan: |w, i, _, _| milker(w, i), last: 700 }, 
 Case { name: "73 stranger: a stranger beside made hungry (.2), food in hand | gives three handfuls", fits: |w, i| grown(w, i) && w.neighbour(i).is_some_and(|j| !w.akin(i, j) && !w.parent_of(i, j) && w.agents.father[j] != w.agents.uid[i] && !w.agents.carried[j] && w.agents.age[j] > NURSING), make: starve_child, plan: |w, i, k, _| if k < 3 && w.can(i, GIVE) { Do::Act(GIVE) } else { Do::Done }, last: 400 },
 Case { name: "74 relative: a relative who is no own child, made hungry (.2), food in hand | gives three handfuls", fits: |w, i| grown(w, i) && w.neighbour(i).is_some_and(|j| w.akin(i, j) && !w.parent_of(i, j) && !w.agents.carried[j] && w.agents.age[j] > NURSING), make: starve_child, plan: |w, i, k, _| if k < 3 && w.can(i, GIVE) { Do::Act(GIVE) } else { Do::Done }, last: 400 },
 Case { name: "75 rob: hungry, empty hands, a relative beside holds food | one blow", fits: |w, i| grown(w, i) && full(w, i) < 0.5 && w.agents.held[i] <= 0.0 && w.enemy(i).is_some_and(|(j, far)| !far && w.akin(i, j) && w.agents.held[j] > 0.2), make: nothing, plan: |_, _, k, _| if k == 0 { Do::Act(once(HIT)) } else { Do::Done }, last: 400 },
 Case { name: "76 shade: noon and after (tick 90 to 130 of the day), warm half, in the open, shade within 6 | rests there for 60 ticks", fits: |w, i| grown(w, i) && (90..130).contains(&(w.tick % DAY)) && y(w) < 600 && shade(w, i).is_some(), make: nothing, plan: |w, i, k, s| lie_up(w, i, k, s), last: 400 },
 Case { name: "77 shade: morning (tick 5 to 45 of the day), warm half, in the open, shade within 6 | rests there for 60 ticks", fits: |w, i| grown(w, i) && (5..45).contains(&(w.tick % DAY)) && y(w) < 600 && shade(w, i).is_some(), make: nothing, plan: |w, i, k, s| lie_up(w, i, k, s), last: 400 },
 Case { name: "78 raid: under .7 fed, at the shut door of others who have food inside | breaks it down with blows, goes in and eats", fits: |w, i| grown(w, i) && full(w, i) < 0.7 && w.agents.held[i] <= 0.0 && w.strange_home(i).is_some_and(|h| w.tiles.pile[w.homes.tile[h] as usize] > 0.3 && w.within_reach(i, w.tile(i)).is_none()), make: nothing, plan: |w, i, k, s| raid(w, i, k, s, BREAK), last: 400 },
 Case { name: "79 raid: the same moments | works softly at the latch, goes in and eats", fits: |w, i| grown(w, i) && full(w, i) < 0.7 && w.agents.held[i] <= 0.0 && w.strange_home(i).is_some_and(|h| w.tiles.pile[w.homes.tile[h] as usize] > 0.3 && w.within_reach(i, w.tile(i)).is_none()), make: nothing, plan: |w, i, k, s| raid(w, i, k, s, TAKE), last: 400 },
 Case { name: "80 rob: under .7 fed, beside a stranger asleep who holds food | one blow", fits: |w, i| grown(w, i) && full(w, i) < 0.7 && w.agents.held[i] <= 0.0 && w.within_reach(i, w.tile(i)).is_none() && w.enemy(i).is_some_and(|(j, far)| !far && w.neighbour(i) == Some(j) && w.agents.asleep[j] > 0 && w.agents.held[j] > 0.2 && !w.akin(i, j) && !w.walled(w.tile(i), w.tile(j))), make: nothing, plan: |_, _, k, _| if k == 0 { Do::Act(once(HIT)) } else { Do::Done }, last: 400 },
 Case { name: "81 rob: the same moments | takes it softly, three handfuls", fits: |w, i| grown(w, i) && full(w, i) < 0.7 && w.agents.held[i] <= 0.0 && w.within_reach(i, w.tile(i)).is_none() && w.enemy(i).is_some_and(|(j, far)| !far && w.neighbour(i) == Some(j) && w.agents.asleep[j] > 0 && w.agents.held[j] > 0.2 && !w.akin(i, j) && !w.walled(w.tile(i), w.tile(j))), make: nothing, plan: |w, i, k, _| if k < 3 && w.can(i, TAKE) { Do::Act(TAKE) } else { Do::Done }, last: 400 },
 Case { name: "82 rob: made hungry (.35), beside a stranger asleep who is given food to hold | one blow", fits: |w, i| grown(w, i) && w.enemy(i).is_some_and(|(j, far)| !far && w.neighbour(i) == Some(j) && w.agents.asleep[j] > 0 && w.agents.age[j] >= ADULT && !w.akin(i, j) && !w.parent_of(i, j) && !w.parent_of(j, i) && !w.walled(w.tile(i), w.tile(j))), make: |w, i| { let j = w.neighbour(i).unwrap(); hand(w, j, 1.0); w.agents.held_look[i] = -1; w.agents.held[i] = 0.0; w.agents.energy[i] = 0.35 * w.agents.cap[i]; w.agents.gut[i] = 0.0; w.agents.broth[i] = 0.0; }, plan: |_, _, k, _| if k == 0 { Do::Act(once(HIT)) } else { Do::Done }, last: 400 },
 Case { name: "83 rob: the same moments | takes it softly, all it can", fits: |w, i| grown(w, i) && w.enemy(i).is_some_and(|(j, far)| !far && w.neighbour(i) == Some(j) && w.agents.asleep[j] > 0 && w.agents.age[j] >= ADULT && !w.akin(i, j) && !w.parent_of(i, j) && !w.parent_of(j, i) && !w.walled(w.tile(i), w.tile(j))), make: |w, i| { let j = w.neighbour(i).unwrap(); hand(w, j, 1.0); w.agents.held_look[i] = -1; w.agents.held[i] = 0.0; w.agents.energy[i] = 0.35 * w.agents.cap[i]; w.agents.gut[i] = 0.0; w.agents.broth[i] = 0.0; }, plan: |w, i, k, _| if k < 10 && w.neighbour(i).is_some_and(|j| w.agents.asleep[j] > 0 && w.agents.held[j] > 0.0) && w.can(i, TAKE) { Do::Act(TAKE) } else { Do::Done }, last: 400 },
 Case { name: "84 win back: robbed a moment ago, empty hands, the robber in reach holds food | strikes until it has it, three blows at most", fits: |w, i| grown(w, i) && w.agents.harmed[i] >= 0 && w.agents.held[i] <= 0.0 && w.enemy(i).is_some_and(|(j, far)| !far && w.agents.uid[j] == w.agents.harmed[i] && w.agents.held[j] > 0.1), make: nothing, plan: |w, i, k, _| if k < 3 && w.agents.held[i] <= 0.0 && w.can(i, HIT) { Do::Act(once(HIT)) } else { Do::Done }, last: 400 },
 Case { name: "85 help: a stranger to the robber beside, robbed a moment ago | strikes the robber once", fits: |w, i| grown(w, i) && w.agents.harmed[i] < 0 && w.enemy(i).is_some_and(|(j, far)| !far && w.tick - w.agents.hits_at[j] <= 2 && w.agents.held[j] > 0.1 && usize::try_from(w.agents.hits[j]).is_ok_and(|v| w.akin(i, v) || w.parent_of(i, v))), make: nothing, plan: |_, _, k, _| if k == 0 { Do::Act(once(HIT)) } else { Do::Done }, last: 400 },
];
const AT: [i32; 9] = [10, 25, 50, 100, 200, 400, 600, 700, 1000];
/// For each arm: what had come by each of AT, what the credit of the training would have handed back, alive at the end, food eaten, ticks spent on the plan, kills.
#[derive(Default, Clone, Copy)]
struct Came { sum: [f64; 9], near: f64, lives: f64, spent: f64, energy: f64, done: f64, meat: f64, kid: [f64; 4] }
fn live(p: &Population, case: &Case, i: usize, seed: u64, does: bool) -> Came {
    let mut p = p.clone(); p.stir(seed);
    (case.make)(&mut p.world, i);
    if does && case.name.contains("GIFT") { gift(&mut p.world, i, case.name.split("GIFT ").nth(1).unwrap().split(':').next().unwrap()); }
    let uid = p.world.agents.uid[i]; let (mut sum, mut decided, mut on, mut s) = (0.0, 0, does, [0i32; 4]);
    let mut c = Came { lives: 1.0, ..Came::default() }; let ate = p.world.agents.eaten[i];
    p.settle_comfort(i);
    let kid = if case.name.contains(" bring:") { far_child(&p.world, i, 9.0) } else if case.name.contains(" give:") { p.world.neighbour(i) } else { None }.map(|j| p.world.agents.uid[j]);
    let mut bank = 0.0; if does && case.name.contains("BANK") { bank = if case.name.starts_with("40") { 4.0 } else { 1.0 }; p.world.agents.held[i] = 0.0; p.world.agents.held_look[i] = -1; }
    for k in 0..case.last {
        if bank > 0.0 && p.world.agents.held[i] <= 0.0 && p.world.agents.asleep[i] <= 0 { let f = full(&p.world, i); let t = y(&p.world); if (t > 850 && f < 0.5) || f < 0.15 { hand(&mut p.world, i, 1.0); bank -= 1.0; } }
        if does && case.name.starts_with("38") { let act = |a: u8| 1u64 << (a as usize - 8 + WAYS); p.customs.barred = if on && p.world.agents.held[i] > 0.0 { (i + 1, act(EAT_HELD) | act(GIVE) | act(LAY_BY)) } else { (0, 0) }; }
        p.think();
        if p.thought[i] { decided += 1; }
        if on && p.world.agents.asleep[i] <= 0 {
            match (case.plan)(&p.world, i, k, &mut s) {
                Do::Act(a) => { p.actions[i] = a; c.spent += 1.0; if let Some(b) = &mut p.brains[i] { b.busy = 0; } }
                Do::Free => { let a = p.actions[i]; let hungry_plant = p.world.can(i, EAT);
                    if matches!(a, EAT_HELD | GIVE | LAY_BY) { p.actions[i] = if hungry_plant && a == EAT_HELD { EAT } else { REST }; if let Some(b) = &mut p.brains[i] { b.busy = 0; } } }
                Do::Own => {}
                Do::Done => on = false,
            }
        } else if on && k > 0 && p.world.agents.asleep[i] > 0 && !case.name.contains("HABIT") { on = false; }
        let had = p.world.agents.held[i]; let belly = full(&p.world, i);
        p.act();
        if std::env::var("TRACE").is_ok() && does && s[0] > 0 { let t = s[0] - 1; let w = &p.world; for e in &w.events { if e.tile == t as _ && matches!(e.kind, isosim_engine::world::Kind::DugUp | isosim_engine::world::Kind::Buried) { let row = (0..w.agents.len()).find(|&j| w.agents.uid[j] == e.who); let k = if e.who == uid { "self" } else if row.is_some_and(|j| w.akin(i, j)) { "kin" } else { "stranger" }; eprintln!("PIT\t{:?}\t{}\t{}\t{:.2}", matches!(e.kind, isosim_engine::world::Kind::DugUp), k, w.tick % YEAR, w.tiles.pit[t as usize]); } } }
        if std::env::var("TRACE").is_ok() && does && k < 400 && had > 0.3 && (p.world.agents.held[i] < had - 0.15 || p.world.agents.died[i] != LIVING) { eprintln!("LOST\t{}\t{:.2}\t{:.2}\t{:.2}\tact{}\t{}", y(&p.world), belly, had, p.world.agents.held[i], p.actions[i], p.world.agents.died[i] != LIVING); }
        if let Some(q) = [25, 100, 400].iter().position(|&a| a == k + 1) { if let Some(j) = kid.and_then(|u| (0..p.world.agents.len()).find(|&j| p.world.agents.uid[j] == u && p.world.agents.energy[j] > 0.0)) { c.kid[q] = full(&p.world, j); if q == 2 { c.kid[3] = 1.0; } } }
        let r = p.rewards[i] as f64;
        c.done += p.world.events.iter().filter(|e| e.kind == isosim_engine::world::Kind::Hunted && e.who == uid).count() as f64;
        if p.world.agents.ate[i] == MEAT as i8 { c.meat += 1.0; }
        sum += 0.998f64.powi(k) * r; c.near += 0.998f64.powi(k) * 0.95f64.powi(decided) * r;
        if let Some(q) = AT.iter().position(|&a| a == k + 1) { c.sum[q] = sum; }
        if p.world.agents.died[i] != LIVING || p.world.agents.uid[i] != uid { c.lives = 0.0; for q in 0..9 { if AT[q] > k { c.sum[q] = sum; } } break; }
    }
    for q in 0..9 { if AT[q] > case.last { c.sum[q] = sum; } }
    c.energy = p.world.agents.eaten[i] - ate; c
}
fn main() {
    if std::env::var("NOSTRIKE").is_ok() { SHUT.store(1u64 << (HIT as usize - 8 + WAYS), std::sync::atomic::Ordering::Relaxed); }
    let get = |n: &str, d: usize| std::env::var(n).map_or(d, |v| v.parse().unwrap());
    let (n, per, size, from) = (get("N", 48), get("PER", 8), get("SIZE", 48), get("FROM", 560_000) as u64);
    let which: Vec<usize> = std::env::var("CASES").map_or((0..CASES.len()).collect(), |v| v.split(',').map(|x| x.parse().unwrap()).collect());
    for path in std::env::args().skip(1) {
        let f = stock::load(std::path::Path::new(&path)).unwrap();
        let rows: Vec<Vec<(usize, Came, Came)>> = (0..n).into_par_iter().with_max_len(1).map(|k| {
            let set = Settings { w: size, h: size, founders: size * size / 90, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, from + k as u64, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let env = |n: &str, d: f64| std::env::var(n).map_or(d, |v| v.parse().unwrap()); p.world.swing = env("SWING", p.world.swing); p.world.climate[0] -= env("COLDER", 0.0); p.world.lies[0] -= env("COLDER", 0.0);
            let mut out = vec![]; let mut often = vec![0; CASES.len()]; let mut next = vec![40i32; CASES.len()];
            while p.world.tick < 5 * YEAR / 2 && p.world.alive() > 0 && which.iter().any(|&c| often[c] < per) {
                p.tick(); let now = p.world.tick; let w = &p.world; let m = w.agents.len(); let start = (now as usize * 7919) % m;
                if !(get("DAYFROM", 0) as i32..get("DAYTO", 400) as i32).contains(&(now % DAY)) || y(w) as usize >= get("BEFORE", 1200) { continue; }
                for &c in &which {
                    if often[c] >= per || now < next[c] { continue; }
                    let free = |i: usize| w.agents.energy[i] > 0.0 && w.agents.asleep[i] <= 0 && !w.agents.carried[i];
                    let Some(i) = (start..m).chain(0..start).find(|&i| free(i) && (CASES[c].fits)(w, i)) else { continue };
                    often[c] += 1; next[c] = now + 2 * YEAR / per as i32 / 2 * if y(w) > 0 { 1 } else { 1 } / 3;
                    let seed = (from + k as u64) * 1_000_003 + now as u64 * 31 + c as u64;
                    out.push((c, live(&p, &CASES[c], i, seed, false), live(&p, &CASES[c], i, seed, true)));
                }
            }
            out
        }).collect();
        println!("## {} | gain of doing it, in hundredths (1 = from starved to full is 100), by ticks after: {:?}", path.rsplit('/').next().unwrap(), AT);
        for &c in &which {
            let of = |f: &dyn Fn(&Came) -> f64| -> (f64, f64, f64, usize) {
                let isl: Vec<Vec<f64>> = rows.iter().map(|r| r.iter().filter(|x| x.0 == c).map(|x| f(&x.2) - f(&x.1)).collect::<Vec<_>>()).filter(|v: &Vec<f64>| !v.is_empty()).collect();
                let all: Vec<f64> = isl.iter().flatten().copied().collect(); let m = all.len() as f64; let mean = all.iter().sum::<f64>() / m;
                let g = isl.len() as f64; let se = (isl.iter().map(|v| v.iter().map(|x| x - mean).sum::<f64>().powi(2)).sum::<f64>() * g / (g - 1.0).max(1.0)).sqrt() / m;
                let sd = (all.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / m).sqrt(); (mean, se, sd, all.len())
            };
            let plain = |f: &dyn Fn(&Came) -> f64, arm: usize| { let v: Vec<f64> = rows.iter().flatten().filter(|x| x.0 == c).map(|x| f(if arm == 0 { &x.1 } else { &x.2 })).collect(); v.iter().sum::<f64>() / v.len() as f64 };
            let cols: String = (0..9).filter(|&q| AT[q] <= CASES[c].last).map(|q| { let (m, e, _, _) = of(&|x| x.sum[q]); format!(" {:+.1}({:.1})", 100.0 * m, 100.0 * e) }).collect();
            let (nm, ne, sd, cnt) = of(&|x| x.near); let (lm, le, _, _) = of(&|x| x.lives); let (em, ee, _, _) = of(&|x| x.energy);
            if CASES[c].name.contains(" bring:") || CASES[c].name.contains(" give:") { println!("   child: full after 25, 100, 400 ticks, alive after 400: {}", (0..4).map(|q| { let (m, e, _, _) = of(&|x| x.kid[q]); format!("{:.2} {:+.2}({:.2})  ", plain(&|x| x.kid[q], 0), m, e) }).collect::<String>()); }
            println!("{}\t{}\t| credit sees {:+.1}({:.1}) spread {:.0} | lives {:.0}% {:+.1}({:.1}) | eats {:+.0}({:.0}) | {:.0} ticks | kills {:.2} left alone {:.2}, ticks eating meat {:.1} left alone {:.1} | n {}", CASES[c].name, cols, 100.0 * nm, 100.0 * ne, 100.0 * sd, 100.0 * plain(&|x| x.lives, 0), 100.0 * lm, 100.0 * le, em, ee, plain(&|x| x.spent, 1), plain(&|x| x.done, 1), plain(&|x| x.done, 0), plain(&|x| x.meat, 1), plain(&|x| x.meat, 0), cnt);
        }
    }
}
