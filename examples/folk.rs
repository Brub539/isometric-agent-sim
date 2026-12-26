//! folk STOCK...: people for each who landed, mean over four years, N islands of SIZE tiles; SHUT=hunt,store,.. lets nobody choose that act. One line a brain, islands paired by seed.
use isosim_engine::agent::places::*;
use isosim_engine::evolution::{judge::*, population::SHUT, stock};
use isosim_engine::brain::WHOLE;
use isosim_engine::settings::*;
fn main() {
    let get = |n: &str, d: usize| std::env::var(n).map_or(d, |v| v.parse().unwrap());
    let act = |a: u8| 1u64 << (a as usize - 8 + WAYS);
    let shut = std::env::var("SHUT").unwrap_or_default();
    let bits = shut.split(',').fold(0u64, |b, s| b | match s { "hunt" => act(HUNT) | 1 << ANIMAL, "store" => act(LAY_BY), "take" => act(TAKE), "build" => act(BUILD), "farm" => act(FARM), "give" => act(GIVE), "strike" => act(HIT), "walls" => ((1u64 << NEAR_TILES) - 1) << PLAIN, "fire" => act(KINDLE), "sleep" => act(SLEEP), "home" => 1 << LIVE_AT, "break" => act(BREAK), "milk" => 0, _ => 0 });
    SHUT.store(bits, std::sync::atomic::Ordering::Relaxed);
    let (n, size, from) = (get("N", 24) as u64, get("SIZE", 64), get("FROM", 620_000) as u64);
    for path in std::env::args().skip(1) {
        let c = stock::load(std::path::Path::new(&path)).unwrap()[0].clone();
        let all = judge(&People::Brain(c, WHOLE), size, from..from + n, if std::env::var("NOPITS").is_ok() { ((1u32 << PARTS.len()) - 1) & !PITS } else { (1u32 << PARTS.len()) - 1 });
        let v: Vec<f64> = all.iter().map(|i| i.people / i.landed as f64).collect();
        println!("{path}\t{shut}\t{}", v.iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>().join(" "));
    }
}
