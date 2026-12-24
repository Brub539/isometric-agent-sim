//! Foragers: their bodies, what they sense and what they can do.


use crate::columns::table;
use crate::settings::N_GENES;
use genome::Genes;

pub mod body;
pub mod craft;
pub mod crowd;
pub mod genome;
pub mod hands;
pub mod movement;
pub mod senses;
pub mod social;

table! {
    /// Everyone, one row a slot. A slot with no energy is empty.
    Agents {
        x: f64 = 0.0,
        y: f64 = 0.0,
        energy: f64 = 0.0,
        /// Most energy this body can store.
        cap: f64 = 0.0,
        mass: f64 = 0.0,
        water: f64 = 0.0,
        /// Core temperature, C.
        core: f64 = 0.0,
        gut: f64 = 0.0,
        /// Energy in what the gut holds.
        broth: f64 = 0.0,
        /// Wounds: at 1 a body dies.
        hurt: f64 = 0.0,
        /// Wounds at the start of this tick.
        felt: f64 = 0.0,
        poison: f64 = 0.0,
        tired: f64 = 0.0,
        held: f64 = 0.0,
        held_quality: f64 = 0.0,
        held_look: i8 = -1,
        bitter: f64 = 0.0,
        sweet: f64 = 0.0,
        moved: f64 = 0.0,
        effort: f64 = 0.0,
        company: f64 = 0.0,
        frailty: f64 = 0.0,
        gained: f64 = 0.0,
        eaten: f64 = 0.0,
        gifts: f64 = 0.0,
        /// What thinking burns, as a share of the resting rate.
        thinking: f64 = 0.0,
        genes: Genes = [0.0; N_GENES],
        unborn: Genes = [0.0; N_GENES],
        age: i32 = 0,
        team: u8 = 0,
        female: bool = false,
        uid: i32 = -1,
        /// The founder at the start of the mother's line.
        line: i32 = -1,
        mother: i32 = -1,
        father: i32 = -1,
        mother_slot: i32 = -1,
        sire: i32 = -1,
        sire_slot: i32 = -1,
        sire_generation: i32 = 0,
        generation: i32 = 0,
        children: i32 = 0,
        rest: i32 = 0,
        pregnant: i32 = 0,
        ready: bool = false,
        mate: i32 = -1,
        sick: i32 = 0,
        immune: i32 = 0,
        carried: bool = false,
        helped: i32 = -1,
        harmed: i32 = -1,
        voice: u8 = 0,
        last_action: u8 = 0,
        blocked: bool = false,
        heading: u8 = 0,
        /// Why it died this tick, or LIVING.
        died: u8 = 0,
        /// 1 + the mother's slot for a child of this tick, -1 for a founder who took a dead one's place.
        born: i32 = 0,
        /// 1 + the father's slot for whoever conceived this tick.
        conceived: i32 = 0,
        /// The look of what it ate this tick, or -1.
        ate: i8 = -1,
    }
}
