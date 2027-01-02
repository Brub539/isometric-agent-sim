//! How one person judges what its village should open next. It weighs the troubles that it sees in the people it knows, more
//! heavily those that it has been through itself, thinks only of places that it has seen or heard of, and leans to what suits
//! its character and its trade. So two people in the same place can choose differently, and each can say why.

use crate::constants::*;
use crate::simulation::World;

/// What made the difference to what anybody would have chosen.
pub const BY_NEED: i32 = 0;
pub const BY_BOLDNESS: i32 = 1;
pub const BY_PATIENCE: i32 = 2;
pub const BY_CARE: i32 = 3;
pub const BY_PAST: i32 = 4;
pub const BY_TRADE: i32 = 5;
pub const BY_ADVICE: i32 = 6;
/// A trouble so great that it could not wait for what the village was saving for.
pub const BY_PRESSING: i32 = 7;
/// Added to the first three where it was having little of it that made the difference.
pub const LESS: i32 = 10;

/// Which parts of a person come into its judgement: bold, patient, careful, past, trade.
pub type Person = [bool; 5];
pub const WHOLE_PERSON: Person = [true; 5];
pub const ANYBODY: Person = [false; 5];

/// What is seen of each trouble in most villages [counted]: so much weighs as a half.
const USUAL: [f64; TROUBLES] = [0.12, 0.9, 0.23, 0.57, 0.5, 0.36, 0.35, 0.15, 0.53, 0.22];
/// The same counted again where villages pay for what they open, over four years, with the animals and the center of today.
const USUAL_NOW: [f64; TROUBLES] = [0.11, 0.89, 0.26, 0.55, 0.49, 0.42, 0.39, 0.06, 0.37, 0.27];

impl World {
    /// How i sees the troubles of village v, each from 0 to 1: by those of its people whom it knows.
    pub fn troubles_seen(&self, i: usize, v: usize) -> [f64; TROUBLES] {
        let a = &self.agents;
        let knows = |j: usize| {
            j == i || a.house[j] == a.house[i] || self.knows(i, j) >= STILL_TRUSTS * KNOWN
        };
        let all: Vec<usize> = (0..a.len())
            .filter(|&j| {
                a.energy[j] > 0.0 && a.age[j] >= ADULT && a.village[j] == v as i32 && knows(j)
            })
            .collect();
        let n = all.len().max(1) as f64;
        let share = |f: &dyn Fn(usize) -> f64| all.iter().map(|&j| f(j)).sum::<f64>() / n;
        let of = |is: bool| is as u8 as f64;
        let went_through =
            |c: usize| 0.5 * a.lived[i][c] as f64 + 0.5 * share(&|j| a.lived[j][c] as f64);
        let at = self.villages.tile[v] as usize;
        let mut raw = [0.0; TROUBLES];
        raw[T_HUNGER] = share(&|j| of(a.energy[j] + a.broth[j] < 0.5 * a.cap[j]));
        raw[T_EMPTY] =
            1.0 - (self.stored(v) / (2.0 * self.villages.people[v].max(1) as f64)).min(1.0);
        raw[T_SPOILS] = (self.stored(v) / self.room_for_food(at)).min(1.0) + went_through(T_SPOILS);
        raw[T_TOIL] = share(&|j| of(a.chore[j] == TEND as i32 || a.goal[j] == TEND));
        raw[T_BLUNT] =
            share(&|j| of(a.iron[j] * a.tool[j] < 0.3) * (0.3 + a.lived[j][T_BLUNT] as f64));
        raw[T_ROBBERS] = went_through(T_ROBBERS);
        raw[T_BEASTS] = went_through(T_BEASTS);
        raw[T_FIRES] = went_through(T_FIRES);
        raw[T_ROOFS] =
            share(&|j| of(usize::try_from(a.home[j]).ok().is_none_or(|t| self.roof(t) < HUT)));
        raw[T_SICK] = went_through(T_SICK);
        raw
    }

    /// The same next to what most villages have: a half is as usual, and it comes up to 1 the more there is of it.
    pub fn troubles_weighed(&self, i: usize, v: usize) -> [f64; TROUBLES] {
        let seen = self.troubles_seen(i, v);
        let usual = if self.pays_for_steps() { USUAL_NOW } else { USUAL };
        std::array::from_fn(|c| seen[c] / (seen[c] + usual[c]))
    }

