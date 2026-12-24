//! Fixed histories: any change to a rule, however small, changes the hash of an island that ran under it.
//!
//! These were written while a second engine, in Python, followed the same rules bit for bit. After a
//! change that is meant, write them anew: `GOLDEN=write cargo test --no-default-features golden`.

use crate::controllers::{NATURALIST, PLANNER, REFLEX};
use crate::settings::*;
use crate::simulation::World;

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/tests/golden.txt");
const COLUMNS: &str = "map.level map.kind map.flowx map.flowy map.land map.fertile map.rain map.warmth map.horizon
    map.body facts.nature facts.rhythm facts.treat facts.animal_look facts.animal_cry facts.lasting
    facts.dry facts.oasis tiles.moist tiles.rich tiles.burning tiles.scorched tiles.plant_at
    tiles.pile_look tiles.pile tiles.pile_quality tiles.track_look tiles.track_tick tiles.hearth
    tiles.shelter tiles.wet plants.x plants.y plants.look plants.biomass sown.count animals.x
    animals.y animals.kind animals.food animals.hurt animals.mode animals.clock animals.pause
    animals.prey animals.heading animals.cry agents.x agents.y agents.energy agents.cap agents.mass
    agents.water agents.core agents.gut agents.broth agents.hurt agents.felt agents.poison
    agents.tired agents.held agents.held_quality agents.bitter agents.sweet agents.moved
    agents.effort agents.company agents.frailty agents.gained agents.eaten agents.gifts
    agents.genes agents.unborn agents.age agents.team agents.female agents.uid agents.line
    agents.mother agents.father agents.mother_slot agents.sire agents.sire_slot
    agents.sire_generation agents.generation agents.children agents.rest agents.pregnant
    agents.ready agents.mate agents.sick agents.immune agents.carried agents.held_look
    agents.helped agents.harmed agents.voice agents.last_action agents.blocked agents.heading
    agents.died agents.born agents.conceived weather tick next_uid fires hearths planted";

fn hash(world: &World) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for name in COLUMNS.split_whitespace() {
        let (_, start, len, size) = world.column(name).unwrap_or_else(|| panic!("no {name}")).raw();
        // SAFETY: `raw` describes a list the world owns, and the world is not touched meanwhile.
        for &byte in unsafe { std::slice::from_raw_parts(start, len * size) } {
            h = (h ^ byte as u64).wrapping_mul(0x100_0000_01b3);
        }
    }
    h
}

fn history(set: Settings, seed: u64) -> u64 {
    let minds = [(PLANNER, u32::MAX), (NATURALIST, 0), (REFLEX, 0), (0, 0), (PLANNER, 21)];
    let founders: Vec<u8> = (0..set.slots * 3 / 4).map(|i| (i % minds.len()) as u8).collect();
    let mut world = World::new(set, seed, &founders);
    let mut acts = vec![0; set.slots];
    for _ in 0..400 {
        for i in (0..set.slots).filter(|&i| world.agents.energy[i] > 0.0).collect::<Vec<_>>() {
            let (kind, told) = minds[world.agents.team[i] as usize];
            acts[i] = world.decide(i, kind, told);
        }
        world.step(&acts);
    }
    hash(&world)
}

#[test]
fn golden() {
    let set = Settings {
        w: 32, h: 28, shape: 0, slots: 40, food: 300, regrow: 2.0, animals: 12, parts: (1 << 22) - 1,
        selection: 0, crossover: 0, mutation: 0,
    };
    let mut found = String::new();
    for k in 0..12 {
        let ways = (k % 4) as u8;
        let set = Settings { shape: ways, selection: ways, crossover: ways % 3, mutation: ways % 3, ..set };
        found += &format!("island {k} {:016x}\n", history(set, k));
    }
    for part in 0..22 {
        let without = set.parts & !(1 << part) & !BIRTHS;
        found += &format!("without {part} {:016x}\n", history(Settings { parts: without, ..set }, 5));
    }
    if std::env::var("GOLDEN").is_ok_and(|v| v == "write") {
        std::fs::write(FILE, &found).unwrap();
    }
    assert_eq!(found, std::fs::read_to_string(FILE).unwrap(), "a rule has changed");
}
