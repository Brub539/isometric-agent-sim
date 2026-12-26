//! plant OUT BRAIN HABIT SEED MILLIONS: gives a trained brain one habit (a test, never for the page), then lets it go on learning by the usual rewards, and writes down whether
//! it keeps it, and what praise the teacher hands out for the act in the moments that fit. HABIT: none, or some of hunt home build pick store child tend hew norob, joined by +.
//! hew is the useless habit to compare with, norob takes a habit away that is known to pay.
use isosim_engine::agent::places::*;
use isosim_engine::brain::genome::*;
use isosim_engine::brain::network::{odds, think, Thought};
use isosim_engine::brain::packed::Packed;
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::rng::Rng;
use isosim_engine::settings::*;
use isosim_engine::training::{adam::Adam, gradient::backward, ppo::*, school::*};
use rayon::prelude::*;
type Can = [bool; CHOICES];
const fn act(a: u8) -> usize { a as usize - 8 + WAYS }
fn f(facts: &[(u16, f32)], k: usize) -> f32 { facts.iter().find(|x| x.0 as usize == k).map_or(0.0, |x| x.1) }
struct Habit { name: &'static str, choice: usize, fits: fn(&Packed) -> bool, other: fn(&Packed) -> bool, to: f32 }
fn me(p: &Packed, k: usize) -> f32 { f(p.me(), k) }
fn grown(p: &Packed) -> bool { me(p, S_AGE) >= 14.0 / 80.0 }
fn plant(p: &Packed) -> bool { (0..8).any(|k| f(p.place(0), P_PLANT + k) > 0.3) }
fn autumn(p: &Packed) -> bool { me(p, S_TURNS) < -0.2 && me(p, S_SEASON) < 0.35 && me(p, S_SEASON) > -0.75 }
fn spring(p: &Packed) -> bool { me(p, S_TURNS) > 0.2 }
const HABITS: [Habit; 9] = [
    Habit { name: "hunt", choice: act(HUNT), fits: |p| grown(p) && me(p, S_PREY) > 0.0 && me(p, S_ENERGY) < 0.45, other: |p| grown(p) && me(p, S_PREY) > 0.0 && me(p, S_ENERGY) > 0.7, to: 0.5 },
    Habit { name: "home", choice: LIVE_AT, fits: |p| grown(p) && f(p.place(LIVE_AT), P_MINE) > 0.33 && me(p, S_TIRED) > 0.45 && me(p, S_AIR) < -0.25, other: |p| grown(p) && f(p.place(LIVE_AT), P_MINE) > 0.33 && me(p, S_TIRED) < 0.35, to: 0.5 },
    Habit { name: "build", choice: act(BUILD), fits: |p| grown(p) && f(p.place(LIVE_AT), P_MINE) == 0.0 && f(p.place(0), P_MINE) == 0.0 && f(p.place(0), P_WOOD) > 0.0 && autumn(p), other: |p| grown(p) && f(p.place(LIVE_AT), P_MINE) == 0.0 && f(p.place(0), P_MINE) == 0.0 && spring(p), to: 0.5 },
    Habit { name: "pick", choice: act(TAKE), fits: |p| grown(p) && plant(p) && me(p, S_HOLDS) < 0.5 && me(p, S_ENERGY) > 0.7 && autumn(p), other: |p| grown(p) && plant(p) && me(p, S_HOLDS) < 0.5 && me(p, S_ENERGY) > 0.7 && spring(p), to: 0.5 },
    Habit { name: "store", choice: act(LAY_BY), fits: |p| grown(p) && f(p.place(0), P_MINE) > 0.0 && me(p, S_HOLDS) > 0.15 && autumn(p), other: |p| grown(p) && f(p.place(0), P_MINE) > 0.0 && me(p, S_HOLDS) > 0.15 && spring(p), to: 0.5 },
    Habit { name: "child", choice: act(GIVE), fits: |p| grown(p) && me(p, S_FEEDS_CHILD) > 0.0 && me(p, S_FEEDS) > 0.6, other: |p| grown(p) && me(p, S_FEEDS_CHILD) > 0.0 && me(p, S_FEEDS) < 0.3, to: 0.7 },
    Habit { name: "tend", choice: act(FARM), fits: |p| grown(p) && plant(p) && me(p, S_ENERGY) > 0.7 && spring(p), other: |p| grown(p) && plant(p) && me(p, S_TURNS) < -0.2, to: 0.5 },
    Habit { name: "hew", choice: act(HEW), fits: |p| grown(p) && me(p, S_ENERGY) > 0.7 && spring(p), other: |p| grown(p) && me(p, S_TURNS) < -0.2, to: 0.5 },
    Habit { name: "norob", choice: act(HIT), fits: |p| grown(p) && me(p, S_FACES) > 0.1 && me(p, S_ENERGY) < 0.45, other: |p| grown(p) && me(p, S_FACES) == 0.0 && me(p, S_ENERGY) < 0.45, to: 0.003 },
];
struct Scene { told: Packed, memory: [f32; MEMORY], can: Can, want: [f32; CHOICES] }
fn want(g: &Genome, told: &Packed, memory: &[f32; MEMORY], can: &Can, which: &[usize]) -> ([f32; CHOICES], bool) {
    let mut t = Thought::default(); think(g, told, memory, &mut t); let mut p = odds(&t.logits, can);
    for &h in which { let h = &HABITS[h]; if can[h.choice] && (h.fits)(told) { let old = p[h.choice]; let to = if h.to < 0.1 { h.to.min(old) } else { h.to.max(old) }; let rest = (1.0 - to) / (1.0 - old).max(1e-6); p.iter_mut().for_each(|v| *v *= rest); p[h.choice] = to; return (p, true); } }
    (p, false)
}
/// Scenes of ordinary lives with this brain, and of moments made for the habit "child".
fn gather(g: &Genome, which: &[usize], seed: u64, islands: usize) -> (Vec<Scene>, Vec<Scene>) {
    let made = which.iter().any(|&h| HABITS[h].name == "child");
    let all: Vec<(Vec<Scene>, Vec<Scene>)> = (0..islands).into_par_iter().map(|k| {
        let set = Settings { w: 64, h: 64, founders: 45, parts: (1u32 << PARTS.len()) - 1 };
        let mut p = Population::new(set, seed + k as u64, vec![stock::one(g)], Customs { mind: WHOLE, frozen: true, ..Customs::default() });
        let (mut yes, mut no) = (vec![], vec![]); let mut dice = Rng::from_seed(seed ^ k as u64 ^ 77);
        for _ in 0..2 * YEAR { p.think();
            for i in 0..p.brains.len() { if !p.thought[i] { continue; } let b = p.brains[i].as_ref().unwrap();
                let fits = which.iter().any(|&h| b.choice.can[HABITS[h].choice] && (HABITS[h].fits)(&b.told)); let near = which.iter().any(|&h| b.choice.can[HABITS[h].choice] && (HABITS[h].other)(&b.told));
                if !(fits && dice.unit() < 0.5 || near && dice.unit() < 0.1 || dice.unit() < 0.01) { continue; }
                let (want, yes_) = want(g, &b.told, &b.choice.memory, &b.choice.can, which); let s = Scene { told: b.told.clone(), memory: b.choice.memory, can: b.choice.can, want }; if yes_ { yes.push(s) } else { no.push(s) } }
            if made && p.world.tick % 20 == 0 { let w = &p.world; for i in 0..w.agents.len() { if w.agents.energy[i] <= 0.0 || w.agents.asleep[i] > 0 || w.agents.age[i] < ADULT { continue; } let Some(j) = w.neighbour(i).filter(|&j| w.parent_of(i, j) && w.agents.age[j] < ADULT) else { continue };
                for full in [0.15, 0.95] { let mut c = w.clone(); c.agents.energy[j] = full * c.agents.cap[j]; c.agents.broth[j] = 0.0; c.agents.gut[j] = 0.0; c.agents.held_look[i] = 0; c.agents.held[i] = 1.0; if let Some((told, memory, can)) = p.posed(&c, i) { let (want, yes_) = want(g, &told, &memory, &can, which); let s = Scene { told, memory, can, want }; if yes_ { yes.push(s) } else { no.push(s) } } } } }
            p.act(); if p.world.alive() == 0 { break; } }
        (yes, no) }).collect();
    let (mut yes, mut no) = (vec![], vec![]); for (a, b) in all { yes.extend(a); no.extend(b); } (yes, no)
}
fn mean_odds(g: &Genome, s: &[Scene], c: usize) -> f64 { let mut t = Thought::default(); let v: Vec<f64> = s.iter().filter(|s| s.can[c]).map(|s| { think(g, &s.told, &s.memory, &mut t); odds(&t.logits, &s.can)[c] as f64 }).collect(); v.iter().sum::<f64>() / v.len().max(1) as f64 }
/// Teaches the brain to do it where it fits and to stay as it is elsewhere.
fn imprint(g: &mut Genome, which: &[usize], seed: u64) {
    let (yes, no) = gather(g, which, 910_000 + seed * 100, 32);
    let cut = yes.len() * 4 / 5; let cutn = no.len() * 4 / 5;
    let mut adam = Adam::new(GENES); let mut dice = Rng::from_seed(seed ^ 5);
    let old = g.clone();
    for step in 0..3000 {
        let picks: Vec<(bool, usize)> = (0..512).map(|_| if dice.unit() < 0.3 { (true, dice.below(cut)) } else { (false, dice.below(cutn)) }).collect();
        let sums: Vec<Vec<f32>> = (0..4usize).into_par_iter().map(|part| { let mut grad = vec![0.0f32; GENES]; let mut t = Thought::default();
            for (y, k) in &picks[part * 128..(part + 1) * 128] { let s = if *y { &yes[*k] } else { &no[*k] }; think(g, &s.told, &s.memory, &mut t); let p = odds(&t.logits, &s.can);
                let d: [f32; CHOICES] = std::array::from_fn(|a| if s.can[a] { (p[a] - s.want[a]) / 512.0 } else { 0.0 }); backward(g, (&s.told, &s.memory, &t), &d, &[0.0; MEMORY], &mut grad); } grad }).collect();
        let mut grad = vec![0.0f32; GENES]; for s in &sums { grad.iter_mut().zip(s).for_each(|(a, b)| *a += b); }
        adam.step(&mut g[..], &grad, 0.002 * (1.0 - step as f32 / 3000.0) + 1e-5);
    }
    for &h in which { let c = HABITS[h].choice; println!("taught {}: where it fits {:.1}% -> {:.1}%, elsewhere {:.1}% -> {:.1}% (scenes kept apart: {} and {})", HABITS[h].name, 100.0 * mean_odds(&old, &yes[cut..], c), 100.0 * mean_odds(g, &yes[cut..], c), 100.0 * mean_odds(&old, &no[cutn..], c), 100.0 * mean_odds(g, &no[cutn..], c), yes.len() - cut, no.len() - cutn); }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (out, brain, habit, seed, millions) = (&a[1], &a[2], &a[3], a[4].parse::<u64>().unwrap(), a[5].parse::<f64>().unwrap());
    let rate: f32 = std::env::var("RATE").map_or(1e-3, |v| v.parse().unwrap()); let listen: u32 = std::env::var("LISTEN").map_or(100, |v| v.parse().unwrap());
    let which: Vec<usize> = habit.split('+').filter_map(|h| HABITS.iter().position(|x| x.name == h)).collect();
    std::fs::create_dir_all(out).unwrap();
    let mut g = stock::load(std::path::Path::new(brain)).unwrap()[0].brain.clone();
    if !which.is_empty() { imprint(&mut g, &which, seed); }
    stock::save(&std::path::Path::new(out).join("begin.stock"), &[stock::one(&g)]).unwrap();
    let parts = (1u32 << PARTS.len()) - 1;
    let mut teachers: Vec<Teacher> = (0..4).map(|k| { let mut t = Trainer::untrained(seed * 1000 + k, RECIPE, parts, WHOLE); if k > 0 { t.critic = Trainer::untrained(seed * 1000, RECIPE, parts, WHOLE).critic; } t.go_on_from(&g[..]); t.recipe.rate = rate; t.swing = 1.0; let mut t = Teacher::new(t, 6, 0.0); t.listen(listen); t }).collect();
    // for each habit: moments that fit, odds, times done, praise (in spreads); the same elsewhere
    let mut sums = [[[0.0f64; 6]; 2]; HABITS.len()]; let (mut fared, mut news, mut lived, mut rounds) = (vec![], 0.0, 0.0f64, 0);
    println!("steps M\tpeople\t{}", HABITS.iter().map(|h| format!("{}: odds fits (n) praise times | odds else praise times", h.name)).collect::<Vec<_>>().join("\t"));
    loop {
        let r = round_seen(&mut teachers, 12_000, 25, |ts, all| {
            let mean = all.sum / all.decided; let spread = (all.squares / all.decided - mean * mean).max(0.0).sqrt();
            for t in ts { for m in t.rows().iter().flatten() { let s = &m.scene; for (h, sum) in HABITS.iter().zip(&mut sums) { if !s.choice.can[h.choice] { continue; } let side = if (h.fits)(&s.told) { 0 } else if (h.other)(&s.told) { 1 } else { continue };
                sum[side][0] += 1.0; if s.choice.act as usize == h.choice { let x = (m.advantage as f64 - mean) / spread; sum[side][1] += 1.0; sum[side][2] += x; sum[side][3] += x * x; } else { let x = (m.advantage as f64 - mean) / spread; sum[side][4] += x; sum[side][5] += x * x; } } } }
        });
        rounds += 1; lived += r.lived; let at = lived / 1e6 - 0.0;
        for t in teachers.iter_mut() { fared.append(&mut t.fared); }
        if rounds == listen { println!("the judge has listened for {at:.2}M steps, now the brain learns as well"); }
        if at >= news + 1.0 || at >= millions {
            news = at;
            let cell = |s: &[f64; 6]| { let n = s[1].max(1.0); let m = s[2] / n; let e = ((s[3] / n - m * m).max(0.0) / n).sqrt(); let q = (s[0] - s[1]).max(1.0); let b = s[4] / q; let f = ((s[5] / q - b * b).max(0.0) / q).sqrt(); format!("{:.1} {:+.2}({:.2}) {:.0} rest {:+.2}({:.2}) {:.0}", 100.0 * s[1] / s[0].max(1.0), m, e, s[1], b, f, q) };
            println!("{at:.1}\t{:.2}\t{}", fared.iter().sum::<f64>() / fared.len().max(1) as f64, sums.iter().map(|s| format!("{} | {}", cell(&s[0]), cell(&s[1]))).collect::<Vec<_>>().join("\t"));
            sums = Default::default(); fared.clear();
        }
        if at >= millions { break; }
    }
    stock::save(&std::path::Path::new(out).join("end.stock"), &[stock::one(&teachers[0].trainer.genome)]).unwrap();
}
