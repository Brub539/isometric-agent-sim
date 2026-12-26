//! People know their relatives on both sides.

use isosim_engine::evolution::population::{Customs, Population};
use isosim_engine::settings::*;

/// People tell their father's relatives from strangers by how near of kin they are.
#[test]
fn kin_is_felt_by_how_near_it_is() {
    let set = Settings { w: 48, h: 48, founders: 60, parts: (1 << PARTS.len()) - 1 };
    let (mut fathers_side, mut nobody) = (0, 0);
    for seed in 1..5 {
        let customs = Customs { mind: 7, ..Customs::default() };
        let mut p = Population::new(set, seed, vec![], customs);
        for i in (0..200).flat_map(|_| 0..60) {
            if i == 0 {
                p.tick();
            }
            if i >= p.brains.len() {
                continue;
            }
            let Some(s) = p.senses(i).map(|b| b.senses.clone()) else { continue };
            let a = &p.world.agents;
            let Ok(j) = usize::try_from(s.feeds) else { continue };
            let felt = s.me[S_FEEDS_KIN];
            let parent = |c: usize, q: usize| a.mother[c] == a.uid[q] || a.father[c] == a.uid[q];
            if parent(i, j) || parent(j, i) {
                assert_eq!(felt, 1.0);
                fathers_side += (a.line[i] != a.line[j]) as i32;
            }
            nobody += (felt == 0.0) as i32;
        }
    }
    assert!(fathers_side > 0 && nobody > 5, "{fathers_side} {nobody}");
}
