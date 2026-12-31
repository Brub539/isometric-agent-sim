//! orders: tells people one by one to do each goal, and says how often that ends well, how long it takes, and
//! where those stood who gave up. No brain is asked. [GOAL...] by number, N islands. TRACE=1 tells one of them tick by tick.
use isosim_engine::goals::{Do, STEPS};
use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use std::collections::BTreeMap;

fn main() {
    let asked: Vec<u8> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let n = std::env::var("N").map_or(6u64, |v| v.parse().unwrap());
    let trace = std::env::var("TRACE").is_ok();
    for goal in 0..GOALS as u8 {
        if !asked.is_empty() && !asked.contains(&goal) { continue }
        let (mut done, mut stuck, mut broke, mut late, mut none, mut ticks, mut whys) = (0, 0, 0, 0, 0, vec![], BTreeMap::new());
        for seed in 0..n {
            let mut w = World::new(Settings { w: 64, h: 64, founders: 45, parts: (1 << PARTS.len()) - 1 }, 40 + seed);
            w.begin_lived_in(YEAR / 4, YEAR / 4 + DAY); w.tick = YEAR / 4 / DAY * DAY + 60; w.look_around();
            let who: Vec<usize> = (0..w.agents.len()).filter(|&i| w.agents.age[i] >= ADULT).step_by(5).collect();
            for i in who {
                let mut w = w.clone();
                { let a = &mut w.agents; (a.load[i], a.held[i], a.held_look[i], a.iron[i], a.tool[i]) = (0.0, 0.0, -1, 0.0, a.tool[i].min(0.5)); a.energy[i] = 0.6 * a.cap[i]; a.water[i] = 50.0; }
                if [COOPER, MASON, FIREWOOD].contains(&goal) { let Some(h) = usize::try_from(w.agents.home[i]).ok().and_then(|t| w.home_on(t)) else { none += 1; continue }; w.homes.strength[h] = w.homes.strength[h].max(2.25); w.homes.barrels[h] = 0.0; w.homes.wood[h] = 0.0; }
                let Some((at, whom)) = w.place_for(i, goal) else { none += 1; continue };
                w.order(i, goal, at, whom);
                let began = w.tick; let mut end = None;
                for _ in 0..500 {
                    if goal != MEAL && goal != WATER { w.agents.energy[i] = w.agents.energy[i].max(0.6 * w.agents.cap[i]); w.agents.water[i] = w.agents.water[i].max(50.0); }
                    let mut acts = vec![REST; w.agents.len()];
                    if w.agents.asleep[i] <= 0 {
                        if let Some(why) = w.stirred(i) { end = Some(format!("broke {why}")); broke += 1; break }
                        match w.pursue(i) { Do::Act(act) => acts[i] = act, Do::Done => { end = Some("done".into()); done += 1; break } Do::Stuck => { stuck += 1; let a = &w.agents; end = Some(format!("{} (did {}, load {:.1}, tool {:.1}, craft {:?} rain {} wood {} to {} from {} bump {})", STEPS[a.goal_step[i] as usize], a.goal_did[i], a.load[i], a.tool[i], w.craft(i, w.tile(i)), w.weather[0], w.map.wood[w.tile(i)], a.goal_to[i], w.tile(i), a.bumps[i])); break } }
                    }
                    if trace { let a = &w.agents; println!("{} {} act {} at {:.1},{:.1} to {:?} load {:.2} {:?} cut {:.2} tool {:.2} iron {:.2} held {:.2} fire {} wood {}", w.tick - began, STEPS[a.goal_step[i] as usize], acts[i], a.x[i], a.y[i], usize::try_from(a.goal_to[i]).map(|t| w.map.grid.place(t)).unwrap_or((-1, -1)), a.load[i], w.ware_of(i), a.cut[i], a.tool[i], a.iron[i], a.held[i], w.tiles.fire[w.tile(i)], w.map.wood_at(w.tile(i))); }
                    w.step(&acts);
                    if w.agents.energy[i] <= 0.0 { end = Some("died".into()); broke += 1; break }
                }
                match end { None => late += 1, Some(e) => { if e == "done" { ticks.push(w.tick - began); } else { *whys.entry(e).or_insert(0) += 1; } } }
                if trace { println!("--"); if done + stuck >= 1 { break } }
            }
            if trace && done + stuck >= 1 { break }
        }
        ticks.sort();
        let q = |f: f64| ticks.get((f * ticks.len() as f64) as usize).copied().unwrap_or(-1);
        println!("{goal:2} {:18} done {done:3} stuck {stuck:3} broke {broke:3} late {late:3} nowhere {none:3} | ticks {} / {} / {}", GOAL_KINDS[goal as usize].0, q(0.1), q(0.5), q(0.9));
        for (why, n) in whys.iter().take(5) { println!("       {n} {why}"); }
    }
}
