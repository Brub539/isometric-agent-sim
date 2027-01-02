//! A village takes on so much at each stage of its growth and no more (constants/stages.rs). Nobody is made to do anything else.

use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::world::stages::stage_of;

/// A lived-in island whose places have been counted, with the same limit on every kind for all sizes.
fn counted(seed: u64, most: [u16; STAGE_KINDS]) -> World {
    let mut w = World::new(Settings { w: 64, h: 64, founders: 45, parts: EVERY_PART }, seed);
    w.has_centers = false; // with centers they decide how many homes there can be
    w.begin_lived_in(YEAR / 4, YEAR / 4 + DAY);
    w.tick = YEAR / 4 / DAY * DAY + 150;
    w.look_around();
    w.set_stages(true);
    w.places.earned = false; // the limits by how many people there are; those that are earned are tried in earned.rs
    for stage in 0..N_STAGES {
        for kind in 0..STAGE_KINDS {
            assert!(w.set_most(stage, kind, most[kind]));
        }
    }
    step(&mut w);
    w
}

fn step(w: &mut World) {
    let acts = vec![REST; w.agents.len()];
    w.step(&acts);
}

const PLENTY: [u16; STAGE_KINDS] = [500; STAGE_KINDS];

fn only(kind: usize, most: u16) -> [u16; STAGE_KINDS] {
    let mut all = PLENTY;
    all[kind] = most;
    all
}

/// The place with the most beds, and its beds.
fn fields(w: &World) -> (usize, Vec<usize>) {
    let beds = |p: usize| {
        (0..w.map.kind.len())
            .filter(|&t| w.is_field(t) && w.places.at(t) == Some(p))
            .collect::<Vec<_>>()
    };
    (0..w.places.grown.len()).map(|p| (p, beds(p))).max_by_key(|(_, beds)| beds.len()).unwrap()
}

#[test]
fn a_bigger_place_takes_on_more_of_everything() {
    assert_eq!([0, 7, 8, 11, 12, 25, 50, 100, 400].map(stage_of), [0, 0, 1, 1, 2, 3, 4, 5, 5]);
    for pair in PLACE_STAGES.windows(2) {
        assert!(pair[0].from < pair[1].from);
        assert!((0..STAGE_KINDS).all(|k| pair[0].most[k] <= pair[1].most[k]));
    }
}

#[test]
fn a_place_with_all_its_fields_looks_after_those_and_opens_no_more() {
    let mut w = counted(3, only(OF_FIELDS, 1));
    let (p, beds) = fields(&w);
    assert!(beds.len() > BEDS_OF_A_FIELD, "{} beds", beds.len());
    let kept: Vec<usize> = beds.iter().copied().filter(|&t| w.keeps_bed(t)).collect();
    assert_eq!(kept.len(), BEDS_OF_A_FIELD);
    let wild = (0..w.map.kind.len()).filter(|&t| w.places.at(t) == Some(p) && !w.is_field(t));
    let wild: Vec<usize> = wild.collect();
    assert!(wild.iter().all(|&t| !w.may_till(t) && !w.joins_field(t)));
    for &t in &wild {
        w.till(t, 1.0);
    }
    assert!(wild.iter().all(|&t| !w.is_field(t)));
    // Whoever sets out to farm anywhere there ends up at a bed that the place keeps, if it ends up at any.
    for &t in beds.iter().chain(&wild) {
        let bed = w.field_place(t);
        assert!(bed == t || w.keeps_bed(bed), "from {t} to {bed}");
    }
    // With more people or a higher limit there is room again.
    assert!((0..N_STAGES).all(|s| w.set_most(s, OF_FIELDS, 500)));
    assert!(wild.iter().any(|&t| w.may_till(t)));
}

#[test]
fn each_new_bed_counts_at_once() {
    let mut w = counted(5, PLENTY);
    let (p, beds) = fields(&w);
    let most = beds.len() / BEDS_OF_A_FIELD + 1;
    assert!((0..N_STAGES).all(|s| w.set_most(s, OF_FIELDS, most as u16)));
    for t in 0..w.map.kind.len() {
        if w.places.at(t) == Some(p) {
            (0..4).for_each(|_| w.till(t, 1.0));
        }
    }
    assert_eq!(fields(&w).1.len().max(beds.len()), most * BEDS_OF_A_FIELD);
}

#[test]
fn no_home_is_begun_in_a_place_that_has_all_it_takes_on() {
    let place = |w: &World, t: usize| w.places.at(t).is_some();
    let free = counted(3, PLENTY);
    let begins =
        |w: &World| (0..w.map.kind.len()).filter(|&t| place(w, t) && w.may_begin_home(t)).count();
    assert!(begins(&free) > 0);
    assert_eq!(begins(&counted(3, only(OF_HOMES, 0))), 0);
    assert_eq!(begins(&counted(3, only(OF_BEGUN_HOMES, 0))), 0);
}

#[test]
fn switched_off_every_place_takes_on_whatever_it_likes() {
    let mut w = counted(3, [0; STAGE_KINDS]);
    let (_, beds) = fields(&w);
    assert!(beds.iter().all(|&t| !w.keeps_bed(t)));
    w.set_stages(false);
    step(&mut w);
    assert!((0..w.map.kind.len())
        .all(|t| w.keeps_bed(t) && (0..STAGE_KINDS).all(|k| !w.takes_no_more(k, t))));
}

#[test]
fn the_page_names_the_sizes_and_kinds_as_the_engine_does() {
    let page = std::fs::read_to_string("web/src/stages.js").unwrap();
    let list = |name: &str| {
        let text = page
            .split(&format!("export const {name} = ["))
            .nth(1)
            .unwrap()
            .split("];")
            .next()
            .unwrap();
        text.split('"').skip(1).step_by(2).map(String::from).collect::<Vec<_>>()
    };
    assert_eq!(list("COUNTED"), STAGE_KIND_NAMES);
    let rooms = PARTS_OF_CENTER.iter().map(|p| p.name);
    let upgrades: Vec<&str> = OPENINGS.iter().map(|w| w.name).chain(rooms).collect();
    assert!(page.contains("UPGRADES = [...OPENINGS, "));
    assert_eq!(list("UPGRADES"), upgrades[N_OPENINGS..]);
}
