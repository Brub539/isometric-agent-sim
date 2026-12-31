//! Foragers: their bodies, what they sense and what they can do.

use crate::columns::table;
use crate::constants::{ALLIES, KNOWN_PITS, N_GENES, SORTS, TRADES};
use genes::Genes;

pub mod arrival;
pub mod body;
pub mod comfort;
pub mod company;
pub mod craft;
pub mod crowd;
pub mod dealings;
pub mod eye_for_land;
pub mod eye_for_walls;
pub mod genes;
pub mod hands;
pub mod known;
pub mod livestock;
pub mod movement;
pub mod noise;
pub mod pails;
pub mod parents;
pub mod places;
pub mod senses;
pub mod shots;
pub mod views;
pub mod weapons;

table! {
    /// Everyone, one row each. A row without energy is empty, and the next child may get it.
    Agents {
        x: f64 = 0.0,
        y: f64 = 0.0,
        energy: f64 = 0.0,
        /// Most energy this body can store.
        cap: f64 = 1.0,
        mass: f64 = 0.0,
        water: f64 = 0.0,
        /// Core temperature, C.
        core: f64 = 37.0,
        gut: f64 = 0.0,
        /// Energy in what the gut holds.
        broth: f64 = 0.0,
        /// Wounds: at 1 a body dies.
        hurt: f64 = 0.0,
        /// Wounds at the start of this tick.
        felt: f64 = 0.0,
        poison: f64 = 0.0,
        tired: f64 = 0.0,
        /// How wet its skin is, from 0 to 1.
        soaked: f64 = 0.0,
        /// Ticks until it surfaces from sleep, or 0 if it is awake.
        asleep: i32 = 0,
        /// Food in the hands: its look or -1, biomass, poison and bitterness.
        held_look: i8 = -1,
        held: f64 = 0.0,
        held_toxin: f64 = 0.0,
        held_bitter: f64 = 0.0,
        /// Whose that is, see `Whose::code`: 0 for its own, or else whoever it was taken from.
        held_whose: i32 = 0,
        /// The share of what it holds that is dry grain.
        held_dry: f64 = 0.0,
        /// Sharpness of its stone tool, from 0 to 1.
        tool: f64 = 0.0,
        /// How sound its spear, bow and shield are, from 0 for none to 1, and its arrows.
        spear: f64 = 0.0,
        bow: f64 = 0.0,
        shield: f64 = 0.0,
        arrows: f64 = 0.0,
        /// The way it faces, as a compass step, and ticks until it can shoot again.
        facing: u8 = 1,
        nocks: i32 = 0,
        /// It shot this tick, so its shield is down; it was shot this tick.
        drawn: bool = false,
        pierced: bool = false,
        /// How much of a load it carries, whether that is stone, how far it has come with a piece of
        /// work, and the tile that the work is on, or -1.
        load: f64 = 0.0,
        rock: bool = false,
        /// The stone is ore; and how far it is smelted, or the stone cut into blocks, from 0 to 1.
        ore: bool = false,
        /// Or neither, but earth.
        earth: bool = false,
        cut: f64 = 0.0,
        /// How much of the edge of its tool is iron, from 0 to 1. Points for arrows, and the share of them,
        /// and of the arrows, that are iron.
        iron: f64 = 0.0,
        points: f64 = 0.0,
        tips: f64 = 0.0,
        laid: f64 = 0.0,
        aims: i32 = -1,
        /// What it tastes this tick.
        bitter: f64 = 0.0,
        sweet: f64 = 0.0,
        moved: f64 = 0.0,
        /// From 0 to 1, how much its company calms and warms it.
        company: f64 = 0.0,
        /// Odds a tick of dying of old age.
        frailty: f64 = 0.0,
        /// Energy taken in over its life.
        eaten: f64 = 0.0,
        /// Biomass of plants taken in over its life, and the part of it that somebody had tended.
        picked: f64 = 0.0,
        crops: f64 = 0.0,
        /// Biomass given away over its life.
        gifts: f64 = 0.0,
        /// What thinking burns, as a share of the resting rate.
        thinking: f64 = 0.0,
        genes: Genes = [0.0; N_GENES],
        unborn: Genes = [0.0; N_GENES],
        age: i32 = 0,
        female: bool = false,
        uid: i32 = -1,
        /// The founder at the start of the mother's line.
        line: i32 = -1,
        /// The family it lives with: parents and children, or whoever else has moved in together. Those who
        /// found a home of their own while the old one goes on begin a new one.
        house: i32 = -1,
        /// The row of the village it belongs to, or -1.
        village: i32 = -1,
        /// Biomass that a village owes it for work, and which; what it has drawn as a ration today; and what it
        /// has brought to stores over its life.
        owed: f64 = 0.0,
        owed_by: i32 = -1,
        drew: f64 = 0.0,
        given: f64 = 0.0,
        /// What it gets for a piece or a shift of the job that it is at, what it has earned over its life, and the
        /// tick in which it last earned anything.
        wage: f64 = 0.0,
        earned: f64 = 0.0,
        earned_at: i32 = -1000,
        mother: i32 = -1,
        father: i32 = -1,
        mother_row: i32 = -1,
        father_row: i32 = -1,
        /// Tiles where it knows of buried food, or -1.
        pits: [i32; KNOWN_PITS] = [-1; KNOWN_PITS],
        /// The tick in which it was last struck, and in which it last struck somebody, and whom.
        hit_at: i32 = -1000,
        hits_at: i32 = -1000,
        hits: i32 = -1,
        /// When it last took what grows on the land of others, and where.
        took_at: i32 = -1000,
        took: i32 = -1,
        /// Who it saw at that just now, by uid, on its own land, and how plainly the land is its own.
        robbed_by: i32 = -1,
        robbed_of: f32 = 0.0,
        /// When it last saw that, and whether that was news to it.
        robbed_at: i32 = -1000,
        vexed: bool = false,
        /// The tile of its home, or -1.
        home: i32 = -1,
        sire: i32 = -1,
        sire_row: i32 = -1,
        /// Counted along the mother's line.
        generation: i32 = 0,
        children: i32 = 0,
        rest: i32 = 0,
        pregnant: i32 = 0,
        ready: bool = false,
        /// Ticks for which it still wants a child.
        wants: i32 = 0,
        /// The nearest possible partner, or -1.
        mate: i32 = -1,
        sick: i32 = 0,
        immune: i32 = 0,
        carried: bool = false,
        /// The uid of whoever it last chose to walk up to, or -1.
        meets: i32 = -1,
        /// The uid of the animal it last went after, or -1, and the energy it has had from milk.
        stalks: i32 = -1,
        milked: f64 = 0.0,
        /// Dung that it carries, as nutrients.
        dung: f64 = 0.0,
        /// How sound its bucket is, from 0 for none to 1, and how much water is in it.
        bucket: f64 = 0.0,
        pail: f64 = 0.0,
        /// It carries a shoot to plant.
        shoot: bool = false,
        /// Who gave to it, and who struck it, this tick: a uid or -1.
        helped: i32 = -1,
        harmed: i32 = -1,
        /// Whom it last heard: uid and row, in which tick, and how loud that was.
        hears: i32 = -1,
        hears_row: i32 = -1,
        heard_at: i32 = -1000,
        heard_level: f32 = 0.0,
        last_action: u8 = 0,
        /// What it is at (see constants/goals.rs), the tile that is about, and the uid and row of whoever it is
        /// about, or -1.
        goal: u8 = 0,
        goal_at: i32 = -1,
        goal_who: i32 = -1,
        goal_row: i32 = -1,
        /// The tick in which it set out for this, that in which it last thought about it, and why it did.
        goal_since: i32 = 0,
        goal_asked: i32 = 0,
        /// The last tick in which it thought about it or got on with it.
        got_on: i32 = 0,
        goal_why: u8 = 0,
        /// How things stood when it began, to tell when it is done.
        goal_had: f64 = 0.0,
        /// Where it goes on the way there, or -1, and what it does there now: see goals::doing.
        goal_to: i32 = -1,
        goal_step: u8 = 0,
        /// Ticks of work it has done for it, and ticks in a row in which something was in its way.
        goal_did: i32 = 0,
        bumps: u8 = 0,
        /// The tile that it goes to first because something is in its way, or -1.
        detour: i32 = -1,
        /// The rock that it wants to work at, as it knew it when it set out, or -1; and what it wants to make: 0
        /// for whatever the material gives, else 1 and up in the order of `Craft`.
        mine: i32 = -1,
        makes: u8 = 0,
        /// The tile where a place is kept for it, or that plus the size of the island for one around the fire there, or
        /// -1; which one it is; and until when it is kept. See world/limits.rs.
        spot: i32 = -1,
        spot_no: u8 = 0,
        spot_till: i32 = 0,
        /// The job that somebody else offered and that this is for, or -1.
        job: i32 = -1,
        /// Uid of whoever it lends a hand to, or -1.
        helps: i32 = -1,
        /// The tick in which it last gave for this goal, and that in which it last forged anything.
        gave_at: i32 = -1000,
        forged_at: i32 = -1000,
        /// Somebody from outside told it to.
        ordered: bool = false,
        /// What it could not do, where, and until when it doesn't try that again.
        failed: u8 = 255,
        failed_at: i32 = -1,
        failed_until: i32 = 0,
        /// How bad things were when it last thought about them: see goals::breaks.
        minds: u32 = 0,
        /// Which ware it is after, or 0 for any: see goals::doing.
        seeks: u8 = 0,
        /// How bold, patient and careful it is, from 0 to 1.
        bold: f64 = 0.5,
        patient: f64 = 0.5,
        careful: f64 = 0.5,
        /// How much more than others it is given to each sort of goal, about -1 to 1.
        bent: [f64; SORTS] = [0.0; SORTS],
        /// How practised it is in each trade, from 0 to 1.
        practice: [f64; TRADES] = [0.0; TRADES],
        /// The families it lives with beside its own, or -1.
        allies: [i32; ALLIES] = [-1; ALLIES],
        /// It did what it tried to do.
        worked: bool = false,
        blocked: bool = false,
        /// Ticks for which it has been climbing what is in its way.
        climbed: f64 = 0.0,
        /// The tile it climbs to, and the ticks that takes; and the levels that it fell or jumped down this tick.
        climbs_to: i32 = -1,
        climbs_for: f64 = 0.0,
        fell: f64 = 0.0,
        /// Where it is about to set up a ladder, as four times a tile plus a side of it, or -1; and when it last looked for
        /// such a place.
        rungs_at: i32 = -1,
        looked_round: i32 = -1000,
        /// Why it died this tick, or LIVING.
        died: u8 = 0,
        /// 1 + the mother's row for a child of this tick.
        born: i32 = 0,
        /// 1 + the father's row for whoever conceived this tick.
        conceived: i32 = 0,
        /// The look of what it ate this tick, or -1.
        ate: i8 = -1,
    }
}
