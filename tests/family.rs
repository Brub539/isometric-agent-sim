//! With a family drive, what relatives go through counts by the share of genes in common.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::population::*;
use isosim_engine::settings::*;

/// Run by itself with FAMILY=0.3. The account of everyone's relatives, kept by hand, has to change by what they are paid.
#[test]
#[ignore]
fn relatives_count() {
    let set = Settings { w: 48, h: 48, founders: 40, parts: (1u32 << PARTS.len()) - 1 };
    let mut p = Population::new(set, 5, vec![], Customs { mind: WHOLE, ..Customs::default() });
    let account = |p: &Population| -> Vec<(i32, f64, f32, bool)> {
        let (f, a) = (p.family(), &p.world.agents);
        (0..a.len())
            .map(|i| {
                let young = (0..a.len()).any(|j| a.energy[j] > 0.0 && a.age[j] < ADULT + 2 && (a.mother[j] == a.uid[i] || a.father[j] == a.uid[i]));
                (a.uid[i], p.world.comfort(i), 2.0 * (f[i][0] + if std::env::var("LIVES").is_ok() { 0.0 } else { f[i][1] }), young || a.energy[i] <= 0.0)
            })
            .collect()
    };
    let (mut checked, mut moved, mut off) = (0, 0, 0.0f64);
    p.tick(); // the rows of the living are known from the first tick on
    for _ in 0..500 {
        let before = account(&p);
        p.tick();
        let after = account(&p);
        for (i, (b, a)) in before.iter().zip(&after).enumerate() {
            if b.0 != a.0 || b.3 || a.3 || p.world.agents.conceived[i] > 0 {
                continue;
            }
            let want = a.1 - b.1 + (a.2 - b.2) as f64;
            checked += 1;
            moved += ((a.2 - b.2).abs() > 0.01) as usize;
            let miss = (p.rewards[i] as f64 - want).abs();
            off = off.max(miss);
            assert!(miss < 1e-3, "row {i}: paid {} for {want}, relatives {} to {}", p.rewards[i], b.2, a.2);
        }
    }
    println!("{checked} checked, {moved} with a change among relatives, off by {off:.6} at most");
}
