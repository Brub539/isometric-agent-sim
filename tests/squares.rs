//! The grid: what a building takes of it, where it may stand and why not.

use isosim_engine::settings::*;
use isosim_engine::simulation::World;
use isosim_engine::world::board::BOARD;
use isosim_engine::world::posts::{Post, NO_POST};
use isosim_engine::world::squares::{Plot, Why};

const PARTS_ALL: u32 = EVERY_PART;

/// The clearing where all sizes are laid out, with nothing on it but its fence and what was asked for.
fn board(sizes: impl Fn(&Size) -> [u8; 2]) -> (World, Vec<(usize, Plot)>) {
    let mut w = World::new(Settings { w: 128, h: 128, founders: 12, parts: PARTS_ALL }, BOARD.0);
    let told = w.lay_out(std::array::from_fn(|k| sizes(&SIZES[k])));
    let all = told.chunks(6).map(|v| {
        let n = |k: usize| v[k] as i32;
        (n(0) as usize, Plot { x: n(1), y: n(2), wide: n(3), deep: n(4), way: n(5).max(0) as u8 })
    });
    (w, all.collect())
}

/// The same clearing, empty. Its middle and the tiles around that are level and firm.
pub(crate) fn clearing() -> (World, usize) {
    let (mut w, laid) = board(|s| s.chosen);
    for (_, plot) in laid {
        for (x, y) in plot.squares() {
            let t = w.map.grid.tile(x, y).unwrap();
            w.shape_by_hand(4, t);
            w.tiles.tilled[t] = 0.0;
        }
    }
    w.sizes = std::array::from_fn(|k| SIZES[k].chosen);
    let t = w.map.grid.tile(BOARD.1 + 12, BOARD.2 + 16).unwrap();
    assert!(w.home_on(t).is_none() && w.site_on(t).is_none());
    (w, t)
}

fn beside(w: &World, t: usize, dx: i32, dy: i32) -> usize {
    let (x, y) = w.map.grid.place(t);
    w.map.grid.tile(x + dx, y + dy).unwrap()
}

fn why(w: &World, what: usize, t: usize) -> Why {
    (0..4).map(|way| w.fits_on(what, w.plot_around(what, t, way), None).err().map_or(Why::Free, |e| e.0)).next().unwrap()
}

#[test]
fn the_page_knows_the_buildings_in_the_order_of_the_table() {
    let page = std::fs::read_to_string("web/src/grid.js").unwrap();
    let mut from = 0;
    for size in &SIZES {
        let at = page[from..].find(&format!("[\"{}\"", size.name));
        from += at.unwrap_or_else(|| panic!("{} is missing, or not in its place", size.name));
        for [across, deep] in size.before.into_iter().chain([size.chosen]) {
            assert!((1..=LONGEST).contains(&across) && (1..=LONGEST).contains(&deep), "{}", size.name);
        }
    }
    let w = World::new(Settings { w: 32, h: 32, founders: 0, parts: PARTS_ALL }, 1);
    assert_eq!(w.sizes[A_HOUSE], SIZES[A_HOUSE].chosen, "what was chosen is in force");
}

#[test]
fn everything_in_a_village_has_its_own_squares_and_a_way_to_its_door() {
    for sizes in [|s: &Size| s.chosen, |s: &Size| s.before.unwrap_or(s.chosen)] {
        let (w, laid) = board(sizes);
        for (a, &(what, plot)) in laid.iter().enumerate() {
            let name = SIZES[what].name;
            assert!(plot.x >= 0, "no room for a {name}");
            for &(other, theirs) in &laid[a + 1..] {
                assert!(!plot.squares().any(|s| theirs.covers(s)), "{name} on {}", SIZES[other].name);
                if SIZES[what].door && other != A_FIELD {
                    assert!(!plot.front().any(|s| theirs.covers(s)), "{} before the door of {name}", SIZES[other].name);
                }
                let roofs = [what, other].iter().all(|&k| k <= A_HOUSE || k >= PLANNED);
                let apart = SIZES[what].apart.max(SIZES[other].apart);
                assert!(!roofs || plot.apart(theirs) >= apart, "{name} too near {}", SIZES[other].name);
            }
            if what == A_MILL {
                assert!(w.beside_a_stream(plot));
            }
        }
    }
}