    /// Does i know of what this way needs, near enough to the store of village v? From 0 for no to 1 for close by.
    pub(super) fn knows_a_place(&self, i: usize, v: usize, k: usize) -> f64 {
        let Some(what) = OPENINGS[k].near else { return 1.0 };
        let at = self.villages.tile[v] as usize;
        let Ok(t) = usize::try_from(self.agents.knows_of[i][what]) else { return 0.0 };
        // Ore has to be so near that a smith can live off it.
        if what == ORE_SEEN && self.map.vein[at] < 0 {
            return 0.0;
        }
        // Nor is a cave of use that holds nothing they want.
        if what == CAVE_SEEN && self.what_to_dig(v).is_none() {
            return 0.0;
        }
        let far = (self.apart(at, t) as f64).sqrt() / VILLAGE_REACH;
        if far > 1.0 {
            0.0
        } else {
            1.0 - 0.4 * far
        }
    }

    /// What opening way k is worth to village v in the eyes of i, and the trouble that it is mostly for.
    fn worth_of(
        &self,
        i: usize,
        v: usize,
        k: usize,
        seen: &[f64; TROUBLES],
        hungry: f64,
        who: Person,
    ) -> (f64, usize) {
        let (a, way) = (&self.agents, &OPENINGS[k]);
        let mut most = (0.0, way.helps[0].0);
        let mut sum = 0.0;
        for &(c, much) in way.helps {
            let past = if who[3] { WENT_THROUGH * a.lived[i][c] as f64 } else { 0.0 };
            let part = much * seen[c] * (1.0 + past);
            sum += part;
            if part > most.0 {
                most = (part, c);
            }
        }
        // Where there can be no more of something and people are in need of it, what raises that limit is worth more.
        let (more, c) = self.raises_a_limit(v, k, seen);
        sum += more;
        if more > most.0 {
            most = (more, c);
        }
        let traits = [a.bold[i], a.patient[i], a.careful[i]];
        let leans: f64 =
            (0..3).filter(|&n| who[n]).map(|n| way.leans[n] * 2.0 * (traits[n] - 0.5)).sum();
        let trade = if who[4] { OWN_TRADE * a.practice[i][way.trade] } else { 0.0 };
        (
            sum * (LEANING * leans).exp() * (1.0 + trade) * self.knows_a_place(i, v, k)
                / (1.0 + A_LOAD_COSTS * hungry * self.loads_a_head(v, k)),
            most.1,
        )
    }

    /// How much it helps that step k lets village v have more of something that it has as much of as it may, and against which trouble.
    fn raises_a_limit(&self, v: usize, k: usize, seen: &[f64; TROUBLES]) -> (f64, usize) {
        let mut best = (0.0, LIMIT_HURTS[0].1);
        if !(self.places.on && self.places.earned) {
            return best;
        }
        for &(kind, trouble) in &LIMIT_HURTS {
            let (limit, part) = (&self.places.limits[kind], OPENINGS[k].part);
            let mut adds = limit.adds[k] as f64 + part.map_or(0.0, |p| limit.adds[room(p)] as f64);
            if kind == OF_HOMES && self.has_centers {
                adds = part.map_or(0.0, |p| self.facts[PARTS_OF_CENTER[p as usize].homes]);
            }
            let (has, may) =
                (self.villages.has[v][kind] as f64, self.villages.may_have[v][kind] as f64);
            let beds = if kind == OF_FIELDS { BEDS_OF_A_FIELD as f64 } else { 1.0 };
            // A village that has none yet, or was not counted yet, is at no limit.
            let full = has > 0.0 && has >= AT_THE_LIMIT * may * beds;
            // Nobody has to starve first to see that too many live off each field.
            let felt = if kind == OF_FIELDS {
                let each = self.villages.people[v] as f64 * BEDS_OF_A_FIELD as f64 / has.max(1.0);
                seen[trouble].max((each / A_FIELD_FEEDS - 1.0).clamp(0.0, 1.0))
            } else {
                seen[trouble]
            };
            let worth = RAISES_A_LIMIT * felt * (adds / may.max(1.0)).min(1.0);
            if full && worth > best.0 {
                best = (worth, trouble);
            }
        }
        best
    }

    /// Loads that the buildings of way k still take, for each grown person of village v: whoever carries them gets no food meanwhile.
    fn loads_a_head(&self, v: usize, k: usize) -> f64 {
        let lacks = |&c: &usize| {
            self.core_of(v, c).map_or(self.loads_of(c), |h| self.lacks_loads(h)).iter().sum::<f64>()
        };
        let part = OPENINGS[k].part.map_or(0.0, |part| self.part_takes(part).iter().sum());
        (part + OPENINGS[k].cores.iter().map(lacks).sum::<f64>())
            / self.villages.grown[v].max(1) as f64
    }

