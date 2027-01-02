//! Foragers: their bodies, what they sense and what they can do.

use crate::columns::table;
use crate::constants::{ALLIES, KNOWN_PITS, NEWS, N_GENES, PLACES_KNOWN, SORTS, TRADES, TROUBLES};
use genes::Genes;

pub mod aboard;
pub mod arrival;
pub mod body;
pub mod bonds;
pub mod comfort;
pub mod company;
pub mod craft;
pub mod crowd;
pub mod dealings;
pub mod eye_for_caves;
pub mod eye_for_land;
pub mod eye_for_walls;
pub mod fishing;
pub mod icefish;
pub mod genes;
pub mod hands;
pub mod known;
pub mod livestock;
pub mod movement;
pub mod noise;
pub mod packs;
pub mod pails;
pub mod parents;
pub mod places;
pub mod regard;
pub mod senses;
pub mod shots;
pub mod swimming;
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
        /// How much of the strength is gone that keeps it afloat in deep water, from 0 to 1.
        spent: f64 = 0.0,
        /// Ticks until it surfaces from sleep, or 0 if it is awake.
        asleep: i32 = 0,
        /// Food in the hands: its look or -1, biomass, poison and bitterness.
        held_look: i8 = -1,
        held: f64 = 0.0,
        held_toxin: f64 = 0.0,
        held_bitter: f64 = 0.0,
        held_foul: f64 = 0.0,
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
        /// How sound its horn is, from 0 for none to 1.
        horn: f64 = 0.0,
        /// The tick in which it last heard an alarm and in which that was news, how loud it was, who sounded it, the tile that it
        /// calls to, and what is there: 0 for something, 1 for people, 2 for a hunter, 3 for a fire.
        alarm: i32 = -1000,
        alarm_new: i32 = -1000,
        alarm_loud: f32 = 0.0,
        alarm_by: i32 = -1,
        alarm_from: i32 = -1,
        alarm_what: u8 = 0,
        /// For a lookout: the tile where it sees danger, or -1, what that is, and the row of the person or the animal.
        spies: i32 = -1,
        spies_what: u8 = 0,
        spies_row: i32 = -1,
        /// The tick in which that was news to it.
        spied_at: i32 = -1000,
        /// What it sounds in this tick, 1 for a drum and 2 for a horn, and the tick in which it last did.
        sounds: u8 = 0,
        sounded: i32 = -1000,
        /// The way it faces, as a compass step, and ticks until it can shoot again.
        facing: u8 = 1,
        nocks: i32 = 0,
        /// It shot this tick, so its shield is down; it was shot this tick.
        drawn: bool = false,
        pierced: bool = false,
        /// How much of a load it carries, whether that is stone, how far it has come with a piece of
        /// work, and the tile that the work is on, or -1.
        load: f64 = 0.0,
        /// Whose the load is, see `Whose::code`: 0 is its own.
        load_whose: i32 = 0,
        rock: bool = false,
        /// The stone is ore; and how far it is smelted, or the stone cut into blocks, from 0 to 1.
        ore: bool = false,
        /// Or neither, but earth.
        earth: bool = false,
        /// Or charcoal: then `rock` is not set, since it is light.
        coal: bool = false,
        cut: f64 = 0.0,
        /// How much of the edge of its tool is iron, from 0 to 1. Points for arrows, and the share of them,
        /// and of the arrows, that are iron.
        iron: f64 = 0.0,
        points: f64 = 0.0,
        tips: f64 = 0.0,
        /// Which kind of ore from below its load is, or 0, and how many more loads of it are in its cart.
        lode: u8 = 0,
        cart: f64 = 0.0,
        /// The mine whose cart it goes with, a row of `World::lines`, or -1.
        rolls: i32 = -1,
        /// How sound its pickaxe is, how good its head, from 0 for stone to 1 for iron, and ticks that its torch still burns.
        pick: f64 = 0.0,
        pick_of: f64 = 0.0,
        torch: f64 = 0.0,
        /// The block below ground that it is in, or -1. All the while x and y are where it went in. Then the block that it
        /// faces, how far it has come on the way there, and the ore that it is after: a block, or -2 less a kind that lies
        /// at the entrance, or -1.
        below: i32 = -1,
        face: i32 = -1,
        steps_in: f64 = 0.0,
        seam: i32 = -1,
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
        /// How bad its illness is next to the usual one, where it came from, and how far fouled ground has got
        /// into it, from 0 to 1.
        fever: f64 = 1.0,
        caught: u8 = 0,
        steeped: f64 = 0.0,
        /// The row of the body that it carries, and of the one that it sees to, and the uid of that, or -1.
        bears: i32 = -1,
        buries: i32 = -1,
        buries_uid: i32 = -1,
        carried: bool = false,
        /// The uid of whoever it last chose to walk up to, or -1.
        meets: i32 = -1,
        /// The uid of the animal it last went after, or -1, and the energy it has had from milk.
        stalks: i32 = -1,
        milked: f64 = 0.0,
        /// Dung that it carries, as nutrients.
        dung: f64 = 0.0,
        /// The heap that it fetches some from for its field, a tile or -1, and the ticks before which it looks for no more dung, and for
        /// no more water.
        dung_at: i32 = -1,
        no_dung: i32 = 0,
        no_water: i32 = 0,
        /// What it has eaten and not yet given back to the ground, as nutrients.
        waste: f64 = 0.0,
        /// Hay that it carries, as the energy in it.
        hay: f64 = 0.0,
        /// How sound its bucket is, from 0 for none to 1, and how much water is in it.
        bucket: f64 = 0.0,
        pail: f64 = 0.0,
        /// Whose that bucket is, see `Whose::code`: 0 for its own; whether it is only borrowed for a fire; what it is
        /// about to do with it, a tile to pour on or one of AS_IT_IS and those after it; and where it fetches water
        /// for a fire, or -1.
        bucket_whose: i32 = 0,
        /// How sound the pack on its back is, from 0 for none to 1, the water in it, in units, and the food: see `Food`.
        pack: f64 = 0.0,
        skin: f64 = 0.0,
        pack_food: f64 = 0.0,
        pack_look: i8 = -1,
        pack_toxin: f64 = 0.0,
        pack_bitter: f64 = 0.0,
        pack_foul: f64 = 0.0,
        pack_dry: f64 = 0.0,
        /// The tick in which it began the last goal for which it has packed, as well as it could.
        packed_for: i32 = -1,
        /// Who has taken it in, a uid or -1; how many children it looks after, and how many of them are hungry; ways it has made today for the
        /// larder; whether what it is at is for a child; and until when it lets that be.
        guardian: i32 = -1,
        brood: i32 = 0,
        hungry_brood: i32 = 0,
        ways_home: i32 = 0,
        for_child: bool = false,
        lets_be: i32 = 0,
        /// For whoever watches: the home of others from which it last took food, and who last gave it some, a uid, or -1, and when.
        stole_from: i32 = -1,
        stole_at: i32 = -1,
        fed_by: i32 = -1,
        fed_at: i32 = -1,
        borrowed: bool = false,
        pail_to: i32 = -1,
        fills_at: i32 = -1,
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
        /// The full home or store at whose door it stands, where those inside hand it food and take from it what it brings, or -1.
        door: i32 = -1,
        /// It has been at the place of its goal, and from there may have to go on elsewhere.
        came: bool = false,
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
        /// The piece of work that it has set its mind on and goes back to by itself: the goal and the tile, or -1; since when; the last
        /// tick it was at it; and how often in a row it came to nothing. See world/chores.rs.
        chore: i32 = -1,
        chore_at: i32 = -1,
        chore_since: i32 = 0,
        chore_last: i32 = 0,
        chore_fails: u8 = 0,
        /// Until when it works without animals, since it couldn't get to them.
        by_hand: i32 = 0,
        /// The field that it goes back to when that is done, or -1.
        field_at: i32 = -1,
        /// The number of the job of a village that it was last at, or -1.
        had_job: i32 = -1,
        /// The rows of jobs that it has heard of, a bit for each; the number of the job that somebody has asked it to do just now,
        /// that one's uid, and the number of the last job that it was asked to do by name, or -1; whether it has something to report; and until when its village feeds it like those at work.
        heard: [i32; NEWS] = [0; NEWS],
        asked: i32 = -1,
        asked_by: i32 = -1,
        bidden: i32 = -1,
        reports: bool = false,
        fed_till: i32 = 0,
        /// Work with a number below this it has heard of, and the last tick in which it asked in the hall of its village.
        news: i32 = 0,
        inquired: i32 = -10_000,
        /// And when it last looked there for a trade to take up.
        looked: i32 = -10_000,
        /// The last tick in which it made up its own mind.
        chose: i32 = 0,
        /// The job that somebody else offered and that this is for, or -1.
        job: i32 = -1,
        /// What it carries for the goal CARRY, as a number of `Good`, and from where, see `Spot::code`: -1 for wherever
        /// it finds some.
        errand: u8 = 0,
        errand_from: i32 = -1,
        /// What it has done for its village and not had back yet, in the measure of pay. Who has most is the next to
        /// whom the village lends its hands.
        credit: f64 = 0.0,
        /// Uid of whoever it lends a hand to, or -1.
        helps: i32 = -1,
        /// The tick in which it last gave for this goal, and that in which it last forged anything.
        gave_at: i32 = -1000,
        forged_at: i32 = -1000,
        /// Somebody from outside told it to.
        ordered: bool = false,
        /// Was i sent below by its village?
        sent: bool = false,
        /// Its hours, see goals/hours.rs: the tick of the day in which they begin, how many there are, 0 for none, and after how many it has
        /// its break.
        works_from: i32 = 0,
        works_long: i32 = 0,
        rests_at: i32 = 0,
        /// It keeps watch over its village this night, and what part of the day it is for it, for whoever looks: see `NOW` there.
        on_watch: bool = false,
        part: u8 = 0,
        /// It does this for others as its trade, see goals/services.rs; the water on its yoke; and what is in its basket was cooked.
        serves: bool = false,
        /// The house whose animals it looks after just now, if that is not its own, and the home of that; and the same for what it was called away from.
        herds: i32 = -1,
        herds_at: i32 = -1,
        herds_was: i32 = -1,
        herds_was_at: i32 = -1,
        yoke: f64 = 0.0,
        cooked: bool = false,
        /// What a cook gave it to take along: how much, the energy and the poison in each bit of it; and water in its flask.
        lunch: f64 = 0.0,
        lunch_worth: f64 = 0.0,
        lunch_toxin: f64 = 0.0,
        flask: f64 = 0.0,
        /// Since when it is on the way to whom it serves, and whom it did not reach; and when somebody who serves it was last close by.
        after: i32 = 0,
        missed: i32 = -1,
        waits_at: i32 = -1000,
        /// What it could not do, where, and until when it doesn't try that again.
        failed: u8 = 255,
        failed_at: i32 = -1,
        failed_until: i32 = 0,
        /// How bad things were when it last thought about them: see goals::breaks.
        minds: u32 = 0,
        /// Which ware it is after, or 0 for any: see goals::doing.
        seeks: u8 = 0,
        /// How full its pouch is with salt, from 0 to 1.
        salt: f64 = 0.0,
        /// Clay that it carries for pots, and how far those are baked, both of 1; doses of herbs in its pouch; ticks that it has been at
        /// the side of whom it treats.
        clay: f64 = 0.0,
        baked: f64 = 0.0,
        herbs: f64 = 0.0,
        beside: i32 = 0,
        /// The share of what an illness or poison does to it that a healer keeps off, and until when.
        cared: f64 = 0.0,
        cared_until: i32 = -1,
        /// How bold, patient and careful it is, from 0 to 1.
        bold: f64 = 0.5,
        patient: f64 = 0.5,
        careful: f64 = 0.5,
        /// How much more than others it is given to each sort of goal, about -1 to 1.
        bent: [f64; SORTS] = [0.0; SORTS],
        /// How practised it is in each trade, from 0 to 1.
        practice: [f64; TRADES] = [0.0; TRADES],
        /// Its trade, or -1, when it last worked at that, and since when it goes from one piece of work to the next.
        trade: i8 = -1,
        trade_since: i32 = 0,
        worked_at: i32 = -1,
        shift: i32 = -1000,
        /// The way that its village has called it for, or -1, and since when.
        called_for: i8 = -1,
        called_at: i32 = -1,
        /// What it has been through of each of TROUBLES, from 0 to 1; where it knows each of PLACES_KNOWN, or -1; and the ways of every
        /// village that it lived in, a bit for each.
        lived: [f32; TROUBLES] = [0.0; TROUBLES],
        knows_of: [i32; PLACES_KNOWN] = [-1; PLACES_KNOWN],
        ways: i64 = 0,
        /// Ticks that it has worked for others today.
        today: i32 = 0,
        /// Weapons that it brings to where they belong: how sound the spear, the bow and the shield are, and arrows.
        bundle: [f64; 4] = [0.0; 4],
        /// What it has a gift for, from -1 to 1 for each trade, half from its parents.
        gift: [f64; TRADES] = [0.0; TRADES],
        /// Whose helper it is: uid and row, or -1; in which trade, and when they last worked together.
        master: i32 = -1,
        master_row: i32 = -1,
        learns: i32 = -1,
        together_at: i32 = 0,
        /// With whom it is trying that out, and for how many ticks it has.
        tries: i32 = -1,
        tried_for: f64 = 0.0,
        /// How people like it, from -1 to 1, and how they fear it, by those who know it.
        named: f32 = 0.0,
        dreaded: f32 = 0.0,
        /// With whom it last talked, when, about whom, by uid, and what: 1 well, 2 ill, 3 with fear.
        talks_with: i32 = -1,
        talked_at: i32 = -1000,
        told_of: i32 = -1,
        told: i32 = 0,
        /// The families it lives with beside its own, or -1.
        allies: [i32; ALLIES] = [-1; ALLIES],
        /// The row of the boat that it is in, or -1; the number of the one that it wants to use, or -1, and the
        /// tile where it wants to go ashore, or -1.
        boat: i32 = -1,
        /// Salt on the food in its hands, in pouches.
        brine: f64 = 0.0,
        vessel: i32 = -1,
        ashore: i32 = -1,
        /// It carries a barrel, in both arms, with whatever food it holds in it.
        cask: bool = false,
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
        /// Where it saw wild cattle last, a tile or -1, and when.
        herd_at: i32 = -1,
        herd_seen: i32 = -100_000,
        /// The plan by which it moves a herd with others, a row of `plans`, or how the last one ended; and the tick before which
        /// it calls nobody again.
        plan: i32 = -1,
        no_drive: i32 = 0,
        /// The attack that it takes part in, a row of `attacks`, or how the last one ended: see src/attack.
        attack: i32 = -1,
        /// When it last heard somebody near cry out because an animal was coming at them.
        cried_at: i32 = -1000,
        /// What it was called away from and means to go on with, and since when.
        unfinished: u8 = 0,
        left_it: i32 = 0,
        /// The team that it leads, a row of `teams`, and the tile that its plow makes for: -1 for none.
        leads: i32 = -1,
        furrow: i32 = -1,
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