#[test]
fn a_place_tells_why_it_will_not_do() {
    let (mut w, t) = clearing();
    assert_eq!(why(&w, A_HOUSE, t), Why::Free);
    let plot = w.plot_around(A_HOUSE, t, 0);
    w.put_up(A_HOUSE, plot).unwrap();
    assert_eq!(why(&w, A_HUT, t), Why::Home);
    let (x, y) = plot.front().next().unwrap();
    let front = w.map.grid.tile(x, y).unwrap();
    assert_eq!(w.why_not(A_WALL, front, None), Why::Doorway);
    let far = beside(&w, t, 5, 0);
    w.put_up(A_WALL, w.plot_around(A_WALL, far, 0)).unwrap();
    assert_eq!(why(&w, A_HUT, far), Why::Wall);
    // A granary keeps away from a roof because of fire, a stable need not.
    let near = beside(&w, t, -2, 0);
    let close = |w: &World, what: usize| {
        let plot = Plot::new((w.map.grid.place(near).0, w.map.grid.place(near).1), [1, 1], 2);
        w.fits_on(what, plot, None).err().map(|e| e.0)
    };
    let gap = plot.apart(Plot { x: w.map.grid.place(near).0, y: w.map.grid.place(near).1, wide: 1, deep: 1, way: 2 });
    assert_eq!((gap < 1).then_some(Why::Roof), close(&w, 7));
    assert_eq!(close(&w, 13), None);
    let wet = (0..w.map.kind.len()).find(|&t| w.map.kind[t] == FRESH && w.map.props[t] == 0).unwrap();
    assert_eq!(w.why_not(A_HUT, wet, None), Why::Water);
    assert_eq!(w.fits_on(A_HOUSE, Plot { x: -1, y: 60, wide: 2, deep: 2, way: 0 }, None).unwrap_err().0, Why::Edge);
}

#[test]
fn pillars_make_soft_ground_carry() {
    let (mut w, _) = clearing();
    let one = |w: &World, t: usize| w.fits_on(A_HOUSE, Plot { wide: 1, deep: 1, ..w.plot_around(A_WINDBREAK, t, 0) }, None);
    let found = (0..w.map.kind.len()).find(|&t| {
        matches!(one(&w, t), Err((Why::Soft, _))) && w.map.kind[t] > FRESH && w.firm(t) >= 8 && w.map.props[t] == 0
    });
    let t = found.unwrap();
    for _ in 0..PILLARS {
        w.shape_by_hand(3, t);
    }
    assert_ne!(one(&w, t).err().map(|e| e.0), Some(Why::Soft));
}

