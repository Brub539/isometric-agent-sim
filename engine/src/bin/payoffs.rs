//! What each skill is worth, played by hand-written rules, and why.
//!   spread RUNS DAYS SKILLS   does a skill spread when rare, even and common?
//!   whole  RUNS DAYS SKILLS   how many can live where all have it, and where nobody has?
//!   why    RUNS DAYS          who gives and strikes, what it costs and what it brings
use isosim_engine::controllers::*;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;

const ALL: u32 = (1 << PARTS.len()) - 1;
const WHOLE: u32 = (1 << SKILLS.len()) - 1;

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}
fn error(v: &[f64]) -> f64 {
    let m = mean(v);
    v.iter().map(|x| (x - m).powi(2)).sum::<f64>().sqrt() / v.len() as f64
}

struct Isle {
    w: World,
    p: Planner,
    acts: Vec<u8>,
}

impl Isle {
    fn new(seed: u64, skills: [u32; 2], share: f64, size: usize) -> Self {
        let set = Settings { w: size, h: size, shape: 0, founders: 160, parts: ALL, lottery: false };
        Isle { w: World::new(set, 300 + seed), p: Planner::new(seed, skills, share), acts: vec![] }
    }
    fn tick(&mut self) {
        self.p.decide(&self.w, &mut self.acts);
        self.w.step(&self.acts);
    }
    fn alive(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.w.agents.len()).filter(|&i| self.w.agents.energy[i] > 0.0)
    }
}

/// Growth of the odds of having the skill, per day in percent: the same number at any share means it always pays alike.
fn spread(seed: u64, days: usize, skill: u32, share: f64) -> f64 {
    let mut isle = Isle::new(seed, [WHOLE, WHOLE & !skill], share, 64);
    let odds = |isle: &Isle| {
        let have = isle.alive().filter(|&i| isle.p.first(isle.w.agents.line[i])).count() as f64;
        let all = isle.alive().count() as f64;
        ((have + 0.5) / (all - have + 0.5)).ln()
    };
    let start = odds(&isle);
    (0..days * 400).for_each(|_| isle.tick());
    100.0 * (odds(&isle) - start) / days as f64
}

/// Mean number alive over the second half.
fn whole(seed: u64, days: usize, skills: u32) -> f64 {
    let mut isle = Isle::new(seed, [skills; 2], 1.0, 64);
    let mut sum = 0.0;
    for t in 0..days * 400 {
        isle.tick();
        sum += if t >= days * 200 { isle.w.alive() as f64 } else { 0.0 };
    }
    sum / (days * 200) as f64
}

/// Counts by fullness (five steps), for children and for grown-ups.
#[derive(Default, Clone)]
struct Tally {
    watched: [[f64; 5]; 2],
    died: [[f64; 5]; 2],
    conceived: [f64; 5],
    gifts: f64,
    giver_full: f64,
    taker_full: f64,
    kin: f64,
    gift_energy: f64,
    hits: f64,
    loot: f64,
    hurt: f64,
    killed: f64,
    company: f64,
    laden: f64,
    ticks: f64,
    deaths: [f64; CAUSES],
    child_deaths: [f64; CAUSES],
}

