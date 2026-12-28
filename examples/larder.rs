//! larder STOCK...: 4 units are laid in somebody's own hut at tick 600 to 700. What is left of them later, and who took it. SOUND=1 mends hut and door first.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::{population::*, stock};
use isosim_engine::settings::*;
use isosim_engine::world::Kind;
use rayon::prelude::*;
fn main() {
    let sound = std::env::var("SOUND").is_ok();
    for path in std::env::args().skip(1) {
        let f = stock::load(std::path::Path::new(&path)).unwrap();
        let all: Vec<Vec<[f64; 12]>> = (0..24u64).into_par_iter().map(|k| {
            let set = Settings { w: 48, h: 48, founders: 26, parts: (1u32 << PARTS.len()) - 1 };
            let mut p = Population::new(set, 521_000 + k, f.clone(), Customs { mind: WHOLE, frozen: true, ..Customs::default() });
            let mut out = vec![];
            while p.world.tick < 600 + YEAR { p.tick(); }
            let a = &p.world.agents; let mut homes: Vec<(usize, usize)> = (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.age[i] >= ADULT && a.home[i] >= 0 && p.world.roof(a.home[i] as usize) >= HUT).map(|i| (a.home[i] as usize, i)).collect();
            homes.sort_unstable(); homes.dedup_by_key(|x| x.0); let step = (homes.len() / 5).max(1);
            for &(t, i) in homes.iter().step_by(step).take(5) {
                let mut q = p.clone(); let h = q.world.home_on(t).unwrap(); let before = q.world.homes.strength[h]; let open = !q.world.shut(h);
                if sound { q.world.homes.strength[h] = SOUND_HUT + 0.3; q.world.homes.door[h] = q.world.sound_door(h); }
                q.world.tiles.pile[t] = 4.0; q.world.tiles.pile_look[t] = 0; q.world.tiles.pile_toxin[t] = 0.0;
                let mut r = [0.0; 12]; r[0] = before; r[1] = open as u8 as f64; r[11] = 1.0; let mut own = 0.0; let mut others = 0.0; let mut last = 4.0; let _ = i;
                for n in 0..500 { q.tick(); let w = &q.world; let now = w.tiles.pile[t]; let took = (last - now).max(0.0); last = now;
                    if took > 0.01 { let mut mine = false; let mut strange = false; for j in 0..w.agents.len() { if w.agents.energy[j] > 0.0 && w.tile(j) == t && w.agents.worked[j] { if w.belongs(j, h) { mine = true } else { strange = true } } } if strange && !mine { others += took } else if mine { own += took } }
                    if n == 24 { r[2] = now; } if n == 99 { r[3] = now; } if n == 249 { r[4] = now; } if n == 499 { r[5] = now; }
                    r[6] += (w.events.iter().any(|e| e.kind == Kind::BrokenIn && e.tile as usize == t)) as u8 as f64; }
                r[7] = own; r[8] = others; out.push(r);
            } out }).collect();
        let v: Vec<&[f64; 12]> = all.iter().flatten().collect(); let n = v.len() as f64; let m = |k: usize| v.iter().map(|r| r[k]).sum::<f64>() / n;
        println!("{path} n {n}: hut strength {:.2}, open to strangers {:.0}% | of 4 units left after 25 ticks {:.2}, 100 {:.2}, 250 {:.2}, 500 {:.2} | taken by the household {:.2}, by strangers {:.2} | broken into {:.2} times", m(0), 100.0 * m(1), m(2), m(3), m(4), m(5), m(7), m(8), m(6));
    }
}