    /// Which share of the people whom i knows in village v are hungry.
    pub fn hungry_seen(&self, i: usize, v: usize) -> f64 {
        self.troubles_seen(i, v)[T_HUNGER]
    }

    /// What i would have village v open next, of the ways in `of`: each with what it is worth to it.
    pub fn judges(
        &self,
        i: usize,
        v: usize,
        of: &[usize],
        who: Person,
    ) -> Vec<(usize, f64, usize)> {
        let (seen, hungry) = (self.troubles_weighed(i, v), self.hungry_seen(i, v));
        of.iter()
            .map(|&k| (k, self.worth_of(i, v, k, &seen, hungry, who)))
            .map(|(k, (worth, c))| (k, worth, c))
            .collect()
    }

    /// The ways that village v may open at its stage and has not, and that it has not tried in vain.
    pub fn ways_left(&self, v: usize) -> Vec<usize> {
        (0..N_OPENINGS)
            .filter(|&k| self.points || k < FIRST_OPENINGS)
            .filter(|&k| self.is_there(k))
            .filter(|&k| (self.villages.ways[v] | self.villages.in_vain[v]) >> k & 1 == 0)
            .filter(|&k| k != HERBS_WAY || self.has_way(v, HEALER_WAY))
            .filter(|&k| self.opens_way(v, k))
            .collect()
    }

    /// What i would open next if it had to choose alone, seen as this much of a person.
    pub fn would_choose(&self, i: usize, v: usize, who: Person) -> Option<usize> {
        let all = self.judges(i, v, &self.ways_left(v), who);
        all.into_iter()
            .filter(|c| c.1 > 0.0)
            .max_by(|p, q| p.1.total_cmp(&q.1).then(q.0.cmp(&p.0)))
            .map(|c| c.0)
    }

    /// The judgement of the head planner i after it has heard the others, each on its side.
    pub(super) fn advised(
        &self,
        i: usize,
        v: usize,
        own: &[(usize, f64, usize)],
        who: Person,
    ) -> Vec<(usize, f64, usize)> {
        let mut all = own.to_vec();
        for (k, worth, c) in all.iter_mut() {
            let Some(j) =
                self.row_of(self.villages.seats[v][OPENINGS[*k].asks]).filter(|&j| j != i)
            else {
                continue;
            };
            let (_, theirs, of) = self.judges(j, v, &[*k], who)[0];
            let heeds = TAKES_ADVICE * (0.3 + self.follows_word_of(i, j) as f64).clamp(0.0, 1.0);
            if heeds * theirs > (1.0 - heeds) * *worth {
                *c = of;
            }
            *worth = (1.0 - heeds) * *worth + heeds * theirs;
        }
        all
    }

    /// What its head planner i would open next with the advice of the others, and why: the way, what it is worth, and the
    /// three numbers of `villages.why`.
    pub fn weighs(&self, i: usize, v: usize) -> Option<(usize, f64, [i32; 3])> {
        let left = self.ways_left(v);
        let best = |all: &[(usize, f64, usize)]| {
            all.iter().copied().max_by(|p, q| p.1.total_cmp(&q.1).then(q.0.cmp(&p.0)))
        };
        let who = if self.by_person { WHOLE_PERSON } else { ANYBODY };
        let own = self.judges(i, v, &left, who);
        let all = self.advised(i, v, &own, who);
        let (k, worth, trouble) = best(&all).filter(|b| b.1 > 0.0)?;
        // What made the difference: that without which another way would have been best.
        let mut made = BY_NEED;
        if best(&own).is_none_or(|b| b.0 != k) {
            made = BY_ADVICE;
        } else if self.by_person {
            let without = |n: usize| {
                let mut who = WHOLE_PERSON;
                who[n] = false;
                best(&self.judges(i, v, &left, who)).is_some_and(|b| b.0 != k)
            };
            if best(&self.judges(i, v, &left, ANYBODY)).is_some_and(|b| b.0 != k) {
                let traits = [self.agents.bold[i], self.agents.patient[i], self.agents.careful[i]];
                let less =
                    |n: usize| if traits.get(n).is_some_and(|&t| t < 0.5) { LESS } else { 0 };
                made = (0..5)
                    .find(|&n| without(n))
                    .map_or(BY_NEED, |n| n as i32 + BY_BOLDNESS + less(n));
            }
        }
        Some((k, worth, [trouble as i32, made, self.agents.uid[i]]))
    }
}