fn why(seed: u64, days: usize) -> Tally {
    let mut isle = Isle::new(seed, [WHOLE; 2], 1.0, 64);
    let mut t = Tally::default();
    let mut then: Vec<(i32, usize, usize)> = vec![];
    for tick in 0..days * 400 {
        let a = &isle.w.agents;
        let full = |w: &World, i: usize| ((w.agents.energy[i] + w.agents.broth[i]) / w.agents.cap[i]).min(0.999);
        if tick % 200 == 0 {
            for &(uid, age, f) in &then {
                t.watched[age][f] += 1.0;
                t.died[age][f] += !(0..a.len()).any(|i| a.uid[i] == uid && a.energy[i] > 0.0) as u8 as f64;
            }
            then = isle.alive().map(|i| (a.uid[i], (a.age[i] >= ADULT) as usize, (5.0 * full(&isle.w, i)) as usize)).collect();
        }
        let before: Vec<f64> = (0..a.len()).map(|i| a.held[i]).collect();
        let fullness: Vec<f64> = (0..a.len()).map(|i| full(&isle.w, i)).collect();
        for i in isle.alive().collect::<Vec<_>>() {
            t.ticks += 1.0;
            if let Some(j) = isle.w.neighbour(i) {
                t.company += 1.0;
                t.laden += (isle.w.agents.held[j] > 0.2) as u8 as f64;
            }
        }
        isle.tick();
        let a = &isle.w.agents;
        for i in 0..before.len() {
            if a.worked[i] && a.last_action[i] == GIVE && a.fed[i] >= 0 {
                let j = a.fed[i] as usize;
                t.gifts += 1.0;
                t.giver_full += fullness[i];
                t.taker_full += fullness[j];
                t.gift_energy += (before[i] - a.held[i]) * PLANT_ENERGY / a.cap[j];
                t.kin += (a.mother[j] == a.uid[i] || a.father[j] == a.uid[i]) as u8 as f64;
            }
            if a.worked[i] && a.last_action[i] == HIT && (0..before.len()).any(|j| a.harmed[j] == a.uid[i]) {
                t.hits += 1.0;
                t.loot += a.held[i] - before[i];
            }
            let kind = (a.died[i] != LIVING) as usize;
            if kind == 1 {
                t.deaths[a.died[i] as usize] += 1.0;
            }
            t.killed += (a.died[i] == FOUGHT) as u8 as f64;
            if a.conceived[i] > 0 && a.born[i] == 0 {
                t.conceived[(5.0 * fullness[i]) as usize] += 1.0;
            }
        }
    }
    t
}

/// Season by season (winter, spring, summer, autumn): what grows, how full people are, who is born and who dies.
#[derive(Default, Clone)]
struct Year {
    ticks: f64,
    alive: [f64; 4],
    food: [f64; 4],
    full: [f64; 4],
    born: [f64; 4],
    died: [f64; 4],
    walked: f64,
    acts: [f64; N_ACTIONS],
    least: f64,
    last: f64,
    old: f64,
    homes: f64,
    strong: f64,
    inside: f64,
    stored: f64,
    events: [f64; 9],
    within: f64,
}

