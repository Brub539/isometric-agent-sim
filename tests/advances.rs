//! The development map: the page knows all that is in the table, in its order, and what is counted agrees with the world.

use isosim_engine::brain::genome::{of, GENES};
use isosim_engine::brain::WHOLE;
use isosim_engine::constants::*;
use isosim_engine::evolution::advances::ENDS;
use isosim_engine::evolution::chronicle::Chronicle;
use isosim_engine::evolution::population::{Customs, Population};
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;

#[test]
fn the_page_has_a_place_for_each_advance() {
    let page = std::fs::read_to_string("web/src/advances.js").unwrap();
    let all = page.split("const ALL = [").nth(1).unwrap().split("\n]").next().unwrap();
    let rows: Vec<Vec<&str>> = all
        .lines()
        .filter_map(|line| line.trim().strip_prefix("[\""))
        .map(|line| line.splitn(2, '"').collect())
        .collect();
    let names: Vec<&str> = rows.iter().map(|row| row[0]).collect();
    assert_eq!(names, ADVANCES.map(|a| a.name).to_vec());
    // No two of one side lie on the same place.
    let mut places: Vec<(bool, &str, &str)> = rows
        .iter()
        .zip(&ADVANCES)
        .map(|(row, a)| {
            let mut at = row[1].split(',').skip(1);
            (a.trade, at.next().unwrap().trim(), at.next().unwrap().trim())
        })
        .collect();
    places.sort();
    places.dedup();
    assert_eq!(places.len(), N_ADVANCES);
    let counted = std::fs::read_to_string("web/data/advances.json").unwrap();
    let mut from = 0;
    for a in ADVANCES.iter().filter(|a| matches!(a.made, Yes | NoTrade)) {
        let name = format!("\"name\": \"{}\"", a.name);
        from += counted[from..].find(&name).unwrap_or_else(|| panic!("{} was not counted", a.name));
    }
    assert!(
        page.split("const ENDS = [").nth(1).unwrap().split("\n]").next().unwrap().lines().count()
            == ENDS + 1
    );
}

#[test]
fn nothing_needs_what_needs_it() {
    for (k, a) in ADVANCES.iter().enumerate() {
        let mut needs = a.needs.to_vec();
        for _ in 0..N_ADVANCES {
            assert!(!needs.contains(&k), "{} needs itself", a.name);
            needs = needs.iter().flat_map(|&n| ADVANCES[n].needs).copied().collect();
        }
        assert!(needs.is_empty());
    }
    assert!((FIRST_TRADE..FIRST_TRADE + TRADES)
        .all(|k| ADVANCES[k].name.to_lowercase() == TRADE_NAMES[k - FIRST_TRADE]));
}

#[test]
fn what_stands_is_counted() {
    let file = std::fs::read("web/data/school.bin").unwrap();
    let numbers: Vec<f32> =
        file.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
    let brains = vec![stock::one(&of(&numbers[numbers.len() - GENES..]))];
    let set = Settings { w: 96, h: 96, founders: 100, parts: EVERY_PART };
    let mut p = Population::new(
        set,
        5,
        brains,
        Customs { frozen: true, mind: WHOLE, ..Customs::default() },
    );
    let mut c = Chronicle::begin(&p.world, |_| 1.0);
    for _ in 0..2 * DAY {
        p.tick();
        c.note(&p.world);
    }
    let all: Vec<_> = c.advances.groups.values().collect();
    assert!(!all.is_empty());
    for come in &all {
        for m in &come.marks {
            assert!(m.now <= m.most && m.held <= come.looks && m.taken <= m.offered);
            assert_eq!(m.first >= 0, m.most > 0);
            assert!(m.first < 0 || m.first <= come.until);
        }
        assert!(ADVANCES.iter().zip(&come.marks).all(|(a, m)| a.made != Planned || m.most == 0));
    }
    let huts = (0..p.world.homes.len())
        .filter(|&h| p.world.homes.strength[h] >= HUT && p.world.homes.what[h] == 0)
        .count();
    let counted: usize = all
        .iter()
        .filter(|come| come.until == c_last(&all))
        .map(|come| come.marks[TO_HUT].now as usize)
        .sum();
    assert!(counted > 0 && counted <= huts);
}

/// The tick of the last look.
fn c_last(all: &[&isosim_engine::evolution::advances::Come]) -> i32 {
    all.iter().map(|come| come.until).max().unwrap()
}
