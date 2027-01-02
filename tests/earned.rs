//! How much a village may have grows by what it has unlocked, and by nothing else.

use super::center::planned;
use isosim_engine::constants::*;
use isosim_engine::simulation::World;

/// A village with planners that has unlocked nothing.
fn village() -> (World, usize, usize) {
    let (mut w, t, v) = planned();
    (w.has_planners, w.locks) = (true, true);
    (w.villages.ways[v], w.villages.plan[v]) = (0, -1);
    w.places = isosim_engine::world::stages::Places::new(true);
    w.places.earned = true;
    (w, t, v)
}

#[test]
fn a_limit_grows_only_with_its_own_upgrade() {
    let (mut w, _, v) = village();
    let all = |w: &World| (0..STAGE_KINDS).map(|k| w.limit_of(Some(v), k)).collect::<Vec<_>>();
    let before = all(&w);
    (w.villages.grown[v], w.villages.stage[v]) = (200, 5);
    assert_eq!(all(&w), before, "more people or a higher stage raise none");
    w.villages.ways[v] |= 1 << OXEN_WAY;
    w.villages.plan[v] = OXEN_WAY as i32;
    assert_eq!(all(&w), before, "it is only being set up");
    w.villages.plan[v] = -1;
    let after = all(&w);
    for k in 0..STAGE_KINDS {
        let carries = EARNED_LIMITS[k].by.iter().any(|b| b.0 == way(OXEN_WAY));
        assert_eq!(after[k] > before[k], carries, "{}", STAGE_KIND_NAMES[k]);
    }
}

/// Whatever a village unlocks, no limit sinks by it and none passes its ceiling.
#[test]
fn progress_lowers_no_limit_and_passes_no_ceiling() {
    let (mut w, _, v) = village();
    let mut was = [0; STAGE_KINDS];
    for k in 0..N_OPENINGS + 1 {
        for kind in 0..STAGE_KINDS {
            let now = w.limit_of(Some(v), kind);
            assert!(now >= was[kind] && now <= EARNED_LIMITS[kind].most as usize);
            was[kind] = now;
        }
        w.villages.ways[v] |= 1 << k.min(N_OPENINGS - 1);
    }
    for limit in &EARNED_LIMITS {
        let all: u16 = limit.by.iter().map(|b| b.1).sum();
        assert!(limit.start <= limit.most && limit.start + all <= limit.most.max(1));
    }
    assert!(w.set_earned(OF_PENS, N_UPGRADES + 1, 1) && w.limit_of(Some(v), OF_PENS) == 1);
    assert!(!w.set_earned(OF_PENS, N_UPGRADES + 2, 1));
}

/// A core building can be begun with the way that opens it, and not before.
#[test]
fn a_core_building_waits_for_its_way() {
    let (mut w, _, v) = village();
    assert_eq!(w.limit_of(Some(v), OF_CORES), 0);
    (w.villages.ways[v], w.villages.plan[v]) = (1 << A_GRANARY_WAY, A_GRANARY_WAY as i32);
    assert_eq!(w.limit_of(Some(v), OF_CORES), 1);
    assert_eq!(w.limit_of(Some(v), OF_FIELDS), EARNED_LIMITS[OF_FIELDS].start as usize, "once it stands");
}

/// Who lives without a village has the start.
#[test]
fn a_camp_has_the_start() {
    let (w, ..) = village();
    for kind in 0..STAGE_KINDS {
        assert_eq!(w.limit_of(None, kind), EARNED_LIMITS[kind].start as usize);
    }
}

/// Planners feel a limit only when it is reached: then the step that raises it is worth more to them.
#[test]
fn who_is_at_a_limit_wants_what_raises_it() {
    use isosim_engine::world::judge::ANYBODY;
    let (mut w, _, v) = village();
    let head = w.row_of(w.villages.planner[v]).unwrap();
    let worth = |w: &World, k: usize| w.judges(head, v, &[k], ANYBODY)[0].1;
    w.agents.energy.iter_mut().for_each(|e| *e *= 0.4);
    w.villages.may_have[v][OF_FIELDS] = 8;
    let free = [DUNG_WAY, TOWER_WAY].map(|k| worth(&w, k));
    w.villages.has[v][OF_FIELDS] = 48;
    let full = [DUNG_WAY, TOWER_WAY].map(|k| worth(&w, k));
    assert!(full[0] > free[0] && full[1] == free[1], "{free:?} {full:?}");
}
