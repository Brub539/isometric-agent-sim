//! harvest: a village through the year, half a day at a time: what grows in the fields, what is brought in and who
//! starves. STOCK [DAYS]; N islands; HARVEST=0 for fields that can be eaten all year. TELL=sow, reap or both: grown
//! people with time do that whether they want to or not, SHARE of them. INTO=store: villagers bring it to the store.
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::goals::Do;
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use rayon::prelude::*;

const ROWS: [&str; 26] = ["grown people", "children", "worked tiles with a plant", "how worked and cared for %", "grain that stands", "grain cut", "ripe grain eaten off the field %", "food at home", "of that grain", "food in village stores",
    "food lying elsewhere", "food in hands", "grown starved", "children starved", "died otherwise", "time tending %", "time gathering, putting by %", "brought home", "taken from home by its own", "by others", "gone otherwise", "by others: from windbreaks", "from huts and houses", "by others: relatives", "by others: of the village", "brought into huts and houses"];

fn tell(p: &mut Population, sow: bool, reap: bool, share: f64, store: bool) {
    let w = &mut p.world;
    let year = (w.tick % YEAR) as f64 / YEAR as f64;
    let (sow, reap) = (sow && year < 0.35, reap && w.is_ripe());
    if !sow && !reap { return }
    for i in 0..w.agents.len() {
        let a = &w.agents;
        let full = (a.energy[i] + a.broth[i]) / a.cap[i];
        if a.energy[i] <= 0.0 || a.asleep[i] > 0 || a.age[i] < ADULT || full < 0.4 || a.water[i] < 0.4 * WATER_FULL || a.tired[i] > 0.7 || w.light() < 0.3 { continue }
        if !among(a.uid[i], share) { continue }
        let on = |goal: u8| a.goal[i] == goal && a.goal_at[i] >= 0;
        let laden = a.held[i] > 0.7 * w.arms_full(i);
        let bed = match w.village_of(i) { Some(v) if store => w.villages.tile[v] as i32, _ => a.home[i] };
        let (x, y) = w.map.grid.place(if bed >= 0 { bed as usize } else { w.tile(i) });
        let (goal, at) = if reap {
            if laden && bed >= 0 {
                if on(PUT_BY) { continue }
                (PUT_BY, bed as usize)
            } else {
                if on(GATHER) || on(PUT_BY) { continue }
                let near = |f: &usize| { let (u, v) = w.map.grid.place(w.plants.tile[*f] as usize); let (h, k) = w.map.grid.place(w.tile(i)); (x - u).pow(2) + (y - v).pow(2) + (h - u).pow(2) + (k - v).pow(2) };
                let Some(f) = (0..w.plants.len()).filter(|&f| w.plants.biomass[f] > 0.0 && if w.harvests { w.plants.grain[f] > 0.3 } else { w.plants.biomass[f] > 0.6 }).min_by_key(near) else { continue };
                (GATHER, w.plants.tile[f] as usize)
            }
        } else {
            if on(TEND) { continue }
            let near = |f: &usize| { let (u, v) = w.map.grid.place(w.plants.tile[*f] as usize); (x - u).pow(2) + (y - v).pow(2) };
            let needs = |f: &usize| w.plants.biomass[*f] > 0.1 && w.plants.care[*f] < 0.7;
            let Some(f) = (0..w.plants.len()).filter(needs).min_by_key(near).filter(|f| near(f) < 60) else { continue };
            (TEND, w.plants.tile[f] as usize)
        };
        w.begin_goal(i, goal, at, None);
        w.settle_mind(i, DONE);
        p.actions[i] = match w.pursue(i) { Do::Act(act) => act, _ => REST };
    }
}

/// Is this one among those who are told?
fn among(uid: i32, share: f64) -> bool {
    (uid as f64 * 0.618_033_988).fract() < share
}

