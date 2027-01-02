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
    // Each has one place on the map, buildings first and who works there after them. What a place stands after is something
    // that it needs, straight away or for something that it needs in turn.
    let map = std::fs::read_to_string("web/src/branches.js").unwrap();
    let numbers = |list: &str| -> Vec<usize> {
        list.split(']').next().unwrap().split(',').map(|n| n.trim().parse().unwrap()).collect()
    };
    let mut places = vec![];
    for step in map.split("{ on: [").skip(1) {
        let step = step.split('}').next().unwrap();
        let on = numbers(step);
        assert!(on.windows(2).all(|two| ADVANCES[two[0]].trade <= ADVANCES[two[1]].trade));
        // What it needs by the table, and what has to be chosen before it.
        let needs_of = |k: usize| {
            let mut all = ADVANCES.get(k).map_or(vec![TO_HALL], |a| a.needs.to_vec());
            if let Some(way) = (0..N_OPENINGS).find(|&w| opened_by(w).contains(&k)) {
                all.extend(OPENINGS[way].after.iter().flat_map(|&w| opened_by(w)));
            }
            all
        };
        let mut needs = needs_of(on[0]);
        for k in 0..N_ADVANCES {
            needs.extend(needs.get(k).map_or(vec![], |&n| needs_of(n)));
        }
        if let Some(after) = step.split("after: [").nth(1) {
            for k in numbers(after) {
                assert!(needs.contains(&k), "{} does not need {k}", on[0]);
            }
        }
        places.extend(on);
    }
    places.sort();
    let own = OPENINGS.iter().filter(|way| way.opens.is_empty()).count();
    assert_eq!(places, (0..N_ADVANCES + own).collect::<Vec<_>>());
    let models = std::fs::read_to_string("web/src/pieces.js").unwrap();
    let models = models.split("const PIECES = [").nth(1).unwrap().split("\n];").next().unwrap();
    assert_eq!(models.lines().filter(|line| line.starts_with("  ")).count(), N_ADVANCES);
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

/// The page's numbers of what choice k opens: rows of the table, or one of its own behind them.
fn opened_by(k: usize) -> Vec<usize> {
    let own = |k: usize| OPENINGS[k].opens.is_empty();
    if own(k) { vec![N_ADVANCES + (0..k).filter(|&j| own(j)).count()] } else { OPENINGS[k].opens.to_vec() }
}

#[test]
fn the_page_has_a_place_for_each_choice() {
    let page = std::fs::read_to_string("web/src/branches.js").unwrap();
    for (k, way) in OPENINGS.iter().enumerate() {
        let line = format!("  [{:?}, {:?}, {}],\n", opened_by(k), way.after, way.from);
        assert!(page.contains(&line), "{}: {line}", way.name);
    }
    let words = std::fs::read_to_string("web/src/advances.js").unwrap();
    let more = words.split("const MORE = [").nth(1).unwrap().split("\n]").next().unwrap();
    let named: Vec<_> = more.lines().filter_map(|l| l.trim().strip_prefix("[\"")).map(|l| l.split('"').next().unwrap()).collect();
    let own: Vec<_> = OPENINGS.iter().filter(|way| way.opens.is_empty()).map(|way| way.name).collect();
    assert_eq!(named, own);
}

#[test]
fn the_page_counts_with_the_numbers_of_the_world() {
    let page = std::fs::read_to_string("web/src/progress.js").unwrap();
    let holds = |line: String| assert!(page.contains(&line), "{line}");
    holds(format!("export const SIZES = {:?};", PLACE_STAGES.map(|s| s.from)));
    holds(format!("const TAKES_UP = {BY_THE_WAY};"));
    holds(format!("const [HUT, HOUSE, SETTLED] = [{HUT}, {HOUSE}, {SOUND_HUT}];"));
    holds(format!("const FAMILIES = {FOUNDING_FAMILIES};"));
    let cores: Vec<String> =
        CORES.iter().enumerate().filter(|one| one.0 != THE_CENTER).map(|(k, what)| format!("{}: {what}", TO_GRANARY + k)).collect();
    holds(format!("const CORE = {{ {} }};", cores.join(", ")));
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
    assert!((0..TRADES).all(|t| ADVANCES[OF_TRADE[t]].name.to_lowercase() == TRADE_NAMES[t]));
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