#[test]
fn a_hut_grows_into_a_house_around_it_and_is_one_place_inside() {
    let (mut w, t) = clearing();
    w.put_up(A_HUT, w.plot_around(A_HUT, t, 0)).unwrap();
    let h = w.home_on(t).unwrap();
    assert_eq!((w.homes.wide[h], w.homes.deep[h]), (1, 1));
    assert_eq!(w.could_be(h), HOUSE, "there is room on all sides");
    let mut i = 0;
    while w.agents.age[i] < ADULT {
        i += 1;
    }
    (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(t);
    (w.agents.home[i], w.homes.owner[h]) = (t as i32, w.agents.uid[i]);
    for _ in 0..400 {
        (w.agents.load[i], w.agents.rock[i], w.agents.energy[i]) = (1.0, false, w.agents.cap[i]);
        w.build(i, t);
    }
    assert!(w.homes.strength[h] > SOUND_HUT + SLIGHT, "it became a house: {}", w.homes.strength[h]);
    assert_eq!(w.homes.wide[h] * w.homes.deep[h], 4, "and spread over its squares");
    assert_eq!(w.homes.tile[h] as usize, t, "what lies in it stays where it lay");
    for s in w.tiles_of(w.plot_of(h)).collect::<Vec<_>>() {
        (w.agents.x[i], w.agents.y[i]) = w.map.grid.centre(s);
        assert_eq!(w.tile(i), t, "whoever is anywhere in it is in it");
    }
}

#[test]
fn a_home_with_neighbours_on_all_sides_stays_a_hut() {
    let (mut w, t) = clearing();
    w.put_up(A_HUT, w.plot_around(A_HUT, t, 0)).unwrap();
    for (dx, dy) in [(1, 0), (-1, 0), (0, -1)] {
        let n = beside(&w, t, dx, dy);
        w.pile_up(n, 0.0, 2.0, false, None);
    }
    let h = w.home_on(t).unwrap();
    assert_eq!(w.could_be(h), SOUND_HUT);
}

#[test]
fn what_is_taken_down_leaves_its_squares_free() {
    let (mut w, t) = clearing();
    let plot = w.plot_around(17, t, 0);
    w.put_up(17, plot).unwrap();
    assert!(plot.squares().all(|(x, y)| w.site_on(w.map.grid.tile(x, y).unwrap()).is_some()));
    assert!(w.shape_by_hand(4, t));
    assert!(plot.squares().all(|(x, y)| w.site_on(w.map.grid.tile(x, y).unwrap()).is_none()));
    assert_eq!(why(&w, A_HOUSE, t), Why::Free);
}

#[test]
fn homes_put_beside_each_other_stand_in_a_row() {
    let (mut w, t) = clearing();
    w.put_up(A_HOUSE, w.plot_around(A_HOUSE, t, 0)).unwrap();
    let first = w.plot_of(w.home_on(t).unwrap());
    let next = w.best_plot(A_HOUSE, beside(&w, t, 3, 1), FITS_WITHIN, None).unwrap();
    assert!(next.lines_up(first) >= 0.7, "{first:?} and {next:?}");
}

#[test]
fn a_shut_house_is_shut_on_all_its_squares_and_burns_down_whole() {
    let (mut w, t) = clearing();
    w.put_up(A_HOUSE, w.plot_around(A_HOUSE, t, 0)).unwrap();
    let h = w.home_on(t).unwrap();
    let grown: Vec<usize> = (0..w.agents.len()).filter(|&i| w.agents.age[i] >= ADULT).take(2).collect();
    let (own, other) = (grown[0], grown[1]);
    (w.agents.line[other], w.agents.mother[other], w.agents.father[other]) = (-7, -1, -1);
    (w.agents.home[own], w.homes.owner[h], w.homes.family[h]) = (t as i32, w.agents.uid[own], w.agents.line[own]);
    w.agents.home[other] = -1;
    let squares: Vec<usize> = w.tiles_of(w.plot_of(h)).collect();
    assert_eq!(squares.len(), 4);
    assert!(squares.iter().all(|&s| w.may_enter(own, w.heart(s)) && !w.may_enter(other, w.heart(s))));
    w.weather = [0, 0];
    squares.iter().for_each(|&s| w.set_ablaze(s));
    for _ in 0..400 {
        w.burn_on();
    }
    assert!(w.homes.strength[h] < 0.1, "{} is left", w.homes.strength[h]);
    w.age_homes();
    assert!(squares.iter().all(|&s| w.home_on(s).is_none()));
}

#[test]
fn a_post_makes_way_for_a_building_and_leaves_doors_free() {
    let (mut w, t) = clearing();
    let i = (0..w.agents.len()).find(|&i| w.agents.age[i] >= ADULT).unwrap();
    assert!(w.may_post(i, t), "bare ground");
    let plot = w.plot_around(A_HOUSE, t, 0);
    let last = w.tiles_of(plot).last().unwrap();
    let b = w.block_of(last);
    w.posts[b] = Post { tile: last as i32, family: w.agents.house[i], sound: 1.0 };
    assert!(w.put_up(A_HOUSE, plot).is_ok());
    assert_eq!(w.posts[b], NO_POST, "no post inside a house");
    for (x, y) in plot.squares().chain(plot.front()) {
        assert!(!w.may_post(i, w.map.grid.tile(x, y).unwrap()), "on a house or before its door");
    }
}
