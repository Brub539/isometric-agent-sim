//! What the page asks of the engine has to be there, with as many arguments. The browser itself says
//! nothing when they don't fit.

use std::collections::HashMap;
use std::fs::{read_dir, read_to_string};

use isosim_engine::brain::genome::{HIDDEN, MEMORY};
use isosim_engine::evolution::moments::MOMENTS;
use isosim_engine::constants::{calling, ASKS_ROOMS, ASKS_STEPS, GROWTH_STAGES, N_CALLINGS, KNOWS_FOR, OPENINGS, PLANNERS, PRICES, STEPS_AT_MOST, TROUBLES};
use isosim_engine::settings::{GOALS, PLACE, PLACES, SELF};

/// How many things stand between the bracket at the start of `text` and the one that closes it.
fn arguments(text: &str) -> usize {
    let (mut depth, mut commas, mut any) = (0, 0, false);
    for c in text.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 1 => (commas, any) = (commas + 1, false),
            c => any |= !c.is_whitespace(),
        }
        if depth == 0 {
            break;
        }
    }
    commas + any as usize
}

#[test]
fn the_page_calls_the_engine_as_it_is() {
    let engine = read_to_string("src/web.rs").unwrap();
    let there: HashMap<&str, usize> = engine
        .split("extern \"C\" fn ")
        .skip(1)
        .map(|f| f.split_at(f.find('(').unwrap()))
        .map(|(name, rest)| (name, arguments(rest)))
        .collect();
    let mut found = 0;
    for file in read_dir("web/src").unwrap() {
        let path = file.unwrap().path();
        let text = read_to_string(&path).unwrap();
        for call in text.split("calls.").skip(1) {
            let end = call.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap();
            let (name, rest) = call.split_at(end);
            if ["memory", "map"].contains(&name) || !rest.starts_with('(') {
                continue;
            }
            let asks = there.get(name).unwrap_or_else(|| panic!("there is no {name}"));
            if !rest.starts_with("(...") {
                assert_eq!(asks, &arguments(rest), "{name} in {}", path.display());
            }
            found += 1;
        }
    }
    assert!(found > 20, "only {found} calls found");
}

/// One number out of step, and the page shows every number of a brain in the wrong place.
#[test]
fn the_page_knows_the_shape_of_a_brain() {
    let page = read_to_string("web/src/engine.js").unwrap();
    let number = |name: &str| -> usize {
        let start = format!("const {name} = ");
        let rest = page.split(&start).nth(1).unwrap_or_else(|| panic!("there is no {name}"));
        rest.split(';').next().unwrap().parse().unwrap()
    };
    let shape = [
        ("HIDDEN", HIDDEN),
        ("MEMORY", MEMORY),
        ("PLACES", PLACES),
        ("PLACE", PLACE),
        ("SELF", SELF),
        ("GOALS", GOALS),
    ];
    for (name, there) in shape {
        assert_eq!(number(name), there, "{name}");
    }
    let names = read_to_string("web/src/names.js").unwrap();
    let list =
        names.split("export const MOMENTS = [").nth(1).unwrap().split("\n];").next().unwrap();
    assert_eq!(list.matches("\n  [").count(), MOMENTS.len(), "a name for each moment");
}

#[test]
fn the_page_names_planners_and_what_they_choose_as_the_engine_has_them() {
    let names = read_to_string("web/src/names.js").unwrap();
    let list = |all: Vec<&str>| format!("[{}]", all.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", "));
    assert!(names.contains(&format!("PLANNERS = {}", list(PLANNERS.iter().map(|p| p.name).collect()))));
    assert!(names.contains(&format!("GROWN_TO = {}", list(GROWTH_STAGES.iter().map(|s| s.name).collect()))));
    assert!(names.contains(&format!("OPENINGS = {}", list(OPENINGS.iter().map(|w| w.name).collect()))));
    let asked: Vec<usize> = (0..N_CALLINGS).map(|k| calling(k).asks).collect();
    assert!(names.contains(&format!("ASKED_BY = {asked:?}")));
    let levels: Vec<usize> = OPENINGS.iter().map(|w| w.level).collect();
    assert!(names.contains(&format!("LEVELS = {levels:?}")));
    assert!(names.contains(&format!("PRICES = {PRICES:?}").replace(".0", "")));
    assert!(names.contains(&format!("STEPS_AT_MOST = {STEPS_AT_MOST:?}")));
    // The hall itself is no room beside it.
    let rooms = GROWTH_STAGES.map(|s| (s.asks[ASKS_ROOMS] as usize).saturating_sub(1));
    assert!(names.contains(&format!("ROOMS_FOR = {rooms:?}")));
    let steps = GROWTH_STAGES.map(|s| s.asks[ASKS_STEPS] as usize);
    assert!(names.contains(&format!("FILLED_FOR = {steps:?}")));
    assert!(names.contains(&format!("KNOWS_FOR = {KNOWS_FOR:?}").replace(".0", "")));
    assert_eq!(names.split("TROUBLES = [").nth(1).unwrap().split(']').next().unwrap().split("\", \"").count(), TROUBLES);
}

