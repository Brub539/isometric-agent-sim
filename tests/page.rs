//! What the page asks of the engine has to be there, with as many arguments. The browser itself says
//! nothing when they don't fit.

use std::collections::HashMap;
use std::fs::{read_dir, read_to_string};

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