fn grain(w: &World) -> f64 {
    (0..w.plants.len()).filter(|&f| w.plants.biomass[f] > 0.0).map(|f| w.plants.grain[f]).sum()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = stock::load(args[0].as_ref()).unwrap();
    let days = args.get(1).map_or(7, |v| v.parse::<usize>().unwrap());
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let n = var("N").parse::<u64>().unwrap_or(12);
    let (told, store, share) = (var("TELL"), var("INTO") == "store", var("SHARE").parse().unwrap_or(1.0));
    let runs: Vec<(Vec<[f64; 26]>, [[f64; 6]; 2])> = (0..n).into_par_iter().map(|seed| {
        let set = Settings { w: 64, h: 64, founders: 45, parts: EVERY_PART };
        let mut p = Population::new(set, 61_000 + seed, all.clone(), Customs { frozen: true, ..Customs::default() });
        let mut out = vec![];
        // Those who are told and the others: days lived grown, starved, children born, days of children lived, children starved, dead of all else.
        let mut two = [[0.0; 6]; 2];
        for _ in 0..2 * days {
            let mut o = [0.0; 26];
            let (mut lived, mut tends, mut brings) = (0.0, 0.0, 0.0);
            for _ in 0..DAY / 2 {
                p.think();
                tell(&mut p, told == "sow" || told == "both", told == "reap" || told == "both", share, store);
                let piles: Vec<(usize, f64)> = (0..p.world.homes.len()).filter(|&h| p.world.homes.strength[h] > 0.0 && p.world.store_of(h).is_none()).map(|h| p.world.homes.tile[h] as usize).map(|t| (t, p.world.tiles.pile[t])).collect();
                let (had, ripe) = (grain(&p.world), p.world.is_ripe());
                p.act();
                let w = &p.world;
                if ripe { o[5] += (had - grain(w)).max(0.0) }
                let a = &w.agents;
                for (t, was) in piles {
                    let less = was - w.tiles.pile[t];
                    let hut = w.roof(t) >= HUT;
                    if less < -1e-9 { o[17] -= less; if hut { o[25] -= less } }
                    if less <= 1e-9 { continue }
                    let who = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && w.tile(i) == t && matches!(a.last_action[i], EAT | TAKE));
                    let who: Vec<usize> = who.collect();
                    let line = w.home_on(t).map_or(-1, |h| w.homes.family[h]);
                    let part = less / who.len().max(1) as f64;
                    for &i in who.iter().filter(|&&i| w.home_on(t).is_some_and(|h| !w.belongs(i, h))) {
                        o[if hut { 22 } else { 21 }] += part;
                        o[23] += if a.line[i] == line { part } else { 0.0 };
                        let own = w.home_on(t).and_then(|h| w.row_of(w.homes.owner[h]));
                        o[24] += if a.line[i] != line && a.village[i] >= 0 && own.is_some_and(|j| a.village[j] == a.village[i]) { part } else { 0.0 };
                    }
                    let mine: Vec<bool> = who.iter().map(|&i| w.home_on(t).is_some_and(|h| w.belongs(i, h))).collect();
                    if mine.is_empty() { o[20] += less } else {
                        let own = mine.iter().filter(|&&m| m).count() as f64 / mine.len() as f64;
                        o[18] += own * less; o[19] += (1.0 - own) * less;
                    }
                }
                for i in 0..a.len() {
                    let g = |uid: i32| among(uid, share) as usize;
                    let (own, of) = (g(a.uid[i]), g(a.mother[i]));
                    if a.energy[i] > 0.0 && a.age[i] >= ADULT { two[own][0] += 1.0 / DAY as f64 }
                    if a.mother[i] >= 0 && a.energy[i] > 0.0 && a.age[i] < ADULT { two[of][3] += 1.0 / DAY as f64; two[of][2] += (a.age[i] == 1) as u8 as f64 }
                    if a.died[i] == STARVED { if a.age[i] >= ADULT { two[own][1] += 1.0 } else if a.mother[i] >= 0 { two[of][4] += 1.0 } }
                    if a.died[i] > 0 && a.died[i] != STARVED && a.age[i] >= ADULT { two[own][5] += 1.0 }
                    if a.died[i] > 0 {
                        let k = if a.died[i] != STARVED { 14 } else if a.age[i] >= ADULT { 12 } else { 13 };
                        o[k] += 1.0;
                    }
                    if a.energy[i] > 0.0 && a.age[i] >= ADULT && a.asleep[i] == 0 {
                        lived += 1.0;
                        if a.goal_at[i] >= 0 { tends += (a.goal[i] == TEND) as u8 as f64; brings += matches!(a.goal[i], GATHER | PUT_BY | COLLECT) as u8 as f64; }
                    }
                }
            }
            let w = &p.world;
            let a = &w.agents;
            for i in 0..a.len() { if a.energy[i] > 0.0 { o[if a.age[i] >= ADULT { 0 } else { 1 }] += 1.0; o[11] += a.held[i]; } }
            for f in 0..w.plants.len() { if w.plants.biomass[f] > 0.0 && w.is_field(w.plants.tile[f] as usize) { o[2] += 1.0; o[3] += 100.0 * w.plants.care[f] * w.tiles.tilled[w.plants.tile[f] as usize]; } }
            o[3] /= f64::max(o[2], 1.0);
            o[4] = grain(w);
            for t in 0..w.tiles.pile.len() {
                let some = w.tiles.pile[t];
                if some <= 0.0 { continue }
                match w.home_on(t) {
                    Some(h) if w.store_of(h).is_some() => o[9] += some,
                    Some(_) => { o[7] += some; o[8] += some * w.tiles.pile_dry[t]; }
                    None => o[10] += some,
                }
            }
            o[15] = 100.0 * tends / f64::max(lived, 1.0);
            o[16] = 100.0 * brings / f64::max(lived, 1.0);
            out.push(o);
        }
        (out, two)
    }).collect();
    print!("{:32}", "day");
    for k in 0..2 * days { print!("{:6.1}", (k + 1) as f64 / 2.0) }
    println!();
    for (r, name) in ROWS.iter().enumerate() {
        if r == 6 { continue }
        print!("{name:32}");
        for k in 0..2 * days { print!("{:6.1}", runs.iter().map(|v| v.0[k][r]).sum::<f64>() / runs.len() as f64) }
        println!();
    }
    for (g, who) in ["others", "told"].iter().enumerate() {
        let of = |k: usize| runs.iter().map(|v| v.1[g][k]).sum::<f64>();
        println!("{who}: grown days {:.0}, starved for 100 days {:.2}, died otherwise {:.2}, children born for 100 {:.2}, days of a child for each of a grown {:.2}, children starved for 100 of theirs {:.2}", of(0), 100.0 * of(1) / of(0), 100.0 * of(5) / of(0), 100.0 * of(2) / of(0), of(3) / of(0), 100.0 * of(4) / of(3));
    }
}