#[test]
fn the_page_draws_the_lanes_where_the_engine_has_them() {
    use isosim_engine::settings::*;
    let page = read_to_string("web/src/lanes.js").unwrap();
    assert!(page.contains(&format!("[BLOCK_WIDE, BLOCK_DEEP] = [{BLOCK_WIDE}, {BLOCK_DEEP}]")));
    assert_eq!([WILD, HOMES_HERE, FIELDS_HERE, GREEN, PENS, GRAVES, CENTER_HERE], [0, 1, 2, 3, 4, 5, 6]);
    assert!(page.contains("[WILD, HOMES, FIELDS, GREEN, PENS, GRAVES, CENTER] = Array(7).keys()"));
}

/// Somebody with a phone reads this while an island goes on.
#[test]
fn the_page_says_it_in_a_few_words() {
    let words = |text: &str| text.split_whitespace().filter(|w| !w.starts_with("$")).count();
    let quoted = |line: &str| line.split('"').skip(1).step_by(2).map(String::from).collect::<Vec<_>>();
    let read = |name: &str| read_to_string(format!("web/src/{name}.js")).unwrap();
    let mut long = vec![];
    let mut keep = |kind: &str, most: usize, text: &str| {
        if words(text) > most {
            long.push(format!("{kind}, {most} words at most: {text}"));
        }
    };
    for line in read("settings").lines() {
        for (key, kind, most) in [("name: \"", "a name under World", 5), ("says: \"", "behind a ? under World", 14)] {
            if let Some(text) = line.split(key).nth(1).filter(|_| !line.trim().starts_with('*')) {
                keep(kind, most, text.split('"').next().unwrap());
            }
        }
    }
    for line in read("advances").split("const ALL = [").nth(1).unwrap().split("\n]").next().unwrap().lines() {
        quoted(line).iter().skip(1).for_each(|text| keep("what a skill gives", 10, text));
    }
    for line in read("why").split("const WORDS = [").nth(1).unwrap().split("\n]").next().unwrap().lines() {
        quoted(line).iter().skip(1).for_each(|text| keep("a reason", 5, text));
    }
    for line in read("story").split("const WHAT = {").nth(1).unwrap().split("\n};").next().unwrap().lines() {
        let told = line.split("=>").skip(1).collect::<String>();
        told.split('`').skip(1).step_by(2).for_each(|text| keep("news", 8, text));
    }
    let story = read("story");
    for line in read("moments").split("export const GREAT = {").nth(1).unwrap().split("\n};").next().unwrap().lines().filter(|l| l.contains("title:")) {
        let name = line.trim().split(':').next().unwrap();
        assert!(story.contains(&format!("\n  {name}: {{ big:")), "the story knows no {name}");
        let (title, says) = line.split_once("says:").unwrap();
        for (text, kind, most) in [(title, "a big moment", 6), (says, "what a big moment says", 12)] {
            text.split(['`', '"']).skip(1).step_by(2).for_each(|text| keep(kind, most, text));
        }
    }
    let moments = read("moments");
    for line in read("seen").split("const FIRSTS = {").nth(1).unwrap().split("\n};").next().unwrap().lines().filter(|l| l.contains('[')) {
        let (name, [called, piece]) = (line.trim().split(':').next().unwrap(), &quoted(line)[..]) else { panic!("{line}") };
        assert!(moments.contains(&format!("\n  {name}: {{ title:")), "no big moment is called {name}");
        assert!(read("advances").contains(&format!("[\"{piece}\",")), "nothing in the table is called {piece}");
        keep("a card", 3, called);
    }
    assert!(long.is_empty(), "too long to read:\n{}", long.join("\n"));
}
