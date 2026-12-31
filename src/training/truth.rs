//! What the judge of a training is told besides what the brain itself knows: how things really
//! stand with a person's home, children and island. No brain ever gets this, so it cannot act on
//! it; it only makes praise and blame fairer (an asymmetric critic, Pinto et al. 2018; that it
//! still sees everything the brain does keeps it fair, Baisero and Amato 2022).

use crate::constants::*;
use crate::simulation::World;
use crate::world::passage::Who;

pub const TRUTH: usize = 19;
pub type Truth = [f32; TRUTH];

const HAS_HOME: usize = 0;
const WALLS: usize = 1;
const DOOR: usize = 2;
const STORE: usize = 3;
const WOOD: usize = 4;
/// How many children not yet grown, how fed the worst off is, how fed they are together, and how
/// long they still count.
const CHILDREN: usize = 5;
const WORST_FED: usize = 6;
const FED: usize = 7;
const YEARS_LEFT: usize = 8;
const CROWDED: usize = 9;
const GRAZERS: usize = 10;
const EXPECTS: usize = 11;
/// What grows behind doors in walls that open to it.
const FENCED: usize = 12;
/// Relatives: how many, how well they are, and how badly off the worst is. Filled in by the island.
pub const FAMILY: usize = 13;
/// For everyone who lives around: how much is planted and cared for, how much grain stands, and how much of the own
/// store is dry and will keep.
const CROPS: usize = 16;
const GRAIN: usize = 17;
const KEEPS: usize = 18;
/// Tiles around the home, or around whoever has none, within which a field counts.
const FIELDS_WITHIN: i32 = 9;

/// The truth about some of those on an island, in the rows of everyone.
pub fn tell(w: &World, asked: impl Fn(usize) -> bool) -> Vec<Truth> {
    let a = &w.agents;
    let land = w.map.land.len().max(1) as f64;
    let crowd = (w.alive() as f64 * 60.0 / land) as f32;
    let wild = &w.animals;
    let herd = (0..wild.len()).filter(|&k| wild.kind[k] == GRAZER && wild.food[k] > 0.0).count();
    let herd = (herd as f64 * 60.0 / land) as f32;
    let mut all = vec![[0.0; TRUTH]; a.len()];
    let fields: Vec<(i32, i32, f64, f64)> = if w.harvests {
        let crops = (0..w.plants.len()).filter(|&f| w.plants.biomass[f] > 0.0).map(|f| (f, w.crop(f), w.plants.grain[f]));
        let place = |f: usize| w.map.grid.place(w.plants.tile[f] as usize);
        crops.filter(|&(_, crop, grain)| crop > 0.05 || grain > WITHERED).map(|(f, crop, grain)| (place(f).0, place(f).1, crop, grain)).collect()
    } else {
        vec![]
    };
    for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0 && asked(i)) {
        let t = &mut all[i];
        (t[CROWDED], t[GRAZERS]) = (crowd, herd);
        t[EXPECTS] = a.pregnant[i] as f32 / PREGNANCY as f32;
        let home = usize::try_from(a.home[i]).ok();
        if let Some(h) = home.and_then(|tile| w.home_on(tile)) {
            let tile = w.homes.tile[h] as usize;
            t[HAS_HOME] = 1.0;
            t[WALLS] = (w.homes.strength[h] / HOUSE) as f32;
            t[DOOR] = w.homes.door[h] as f32;
            t[STORE] = (w.tiles.pile[tile] * PLANT_ENERGY / a.cap[i]).min(4.0) as f32 / 2.0;
            t[WOOD] = w.homes.wood[h] as f32 / 4.0;
            t[KEEPS] = t[STORE] * w.tiles.pile_dry[tile] as f32;
        }
        let buried: f64 = w.pits_of(i).map(|pit| w.tiles.pit[pit]).sum();
        t[STORE] = (t[STORE] + (buried * PLANT_ENERGY / a.cap[i]) as f32 / 2.0).min(2.0);
        if !fields.is_empty() {
            let (x, y) = w.map.grid.place(home.unwrap_or(w.tile(i)));
            let near = |u: i32, v: i32| (u - x).abs() <= FIELDS_WITHIN && (v - y).abs() <= FIELDS_WITHIN;
            let people = (0..a.len()).filter(|&j| a.energy[j] > 0.0 && near(a.x[j] as i32, a.y[j] as i32)).count().max(1) as f64;
            let (mut crop, mut grain) = (0.0, 0.0);
            for f in fields.iter().filter(|f| near(f.0, f.1)) {
                (crop, grain) = (crop + f.2, grain + f.3);
            }
            (t[CROPS], t[GRAIN]) = ((crop / people).min(2.0) as f32, (0.25 * grain / people).min(2.0) as f32);
        }
    }
    for k in (0..w.works.len()).filter(|&k| w.works.gate[k] && w.works.door[k] > 0.0) {
        let Ok(f) = usize::try_from(w.tiles.plant_at[w.works.tile[k] as usize]) else { continue };
        for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0 && asked(i) && w.knows_latch(Who::Person(i), k)) {
            let food = (w.plants.biomass[f] * PLANT_ENERGY / a.cap[i]) as f32;
            all[i][FENCED] = (all[i][FENCED] + food / 2.0).min(2.0);
        }
    }
    for j in (0..a.len()).filter(|&j| a.energy[j] > 0.0 && a.age[j] < ADULT) {
        let full = ((a.energy[j] + a.broth[j]) / a.cap[j]).min(1.0) as f32;
        for (row, uid) in [(a.mother_row[j], a.mother[j]), (a.father_row[j], a.father[j])] {
            let Some(p) = usize::try_from(row).ok().filter(|&p| a.uid[p] == uid && asked(p)) else { continue };
            let t = &mut all[p];
            t[WORST_FED] = if t[CHILDREN] == 0.0 { full } else { t[WORST_FED].min(full) };
            t[CHILDREN] += 0.3;
            t[FED] += 0.3 * full;
            t[YEARS_LEFT] += 0.3 * (ADULT - a.age[j]) as f32 / ADULT as f32;
        }
    }
    all
}
