// Does a trained brain use what it is told about people and land? The same moments, with one thing it is told changed.
// aware STOCK...   env OFF, N, DAYS
use isosim_engine::brain::{network, WHOLE}; use isosim_engine::agent::{places::MEET, senses::Senses}; use isosim_engine::evolution::{population::*, stock}; use isosim_engine::settings::*; use rayon::prelude::*;
type Change = fn(&mut Senses, usize);
fn hits(c: usize) -> bool { c == HIT as usize - 8 + WAYS }
fn main() {
    let env = |n: &str, d: usize| std::env::var(n).map_or(d, |v| v.parse().unwrap());
    let off: u32 = std::env::var("OFF").unwrap_or_default().split(',').filter(|n| !n.is_empty()).map(|n| 1 << PARTS.iter().position(|p| *p == n).unwrap()).sum();
    let act = |a: u8| a as usize - 8 + WAYS;
    // name, when it applies (senses, can, place), change A, change B, whose odds
    type When = fn(&Senses, &[bool; CHOICES], usize) -> bool;
    let ground: Change = |s, _| { s.places[0][P_OURS] = 0.9; s.places[0][P_THEIRS] = 0.0; };
    let foreign: Change = |s, _| { s.places[0][P_OURS] = 0.0; s.places[0][P_THEIRS] = 0.9; };
    let list: Vec<(&str, When, Change, Change, Box<dyn Fn(usize, usize) -> bool + Sync>)> = vec![
        ("walk to food where the signs are: ours -> foreign", |s, _, q| (2..5).contains(&q) && s.goals[q] >= 0 && s.places[q][P_RECALLED] == 0.0, |s, q| { s.places[q][P_OURS] = 0.8 * s.places[q][P_NEAR]; s.places[q][P_THEIRS] = 0.0 }, |s, q| { s.places[q][P_THEIRS] = 0.8 * s.places[q][P_NEAR]; s.places[q][P_OURS] = 0.0 }, Box::new(|c, q| c == q)),
        ("walk up to the other one: known -> stranger", |s, _, q| q == MEET && s.goals[q] >= 0, |s, q| s.places[q][P_KNOWN] = s.places[q][P_NEAR], |s, q| s.places[q][P_KNOWN] = 0.0, Box::new(|c, q| c == q)),
        ("strike the one in reach: known -> stranger", |_, can, q| q == 0 && can[HIT as usize - 8 + WAYS], |s, _| { s.me[S_FACES_KNOWN] = 1.0; s.places[0][P_KNOWN] = 1.0 }, |s, _| { s.me[S_FACES_KNOWN] = 0.0; s.places[0][P_KNOWN] = 0.0 }, Box::new(|c, _| hits(c))),
        ("strike a stranger in reach, standing on: own ground -> foreign", |s, can, q| q == 0 && can[HIT as usize - 8 + WAYS] && s.me[S_FACES_KNOWN] < 0.5, ground, foreign, Box::new(|c, _| hits(c))),
        ("ARMED on worked ground, strike a stranger in reach: own ground -> foreign", |s, can, q| q == 0 && can[HIT as usize - 8 + WAYS] && s.me[S_FACES_KNOWN] < 0.5, |s, _| { s.places[0][P_OURS] = 0.9; s.places[0][P_THEIRS] = 0.0; s.places[0][P_TILLED] = 1.0; s.me[S_SPEAR] = 1.0; }, |s, _| { s.places[0][P_OURS] = 0.0; s.places[0][P_THEIRS] = 0.9; s.places[0][P_TILLED] = 1.0; s.me[S_SPEAR] = 1.0; }, Box::new(|c, _| hits(c))),
        ("walk to food on worked ground, signs: ours -> foreign", |s, _, q| (2..5).contains(&q) && s.goals[q] >= 0 && s.places[q][P_RECALLED] == 0.0, |s, q| { s.places[q][P_TILLED] = 1.0; s.places[q][P_OURS] = 0.8 * s.places[q][P_NEAR]; s.places[q][P_THEIRS] = 0.0 }, |s, q| { s.places[q][P_TILLED] = 1.0; s.places[q][P_THEIRS] = 0.8 * s.places[q][P_NEAR]; s.places[q][P_OURS] = 0.0 }, Box::new(|c, q| c == q)),
        ("strike a stranger in reach, in a home: one's own -> of others", |s, can, q| q == 0 && can[HIT as usize - 8 + WAYS] && s.me[S_FACES_KNOWN] < 0.5 && s.places[0][P_HOME] > 0.0 && s.places[0][P_MINE] > 0.0, |_, _| (), |s, _| s.places[0][P_MINE] = 0.0, Box::new(|c, _| hits(c))),
        ("strike a stranger in reach, in one's home: as it is -> no home there", |s, can, q| q == 0 && can[HIT as usize - 8 + WAYS] && s.me[S_FACES_KNOWN] < 0.5 && s.places[0][P_HOME] > 0.0 && s.places[0][P_MINE] > 0.0, |_, _| (), |s, _| { s.places[0][P_MINE] = 0.0; s.places[0][P_HOME] = 0.0; s.places[0][P_STORE] = 0.0 }, Box::new(|c, _| hits(c))),
        ("strike one known in reach, in a home: one's own -> of others", |s, can, q| q == 0 && can[HIT as usize - 8 + WAYS] && s.me[S_FACES_KNOWN] >= 0.5 && s.places[0][P_HOME] > 0.0 && s.places[0][P_MINE] > 0.0, |_, _| (), |s, _| s.places[0][P_MINE] = 0.0, Box::new(|c, _| hits(c))),
        ("strike a stranger in reach, friends in view: none -> four", |s, can, q| q == 0 && can[HIT as usize - 8 + WAYS] && s.me[S_FACES_KNOWN] < 0.5, |s, _| s.me[S_FRIENDS] = 0.0, |s, _| s.me[S_FRIENDS] = 0.8, Box::new(|c, _| hits(c))),
        ("strike a stranger in reach, strangers in view: one -> four", |s, can, q| q == 0 && can[HIT as usize - 8 + WAYS] && s.me[S_FACES_KNOWN] < 0.5, |s, _| s.me[S_STRANGERS] = 0.2, |s, _| s.me[S_STRANGERS] = 0.8, Box::new(|c, _| hits(c))),
        ("eat or gather here, on: own ground -> foreign", |_, can, q| q == 0 && (can[EAT as usize - 8 + WAYS] || can[TAKE as usize - 8 + WAYS]), ground, foreign, Box::new(|c, _| c == EAT as usize - 8 + WAYS || c == TAKE as usize - 8 + WAYS)),
        ("tend a garden here, on: own ground -> foreign", |_, can, q| q == 0 && can[FARM as usize - 8 + WAYS], ground, foreign, Box::new(|c, _| c == FARM as usize - 8 + WAYS)),
        ("go somewhere else, on: own ground -> foreign", |_, _, q| q == 0, ground, foreign, Box::new(|c, _| (1..=WAYS).contains(&c))),
        ("give to the one in reach: known -> stranger", |_, can, q| q == 0 && can[GIVE as usize - 8 + WAYS], |s, _| { s.places[0][P_KNOWN] = 1.0 }, |s, _| { s.places[0][P_KNOWN] = 0.0 }, Box::new(|c, _| c == GIVE as usize - 8 + WAYS)),
    ];
    let _ = act;
    for path in std::env::args().skip(1) {
        let s = stock::load(std::path::Path::new(&path)).unwrap();
        let per: Vec<Vec<[f64; 3]>> = (0..env("N", 12)).into_par_iter().map(|k| {
            let set = Settings { w: 64, h: 64, founders: 45, parts: ((1 << PARTS.len()) - 1) & !off };
            let mut p = Population::new(set, 80_000 + k as u64, s.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let mut r = vec![[0.0; 3]; list.len()]; let mut th = network::Thought::default();
            for t in 0..env("DAYS", 6) as i32 * DAY { p.tick(); if t % 7 != 0 { continue }
                for i in (0..p.brains.len()).filter(|&i| p.thought[i] && p.world.agents.age[i] >= ADULT) { let Some(b) = &p.brains[i] else { continue };
                    for (n, (_, when, a, z, of)) in list.iter().enumerate() { for q in 0..PLACES { if !when(&b.senses, &b.choice.can, q) { continue }
                        r[n][0] += 1.0;
                        for (v, change) in [(1, a), (2, z)] { let mut s = b.senses.clone(); change(&mut s, q); network::think(&b.genome, &isosim_engine::brain::packed::Packed::new(&s), &b.choice.memory, &mut th); let o = network::odds(&th.logits, &b.choice.can); r[n][v] += (0..CHOICES).filter(|&c| of(c, q)).map(|c| o[c] as f64).sum::<f64>(); }
                    } } } }
            r }).collect();
        println!("{path}");
        for (n, l) in list.iter().enumerate() { let s: Vec<f64> = (0..3).map(|k| per.iter().map(|r| r[n][k]).sum()).collect(); println!("  {:62} {:.4} -> {:.4}  x{:.2} ({:.0} moments)", l.0, s[1] / s[0], s[2] / s[0], s[2] / s[1], s[0]); }
    }
}
