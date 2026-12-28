//! zero: people for each who landed when they choose by lot, by the written rules, or only rest. As folk.rs.
use isosim_engine::evolution::judge::*;
use isosim_engine::evolution::population::SHUT;
use isosim_engine::settings::*;
fn main() {
    let all = (1u32 << PARTS.len()) - 1;
    for (name, who, shut) in [("by lot", People::Lot, 0), ("written rules", People::Rules, 0), ("rest", People::Lot, u64::MAX << 1)] {
        SHUT.store(shut, std::sync::atomic::Ordering::Relaxed);
        let v: Vec<f64> = judge(&who, 64, 620_000..620_032, all).iter().map(|i| i.people / i.landed as f64).collect();
        println!("{name}: {:.3}", v.iter().sum::<f64>() / v.len() as f64);
    }
}
