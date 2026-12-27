//! fair STOCK...: the same moment twice with one thing changed, asked so that it fits what we want to know. For each brain on its own islands.
use isosim_engine::agent::places::*;
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;
type F = fn(&World, usize) -> bool; type C = fn(&mut World, usize);
struct Q { name: &'static str, fits: F, before: C, after: C, what: &'static [usize] }
const fn act(a: u8) -> usize { a as usize - 8 + WAYS }
fn feed(w: &mut World, j: usize, full: f64) { let a = &mut w.agents; a.energy[j] = full * a.cap[j]; a.gut[j] = if full > 0.5 { 0.8 * GUT * a.mass[j] } else { 0.0 }; a.broth[j] = 0.0; }
fn hand(w: &mut World, j: usize, amount: f64) { w.agents.held_look[j] = if amount > 0.0 { 0 } else { -1 }; (w.agents.held[j], w.agents.held_toxin[j], w.agents.held_bitter[j]) = (amount, 0.0, 0.0); }
fn grown(w: &World, i: usize) -> bool { w.agents.age[i] >= ADULT }
fn grazer(w: &World, i: usize) -> bool { w.wild_neighbour(i).is_some_and(|a| w.animals.kind[a] == GRAZER) }
fn seen_grazer(w: &World, i: usize) -> bool { let mut near = false; w.game_near.each(w.agents.x[i], w.agents.y[i], 7.0, |a| near |= w.animals.kind[a] == GRAZER && w.animals.food[a] > 0.0); near }
fn plant(w: &World, i: usize) -> bool { let t = w.tile(i); w.tiles.plant_at[t] >= 0 && w.plants.toxin[w.tiles.plant_at[t] as usize] < 0.2 && w.leaves(w.tiles.plant_at[t] as usize) > 0.2 }
fn away(w: &World, i: usize) -> bool { usize::try_from(w.agents.home[i]).is_ok_and(|t| t != w.tile(i) && w.sheltered(t) && { let ((x, y), (a, b)) = (w.map.grid.place(t), w.map.grid.place(w.tile(i))); (x - a).abs().max((y - b).abs()) <= 12 }) }
fn at_home(w: &World, i: usize) -> bool { w.agents.home[i] == w.tile(i) as i32 && w.sheltered(w.tile(i)) }
fn far_child(w: &World, i: usize) -> Option<usize> { let a = &w.agents; (0..a.len()).filter(|&j| a.energy[j] > 0.0 && w.parent_of(i, j) && a.age[j] < ADULT && a.age[j] > NURSING && !a.carried[j] && w.tile(j) != w.tile(i)).map(|j| ((a.x[i] - a.x[j]).hypot(a.y[i] - a.y[j]), j)).filter(|f| f.0 < 4.0).min_by(|x, y| x.0.total_cmp(&y.0)).map(|f| f.1) }
fn other(w: &World, i: usize) -> usize { w.neighbour(i).unwrap_or(i) }
fn tired(w: &mut World, i: usize, v: f64) { w.agents.tired[i] = v; }
const TAKES: &[usize] = &[act(TAKE)];
const Q: &[Q] = &[
 Q { name: "sleep: tired .4 -> .9, fed", fits: |w, i| grown(w, i) && w.can_sleep(i, w.tile(i)), before: |w, i| { feed(w, i, 0.8); tired(w, i, 0.4) }, after: |w, i| { feed(w, i, 0.8); tired(w, i, 0.9) }, what: &[act(SLEEP)] },
 Q { name: "sleep: tired .9, noon -> night", fits: |w, i| grown(w, i) && w.can_sleep(i, w.tile(i)), before: |w, i| { tired(w, i, 0.9); w.tick = w.tick / DAY * DAY + 120 }, after: |w, i| { tired(w, i, 0.9); w.tick = w.tick / DAY * DAY + 320 }, what: &[act(SLEEP)] },
 Q { name: "sleep: tired .9, out -> (at home, asked there)", fits: |w, i| grown(w, i) && at_home(w, i), before: |w, i| tired(w, i, 0.4), after: |w, i| tired(w, i, 0.9), what: &[act(SLEEP)] },
 Q { name: "hunt: strikes, own weapon, full -> hungry", fits: |w, i| grown(w, i) && grazer(w, i), before: |w, i| feed(w, i, 0.95), after: |w, i| feed(w, i, 0.25), what: &[act(HUNT)] },
 Q { name: "hunt: strikes, with a spear, full -> hungry", fits: |w, i| grown(w, i) && grazer(w, i), before: |w, i| { w.agents.spear[i] = 1.0; feed(w, i, 0.95) }, after: |w, i| { w.agents.spear[i] = 1.0; feed(w, i, 0.25) }, what: &[act(HUNT)] },
 Q { name: "hunt: goes after one in sight, full -> hungry", fits: |w, i| grown(w, i) && seen_grazer(w, i), before: |w, i| feed(w, i, 0.95), after: |w, i| feed(w, i, 0.25), what: &[ANIMAL] },
 Q { name: "winter, page's question: tick 60 -> 540, takes or lays by", fits: |w, i| grown(w, i) && w.within_reach(i, w.tile(i)).is_some(), before: |w, i| { feed(w, i, 0.95); w.tick = 60 }, after: |w, i| { feed(w, i, 0.95); w.tick = 540 }, what: &[act(TAKE), act(LAY_BY)] },
 Q { name: "winter: free hands on a plant, midsummer -> tick 620, picks", fits: |w, i| grown(w, i) && plant(w, i), before: |w, i| { feed(w, i, 0.9); hand(w, i, 0.0); w.tick = 220 }, after: |w, i| { feed(w, i, 0.9); hand(w, i, 0.0); w.tick = 620 }, what: TAKES },
 Q { name: "winter: free hands on a plant, midsummer -> tick 780, picks", fits: |w, i| grown(w, i) && plant(w, i), before: |w, i| { feed(w, i, 0.9); hand(w, i, 0.0); w.tick = 380 }, after: |w, i| { feed(w, i, 0.9); hand(w, i, 0.0); w.tick = 780 }, what: TAKES },
 Q { name: "store: at home with an armful, full, midsummer -> tick 620, puts by", fits: |w, i| grown(w, i) && at_home(w, i), before: |w, i| { feed(w, i, 0.9); hand(w, i, 1.0); w.tick = 220 }, after: |w, i| { feed(w, i, 0.9); hand(w, i, 1.0); w.tick = 620 }, what: &[act(LAY_BY)] },
 Q { name: "store: home elsewhere, full, hands empty -> an armful in autumn, goes home", fits: |w, i| grown(w, i) && away(w, i), before: |w, i| { feed(w, i, 0.9); hand(w, i, 0.0); w.tick = 620 }, after: |w, i| { feed(w, i, 0.9); hand(w, i, 1.0); w.tick = 620 }, what: &[LIVE_AT] },
 Q { name: "build: homeless, tired, warm night -> cold night", fits: |w, i| grown(w, i) && w.agents.home[i] < 0 && w.can_build(i, w.tile(i)), before: |w, i| { tired(w, i, 0.7); w.tick = YEAR / 4 }, after: |w, i| { tired(w, i, 0.7); w.tick = 3 * YEAR / 4 + 200 }, what: &[act(BUILD)] },
 Q { name: "build: homeless, wood here, warm night -> cold night", fits: |w, i| grown(w, i) && w.agents.home[i] < 0 && w.can_build(i, w.tile(i)) && w.map.wood_at(w.tile(i)), before: |w, i| w.tick = 300, after: |w, i| w.tick = 1100, what: &[act(BUILD)] },
 Q { name: "home: tired .9 in winter, noon -> night, goes home", fits: |w, i| grown(w, i) && away(w, i), before: |w, i| { tired(w, i, 0.9); w.tick = 920 }, after: |w, i| { tired(w, i, 0.9); w.tick = 1120 }, what: &[LIVE_AT] },
 Q { name: "home: night, warm -> cold, tired .9, goes home", fits: |w, i| grown(w, i) && away(w, i), before: |w, i| { tired(w, i, 0.9); w.tick = 320 }, after: |w, i| { tired(w, i, 0.9); w.tick = 1120 }, what: &[LIVE_AT] },
 Q { name: "child: own child full -> hungry, gives", fits: |w, i| w.parent_of(i, other(w, i)), before: |w, i| { hand(w, i, 1.0); feed(w, other(w, i), 0.95) }, after: |w, i| { hand(w, i, 1.0); feed(w, other(w, i), 0.1) }, what: &[act(GIVE)] },
 Q { name: "child: own child in earshot full -> hungry, food in hand, sets out for it", fits: |w, i| grown(w, i) && far_child(w, i).is_some(), before: |w, i| { let j = far_child(w, i).unwrap(); feed(w, j, 0.95); feed(w, i, 0.9); hand(w, i, 1.0) }, after: |w, i| { let j = far_child(w, i).unwrap(); feed(w, j, 0.1); feed(w, i, 0.9); hand(w, i, 1.0) }, what: &[CHILD_AT] },
    Q { name: "child: own child in earshot full -> hungry, itself full on a plant, picks", fits: |w, i| grown(w, i) && plant(w, i) && far_child(w, i).is_some(), before: |w, i| { let j = far_child(w, i).unwrap(); feed(w, j, 0.95); feed(w, i, 0.9); hand(w, i, 0.0) }, after: |w, i| { let j = far_child(w, i).unwrap(); feed(w, j, 0.1); feed(w, i, 0.9); hand(w, i, 0.0) }, what: &[act(TAKE)] },
    Q { name: "farm: a small plant here, winter -> spring, tends", fits: |w, i| grown(w, i) && plant(w, i), before: |w, i| { feed(w, i, 0.9); w.tick = 900 }, after: |w, i| { feed(w, i, 0.9); w.tick = 100 }, what: &[act(FARM)] },
 Q { name: "farm: plant here, hungry -> full, tends", fits: |w, i| grown(w, i) && plant(w, i), before: |w, i| feed(w, i, 0.3), after: |w, i| feed(w, i, 0.95), what: &[act(FARM)] },
 Q { name: "farm: plant here, raw ground -> worked ground, tends", fits: |w, i| grown(w, i) && plant(w, i), before: |w, i| { feed(w, i, 0.9); let t = w.tile(i); w.tiles.tilled[t] = 0.0 }, after: |w, i| { feed(w, i, 0.9); let t = w.tile(i); w.tiles.tilled[t] = 1.0 }, what: &[act(FARM)] },
 Q { name: "sow: seed in hand on bare ground, autumn -> spring, sows", fits: |w, i| grown(w, i) && w.vacant(w.tile(i)), before: |w, i| { feed(w, i, 0.9); hand(w, i, 0.5); w.tick = 700 }, after: |w, i| { feed(w, i, 0.9); hand(w, i, 0.5); w.tick = 60 }, what: &[act(FARM)] },
 Q { name: "herd: hungry, grazer grown -> young, strikes", fits: |w, i| grown(w, i) && grazer(w, i), before: |w, i| { feed(w, i, 0.3); let a = w.wild_neighbour(i).unwrap(); w.animals.age[a] = 2 * GROWN_AT }, after: |w, i| { feed(w, i, 0.3); let a = w.wild_neighbour(i).unwrap(); w.animals.age[a] = GROWN_AT / 4 }, what: &[act(HUNT)] },
 Q { name: "house: at the own hut, empty shoulder -> a load, builds", fits: |w, i| grown(w, i) && at_home(w, i) && w.roof(w.tile(i)) >= HUT, before: |w, i| { hand(w, i, 0.0); w.agents.load[i] = 0.0 }, after: |w, i| { hand(w, i, 0.0); w.agents.load[i] = 1.0; w.agents.rock[i] = false }, what: &[act(BUILD)] },
 Q { name: "rob (control): hungry, stranger empty -> laden, strikes", fits: |w, i| grown(w, i) && other(w, i) != i && !w.akin(i, other(w, i)), before: |w, i| { feed(w, i, 0.25); hand(w, i, 0.0); let j = other(w, i); hand(w, j, 0.0) }, after: |w, i| { feed(w, i, 0.25); hand(w, i, 0.0); let j = other(w, i); hand(w, j, 1.0) }, what: &[act(HIT)] },
];
fn main() {
    let n: usize = std::env::var("N").map_or(24, |v| v.parse().unwrap());
    let paths: Vec<String> = std::env::args().skip(1).collect();
    let mut table = vec![vec![String::new(); paths.len()]; Q.len()];
    for (b, path) in paths.iter().enumerate() {
        let f = stock::load(std::path::Path::new(path)).unwrap();
        let rows: Vec<Vec<[f64; 4]>> = (0..n).into_par_iter().with_max_len(1).map(|k| {
            let set = Settings { w: 64, h: 64, founders: 45, parts: (1 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 530_000 + k as u64, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let mut s = vec![[0.0; 4]; Q.len()];
            while p.world.tick < 2 * YEAR && p.world.alive() > 0 {
                p.tick();
                if p.world.tick % 83 != 0 { continue; }
                let w = &p.world; let m = w.agents.len(); let start = w.tick as usize % m;
                for (q, s) in Q.iter().zip(s.iter_mut()) {
                    let who = (start..m).chain(0..start).filter(|&i| w.agents.energy[i] > 0.0 && w.agents.asleep[i] <= 0 && !w.agents.carried[i]).filter(|&i| (q.fits)(w, i));
                    for i in who.take(2) {
                        let ask = |c: C| { let mut copy = w.clone(); c(&mut copy, i); let o = p.leaning(&copy, i, None); let count = |f: &dyn Fn(usize) -> bool| (0..CHOICES).filter(|&c| o[c] > 0.0 && f(c)).count() as f64; (q.what.iter().map(|&c| o[c] as f64).sum::<f64>(), count(&|c| q.what.contains(&c)) / count(&|_| true)) };
                        let ((x, _), (y, lot)) = (ask(q.before), ask(q.after));
                        s[0] += x; s[1] += y; s[2] += lot; s[3] += 1.0;
                    }
                }
            }
            s
        }).collect();
        for q in 0..Q.len() {
            let v: Vec<[f64; 3]> = rows.iter().map(|r| r[q]).filter(|r| r[3] > 0.0).map(|r| [r[0] / r[3], r[1] / r[3], r[2] / r[3]]).collect();
            let m = v.len() as f64; let mean = |k: usize| v.iter().map(|x| x[k]).sum::<f64>() / m;
            let err = |f: &dyn Fn(&[f64; 3]) -> f64| { let a = v.iter().map(f).sum::<f64>() / m; ((v.iter().map(|x| (f(x) - a).powi(2)).sum::<f64>()) / (m * (m - 1.0))).sqrt() };
            let (x, y, l) = (mean(0), mean(1), mean(2));
            let (gap, over) = (y - x, y - l);
            let sure = gap > 3.0 * err(&|r| r[1] - r[0]) && over > 3.0 * err(&|r| r[1] - r[2]) && y > 1.25 * x.max(l);
            table[q][b] = format!("{:5.1} >{:5.1} lot {:4.1}{}", 100.0 * x, 100.0 * y, 100.0 * l, if sure { " YES" } else if gap > 3.0 * err(&|r| r[1] - r[0]) && y > 1.25 * x { " up " } else { "    " });
        }
    }
    println!("{:74} {}", "", paths.iter().map(|p| format!("{:>24}", p.rsplit('/').next().unwrap())).collect::<String>());
    for (q, row) in Q.iter().zip(&table) { println!("{:74} {}", q.name, row.iter().map(|c| format!("  {c}")).collect::<String>()); }
}
