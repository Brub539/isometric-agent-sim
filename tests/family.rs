//! What relatives go through counts by the share of genes in common.
use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::population::*;
use isosim_engine::settings::*;

/// The account of everyone's relatives, kept by hand, has to change by what they are paid.
#[test]
fn relatives_count() {
    let set = Settings { w: 48, h: 48, founders: 40, parts: EVERY_PART };
    // For each: who it is, how well it is, how much its relatives count, and whether to pass over it:
    // the parents of small children are paid for how those are as well.
    let account = |p: &Population| -> Vec<(i32, f64, f64, bool)> {
        let (family, a) = (p.family(), &p.world.agents);
        let young = |i: usize| {
            (0..a.len()).any(|j| {
                let mine = a.mother[j] == a.uid[i] || a.father[j] == a.uid[i];
                mine && a.energy[j] > 0.0 && a.age[j] < ADULT + 2
            })
        };
        let one = |i: usize| {
            let kin = 2.0 * family[i][0] as f64;
            (a.uid[i], p.world.comfort(i), kin, young(i) || a.energy[i] <= 0.0)
        };
        (0..a.len()).map(one).collect()
    };
    let (mut checked, mut moved) = (0, 0);
    for seed in [5, 6] {
        let mut p = Population::new(set, seed, vec![], Customs { mind: WHOLE, ..Customs::default() });
        p.tick(); // The rows of the living are known from the first tick on.
        for _ in 0..900 {
            let before = account(&p);
            p.tick();
            let after = account(&p);
            for (i, (b, a)) in before.iter().zip(&after).enumerate() {
                if b.0 != a.0 || b.3 || a.3 || p.world.agents.conceived[i] > 0 {
                    continue;
                }
                let paid = p.rewards[i] as f64;
                let due = a.1 - b.1 + a.2 - b.2;
                assert!((paid - due).abs() < 1e-3, "row {i}: paid {paid} for {due}");
                checked += 1;
                moved += ((a.2 - b.2).abs() > 0.01) as usize;
            }
        }
    }
    assert!(
        checked > 1000 && moved > 20,
        "{checked} checked, {moved} with a change among relatives"
    );
}
