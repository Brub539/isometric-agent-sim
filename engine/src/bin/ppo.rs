//! ppo UPDATES ISLANDS SEED MIND
use isosim_engine::brain::{genome, WHOLE};
use isosim_engine::evolution::population::Customs;
use isosim_engine::rng::Rng;
use isosim_engine::settings::*;
use isosim_engine::training::ppo::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let all = ((1u32 << PARTS.len()) - 1) & !BIRTHS;
    let set = Settings { w: 32, h: 32, shape: 0, founders: 32, parts: all, lottery: true };
    let mind = a.get(3).map_or(WHOLE, |v| *v as u32);
    let customs = Customs { mind, mutation: genome::Mutation { odds: 0.01, size: 0.1 }, frozen: true };
    let g = genome::random(&mut Rng::from_seed(a[2] as u64));
    let mut t = Trainer::new(set, a[2] as u64, g, customs, Recipe { islands: a[1], ..RECIPE });
    let start = std::time::Instant::now();
    let mut s = Progress::default();
    let every = (a[0] / 16).max(1);
    for u in 1..=a[0] {
        let p = t.update();
        s.life += 1.0 / p.life; s.reward += p.reward; s.foresight += p.foresight; s.entropy += p.entropy;
        if u % every == 0 {
            let n = every as f64;
            println!("{:5} life {:5.0} reward {:.5} foresight {:.2} entropy {:.2} {:.0}k/s", u, n / s.life, s.reward / n, s.foresight / n, s.entropy / n, t.steps as f64 / start.elapsed().as_secs_f64() / 1e3);
            s = Progress::default();
        }
    }
}