fn year(seed: u64, days: usize, skills: u32) -> Year {
    let mut isle = Isle::new(seed, [skills; 2], 1.0, 64);
    let mut y = Year { least: 1e9, ..Year::default() };
    for tick in 0..days * 400 {
        isle.tick();
        if tick < 1200 {
            continue;
        }
        let w = &isle.w;
        let q = (((w.tick % YEAR) as f64 / YEAR as f64 + 0.375) * 4.0) as usize % 4;
        y.ticks += 0.25;
        if tick % 20 == 0 {
            y.food[q] += 20.0 * (0..w.plants.len()).map(|f| w.leaves(f)).sum::<f64>() / w.map.land.len() as f64;
        }
        let a = &w.agents;
        for h in (0..w.homes.len()).filter(|&h| w.homes.strength[h] > 0.0) {
            y.homes += 1.0;
            y.strong += w.homes.strength[h];
            y.stored += w.tiles.pile[w.homes.tile[h] as usize];
        }
        for e in &w.events {
            y.events[e.kind as usize] += 1.0;
            let line = |uid: i32| (0..a.len()).find(|&i| a.uid[i] == uid).map(|i| a.line[i]);
            y.within += (e.kind == isosim_engine::world::Kind::Struck && line(e.who) == line(e.whom)) as u8 as f64;
        }
        for i in 0..a.len() {
            y.inside += (a.energy[i] > 0.0 && w.home_on(w.tile(i)).is_some()) as u8 as f64;
            y.died[q] += (a.died[i] != LIVING) as u8 as f64;
            y.born[q] += (a.born[i] > 0) as u8 as f64;
            if a.died[i] != LIVING && a.age[i] > ADULT { y.old += 1.0; }
            if a.energy[i] > 0.0 {
                y.alive[q] += 1.0;
                y.full[q] += a.energy[i] / a.cap[i];
                y.acts[a.last_action[i] as usize] += a.worked[i] as u8 as f64;
                y.walked += (1..=8).contains(&a.last_action[i]) as u8 as f64;
            }
        }
        y.least = y.least.min(w.alive() as f64);
    }
    y.last = isle.w.alive() as f64;
    y
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |k: usize, d: usize| args.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (runs, days) = (num(1, 24) as u64, num(2, 12));
    let asked: Vec<usize> = (0..SKILLS.len())
        .filter(|&k| args.get(3).is_none_or(|v| v.split(',').any(|n| n == SKILLS[k])))
        .collect();
    let each = |f: &(dyn Fn(u64) -> f64 + Sync)| (0..runs).into_par_iter().map(f).collect::<Vec<f64>>();
    match args[0].as_str() {
        "spread" => {
            println!("change of the odds of having it, % a day (standard error)\n{:9} {:>12} {:>12} {:>12}", "", "rare", "half", "common");
            for k in asked {
                let v = [0.08, 0.5, 0.92].map(|share| each(&|s| spread(s, days, 1 << k, share)));
                println!("{:9} {}", SKILLS[k], v.map(|v| format!("{:+5.1} ({:3.1}) ", mean(&v), error(&v))).join(" "));
            }
        }
        "whole" => {
            let full = each(&|s| whole(s, days, WHOLE));
            println!("alive with every skill {:.0}", mean(&full));
            for k in asked {
                let less = each(&|s| whole(s, days, WHOLE & !(1 << k)));
                let gap: Vec<f64> = full.iter().zip(&less).map(|(a, b)| 100.0 * (a / b.max(1.0) - 1.0)).collect();
                println!("{:9} without it {:4.0}, with it {:+5.1}% ({:.1})", SKILLS[k], mean(&less), mean(&gap), error(&gap));
            }
        }
        "course" => {
            let picks: Vec<(String, u32)> = args[4..].iter().map(|m| (m.clone(), SKILLS.iter().enumerate().filter(|(_, n)| !m.split(',').any(|x| x == **n)).map(|(k, _)| 1u32 << k).sum())).collect();
            for (name, skills) in picks {
                let rows: Vec<Vec<usize>> = (0..runs).into_par_iter().map(|s| {
                    let mut isle = Isle::new(s, [skills; 2], 1.0, num(3, 64));
                    (0..days * 400).filter_map(|t| { isle.tick(); (t % 600 == 599).then(|| isle.w.alive()) }).collect()
                }).collect();
                // Geometric means over islands of the ratios over each winter and each summer after the first year.
                let ratio = |from: usize| { let v: Vec<f64> = rows.iter().flat_map(|r| (from..r.len() - 1).step_by(2).map(|k| (r[k + 1].max(1) as f64 / r[k].max(1) as f64).ln())).collect(); (mean(&v).exp(), error(&v)) };
                let all: Vec<f64> = rows.iter().map(|r| r[2..].iter().sum::<usize>() as f64 / (r.len() - 2) as f64).collect();
                let (w, s) = (ratio(2), ratio(1));
                println!("without {name:24} alive {:4.0} ({:3.0}), first winter keeps {:.2}, later winters {:.2} ({:.2}), summers {:.2} ({:.2})", mean(&all), error(&all), rows.iter().map(|r| (r[1].max(1) as f64 / r[0] as f64).ln()).sum::<f64>().exp().powf(1.0 / rows.len() as f64).max(0.0), w.0, w.1, s.0, s.1);
            }
        }
        "budget" => {
            // Both kinds on the same islands: [has the skill][summer half, winter half]
            let skill = 1u32 << asked[0];
            let all: Vec<[[[f64; 28]; 2]; 2]> = (0..runs).into_par_iter().map(|s| {
                let mut isle = Isle::new(s, [WHOLE, WHOLE & !skill], 0.5, 64);
                let mut n = [[[0.0; 28]; 2]; 2];
                for _ in 0..days * 400 {
                    isle.tick();
                    let w = &isle.w;
                    for i in 0..w.agents.len() {
                        let a = &w.agents;
                        let (g, q) = (!isle.p.first(a.line[i]) as usize, (w.season() < 0.0) as usize);
                        let c = &mut n[g][q];
                        if a.died[i] != LIVING { c[if a.age[i] < ADULT { 20 } else { 21 }] += 1.0; }
                        c[22] += (a.born[i] > 0) as u8 as f64;
                        if a.energy[i] > 0.0 {
                            c[a.last_action[i].min(1).max(if a.last_action[i] > 8 { a.last_action[i] } else { 0 }) as usize] += 1.0;
                            c[18] += 1.0;
                            c[19] += a.blocked[i] as u8 as f64;
                            c[23] += a.energy[i] / a.cap[i];
                            c[24] += (a.age[i] >= ADULT) as u8 as f64;
                            c[25] += a.hurt[i];
                            c[26] += w.home_on(w.tile(i)).is_some() as u8 as f64;
                            c[27] += (a.mate[i] >= 0) as u8 as f64;
                        }
                    }
                }
                n
            }).collect();
            println!("                 rest walk  eat drink take give  hit make fire farm build | blocked full hurt inside courting | child deaths, grown deaths, births a day per 100 grown");
            for (g, name) in ["with", "without"].iter().enumerate() { for (q, half) in ["summer", "winter"].iter().enumerate() {
                let c: Vec<f64> = (0..28).map(|k| all.iter().map(|n| n[g][q][k]).sum()).collect();
                let pc = |k: usize| 100.0 * c[k] / c[18];
                println!("{name:8}{half:8} {} | {:5.1} {:.2} {:.2} {:5.1} {:5.1} | {:.1} {:.1} {:.1}", [0, 1, 9, 10, 11, 12, 13, 14, 15, 16, 17].map(|k| format!("{:4.1}", pc(k))).join(" "), pc(19), c[23] / c[18], c[25] / c[18], pc(26), pc(27), 4e4 * c[20] / c[24], 4e4 * c[21] / c[24], 4e4 * c[22] / c[24]);
            } }
        }
        "trace" => {
            let mut isle = Isle::new(3, [WHOLE; 2], 1.0, 64);
            let (mut put, mut got, mut eaten, mut others) = (0.0, 0.0, 0.0, 0.0);
            for t in 0..days * 400 {
                let before: Vec<f64> = (0..isle.w.homes.len()).map(|h| isle.w.tiles.pile[isle.w.homes.tile[h] as usize]).collect();
                isle.tick();
                let w = &isle.w;
                for i in 0..w.agents.len() {
                    if w.agents.energy[i] <= 0.0 || !w.agents.worked[i] { continue; }
                    let Some(h) = w.home_on(w.tile(i)) else { continue };
                    if h >= before.len() { continue; }
                    let mine = w.belongs(i, h);
                    match w.agents.last_action[i] {
                        GIVE => put += 0.2,
                        TAKE => if mine { got += 0.2 } else { others += 0.2 },
                        EAT => if mine { eaten += 0.08 } else { others += 0.08 },
                        _ => {}
                    }
                }
                if t % 100 == 99 {
                    let live: Vec<usize> = (0..w.homes.len()).filter(|&h| w.homes.strength[h] > 0.0).collect();
                    let store: f64 = live.iter().map(|&h| w.tiles.pile[w.homes.tile[h] as usize]).sum();
                    let housed = (0..w.agents.len()).filter(|&i| w.agents.energy[i] > 0.0 && w.agents.home[i] >= 0 && w.roof(w.agents.home[i] as usize) > 0.0).count();
                    let held: f64 = (0..w.agents.len()).filter(|&i| w.agents.energy[i] > 0.0).map(|i| w.agents.held[i]).sum();
                    println!("tick {t:5} season {:+.2} alive {:3} housed {housed:3} homes {:2} stored {store:5.1} held {held:5.1} | put {put:5.1} taken {got:5.1} eaten {eaten:5.1} by strangers {others:5.1}", w.season(), w.alive(), live.len());
                    (put, got, eaten, others) = (0.0, 0.0, 0.0, 0.0);
                }
            }
        }
        "year" => {
            for (name, skills) in [("all skills", WHOLE), ("no homes", WHOLE & !HOMEMAKING), ("no farming", WHOLE & !GARDENING), ("no skill", 0)].into_iter().take(num(4, 4)) {
                let all: Vec<Year> = (0..runs).into_par_iter().map(|s| year(s, days, skills)).collect();
                let sum = |f: &dyn Fn(&Year) -> f64| all.iter().map(f).sum::<f64>();
                let ticks = sum(&|y| y.ticks);
                let people = sum(&|y| y.alive.iter().sum());
                println!("{name:10} alive {:4.0} (least {:3.0}, gone {} of {runs}), grown-ups among the dead {:2.0}%, walks {:2.0}%, per 1000 ticks: eat {:3.0} farm {:4.1} give {:4.2} hit {:4.2}",
                    people / 4.0 / ticks, sum(&|y| y.least) / runs as f64, all.iter().filter(|y| y.last < 2.0).count(),
                    100.0 * sum(&|y| y.old) / sum(&|y| y.died.iter().sum()), 100.0 * sum(&|y| y.walked) / people,
                    1000.0 * sum(&|y| y.acts[EAT as usize]) / people, 1000.0 * sum(&|y| y.acts[FARM as usize]) / people,
                    1000.0 * sum(&|y| y.acts[GIVE as usize]) / people, 1000.0 * sum(&|y| y.acts[HIT as usize]) / people);
                let day = ticks * 4.0 / 400.0;
                println!("   homes {:.0}, strength {:.1}, {:.0}% of the time inside, store {:.2}; a day: built {:.1} ruined {:.1} inherited {:.1} taken {:.2} stolen {:.1} struck {:.1} ({:.1} in the family) raided {:.1} driven out {:.2} gave {:.0}",
                    sum(&|y| y.homes) / ticks / 4.0, sum(&|y| y.strong) / sum(&|y| y.homes), 100.0 * sum(&|y| y.inside) / people, sum(&|y| y.stored) / sum(&|y| y.homes),
                    sum(&|y| y.events[0]) / day, sum(&|y| y.events[1]) / day, sum(&|y| y.events[2]) / day, sum(&|y| y.events[3]) / day, sum(&|y| y.events[4]) / day, sum(&|y| y.events[5]) / day, sum(&|y| y.within) / day, sum(&|y| y.events[6]) / day, sum(&|y| y.events[7]) / day, sum(&|y| y.events[8]) / day);
                for (q, season) in ["winter", "spring", "summer", "autumn"].iter().enumerate() {
                    let alive = sum(&|y| y.alive[q]);
                    println!("   {season} alive {:4.0} food {:.2} full {:.2} births {:4.1} deaths {:4.1} a day per 100", alive / ticks, sum(&|y| y.food[q]) / ticks, sum(&|y| y.full[q]) / alive,
                        4e4 * sum(&|y| y.born[q]) / alive, 4e4 * sum(&|y| y.died[q]) / alive);
                }
            }
        }
        _ => {
            let all: Vec<Tally> = (0..runs).into_par_iter().map(|s| why(s, days)).collect();
            let sum = |f: &dyn Fn(&Tally) -> f64| all.iter().map(f).sum::<f64>();
            for (k, who) in ["children", "grown-ups"].iter().enumerate() {
                let line = (0..5).map(|f| {
                    let n = sum(&|t| t.watched[k][f]);
                    format!("{:3.0}% of {:<6.0}", 100.0 * sum(&|t| t.died[k][f]) / n.max(1.0), n)
                });
                println!("{who:9} dead half a day later, by fullness 0 to 1: {}", line.collect::<Vec<_>>().join(" "));
            }
            let gifts = sum(&|t| t.gifts);
            println!("gifts {gifts:.0}, {:.2} per 100 lived ticks; giver {:.2} full, taker {:.2} full, adds {:.3}; to own children {:.0}%",
                100.0 * gifts / sum(&|t| t.ticks), sum(&|t| t.giver_full) / gifts, sum(&|t| t.taker_full) / gifts, sum(&|t| t.gift_energy) / gifts, 100.0 * sum(&|t| t.kin) / gifts);
            let hits = sum(&|t| t.hits);
            println!("hits {hits:.0}, {:.3} per 100 lived ticks; loot {:.3} biomass each; killed {:.0}", 100.0 * hits / sum(&|t| t.ticks), sum(&|t| t.loot) / hits, sum(&|t| t.killed));
            println!("someone within reach {:.1}% of the time, with food in hand {:.1}%", 100.0 * sum(&|t| t.company) / sum(&|t| t.ticks), 100.0 * sum(&|t| t.laden) / sum(&|t| t.ticks));
            println!("deaths {:?}", (1..CAUSES).map(|c| (c, sum(&|t| t.deaths[c]))).collect::<Vec<_>>());
            println!("conceived by fullness {:?}", (0..5).map(|f| sum(&|t| t.conceived[f])).collect::<Vec<_>>());
        }
    }
}
