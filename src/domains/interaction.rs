//! Who meets whom outside the home, at one shared meeting place, and how it goes.
//! People mostly see those they already have ties with, and sometimes someone new.
//! Meetings go better between similar people and where there is trust.
//!
//! With "sex_per_week" above 0, adult couples also have sex, and demography then needs
//! it for a pregnancy. A stronger sex drive (from personality) makes it more frequent.
//! Writes the city value "sex_modelled".
//!
//! Gossip: after a good meeting one may tell the other about someone they know, and that
//! person's "reputation" (-1 to 1, one figure for the whole town) moves towards the
//! teller's trust in them. Reputation then helps or hurts their meetings.
//! Conflict: a bad meeting may leave a quarrel, which makes the next ones worse until it
//! is made up; police or those in office help settle it.
//!
//! Not modelled yet: what each person believes of each other, rumours that are false,
//! theft, feuds between families or groups, mediation by courts.
//!
//! Stub, not implemented (from LiveTown's rules): people pass on what they themselves saw, and
//! a listener believes it according to trust in the teller and in the person described. Some
//! rumours are lies, and the liar can be found out.
//!
//! Future ideas:
//! - several meeting places chosen by taste;
//! - favours, debts of gratitude and reciprocity;
//! - rumours that change as they pass.

use crate::domains::common::drawn_to;
use crate::domains::common::{Bond, BondLink, TieLink};
use crate::domains::vocabulary::{BONDS, REGARD, TIES};
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

/// Each person's lasting temperament, from 0 to 1.
pub const TEMPERAMENT: u64 = 14;
const NEW_OR_KNOWN: u64 = 15;
const WHOM: u64 = 16;
const OUTCOME: u64 = 17;
const SEX: u64 = 99;
const GOSSIP: u64 = 170;
const QUARREL: u64 = 172;
const SETTLE: u64 = 173;
/// Room in the stream numbers for several meetings a day.
const PER_MEETING: u64 = 10;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    meetings_per_day: u64, // meetings each person seeks
    from_age: f64,
    meet_new: f64,       // chance that a meeting is with anyone, not someone known
    good_base: f64,      // chance a meeting goes well between average strangers
    similarity_effect: f64,
    trust_effect: f64,
    /// Added for how much the first thinks of the second. Needs motivation.
    #[serde(default)]
    feeling_effect: f64,
    /// Added for two agreeable people, taken for sadistic ones. Needs personality.
    #[serde(default)]
    agreeableness_effect: f64,
    /// How often an average couple has sex. 0 leaves it out.
    #[serde(default)]
    sex_per_week: f64,
    /// Chance that a good meeting includes talk about a third person.
    #[serde(default)]
    gossip_per_meeting: f64,
    #[serde(default)]
    reputation_effect: f64,
    /// Chance that a bad meeting starts a quarrel.
    #[serde(default)]
    quarrel_chance: f64,
}

pub struct Interaction {
    set: Settings,
    age_value: Id,
    agreeableness: Id,
    sadism: Id,
    drive: Id,
    pull: Id,
    gender: Id,
    modelled: Id,
    acts: u32,
    reputation: Id,
    officers: Id,
    activity: Id,
    quarrels: std::collections::BTreeSet<(usize, usize)>,
    gossips: u32,
}

impl Interaction {
    pub fn new(set: Settings) -> Self {
        Interaction { set, age_value: 0, agreeableness: 0, sadism: 0, drive: 0, pull: 0, gender: 0, modelled: 0, acts: 0, reputation: 0, officers: 0, activity: 0, quarrels: Default::default(), gossips: 0 }
    }
}

impl Domain for Interaction {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        world.reads_relation(TIES);
        world.reads_relation(REGARD);
        world.reads_relation(BONDS);
        self.age_value = world.writes("meeting_from_age");
        self.agreeableness = world.reads("agreeableness");
        self.sadism = world.reads("sadism");
        self.drive = world.reads("sex_drive");
        self.pull = world.reads("attraction_sexual");
        self.gender = world.reads("gender");
        self.modelled = world.writes("sex_modelled");
        self.reputation = world.writes("reputation");
        self.officers = world.reads("police_officers");
        self.activity = world.reads("activity");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        out.set_city(self.age_value, self.set.from_age);
        // Yesterday's meetings: talk about others, and quarrels begun.
        let mut standing: Vec<f64> = (0..world.people.len()).map(|i| world.of(self.reputation, i)).collect();
        for (at, c) in world.contacts.iter().enumerate() {
            let roll = |what: u64| rng.draw(what + 100 * at as u64, c.a, world.day);
            if c.good && self.set.gossip_per_meeting > 0.0 && roll(GOSSIP) < self.set.gossip_per_meeting && !world.links(TIES, c.a).is_empty() {
                let about = world.links(TIES, c.a)[(roll(GOSSIP + 1) * world.links(TIES, c.a).len() as f64) as usize];
                if about.other != c.b && world.people[about.other].alive {
                    standing[about.other] += 0.05 * (2.0 * about.trust() - 1.0 - standing[about.other]);
                    self.gossips += 1;
                }
            }
            if !c.good && self.set.quarrel_chance > 0.0 && roll(QUARREL) < self.set.quarrel_chance {
                self.quarrels.insert((c.a.min(c.b), c.a.max(c.b)));
            }
        }
        // Quarrels are made up in time, sooner where someone keeps the peace.
        let settle = if world.city(self.officers) > 0.0 { 1.0 / 30.0 } else { 1.0 / 90.0 };
        self.quarrels.retain(|&(a, b)| world.people[a].alive && world.people[b].alive && rng.draw(SETTLE + 1000 * b as u64, a, world.day) >= settle);
        if self.set.gossip_per_meeting > 0.0 {
            for i in world.living() {
                out.set_person(self.reputation, i, standing[i]);
            }
        }
        if self.set.sex_per_week > 0.0 {
            out.set_city(self.modelled, 1.0);
            // A drive never set counts as average.
            let drive = |i: usize| Some(world.of(self.drive, i)).filter(|&d| d > 0.0).unwrap_or(0.5);
            for a in world.living() {
                for link in world.links(BONDS, a) {
                    let (b, bond) = (link.other, link.bond());
                    let wanted = drawn_to(world, self.pull, self.gender, a, b) && drawn_to(world, self.pull, self.gender, b, a);
                    if bond == Bond::Dating || !wanted || b < a || !world.people[b].alive || world.age(a) < 18.0 || world.age(b) < 18.0 {
                        continue;
                    }
                    // Someone with several lovers divides their time.
                    let several = world.links(BONDS, a).len().max(world.links(BONDS, b).len()) as f64;
                    let chance = self.set.sex_per_week / 7.0 * (drive(a) + drive(b)) / several;
                    if rng.draw(SEX + 1000 * b as u64, a, world.day) < chance {
                        out.sex(a, b);
                        self.acts += 1;
                    }
                }
            }
        }
        let around: Vec<usize> = world.living().filter(|&i| world.age(i) >= self.set.from_age).collect();
        if around.len() < 2 {
            return;
        }
        for (position, &a) in around.iter().enumerate() {
            let more = if world.of(self.activity, a) == 3.0 { 2 } else { 0 };
            for m in 0..(self.set.meetings_per_day + more).min(PER_MEETING) {
                let stream = |s: u64| s + 100 * m;
                let ties = world.links(TIES, a);
                let total: f64 = ties.iter().map(|t| t.strength()).sum();
                let b = if total <= 0.0 || rng.draw(stream(NEW_OR_KNOWN), a, world.day) < self.set.meet_new {
                    // Anyone else.
                    let mut k = (rng.draw(stream(WHOM), a, world.day) * (around.len() - 1) as f64) as usize;
                    if k >= position {
                        k += 1;
                    }
                    around[k]
                } else {
                    // Someone known, in proportion to the strength of the tie.
                    let mut left = rng.draw(stream(WHOM), a, world.day) * total;
                    let mut chosen = ties[ties.len() - 1].other;
                    for t in ties {
                        left -= t.strength();
                        if left <= 0.0 {
                            chosen = t.other;
                            break;
                        }
                    }
                    chosen
                };
                if !world.people[b].alive {
                    continue;
                }
                let trust = ties.iter().find(|t| t.other == b).map_or(0.5, |t| t.trust());
                let apart = (rng.draw(TEMPERAMENT, a, 0) - rng.draw(TEMPERAMENT, b, 0)).abs();
                // Two random temperaments are a third apart on average.
                let pair = |id: Id| (world.of(id, a) + world.of(id, b)) / 2.0;
                let kindly = pair(self.agreeableness);
                let manner = if kindly > 0.0 { kindly - 0.5 - 0.5 * (pair(self.sadism) - 1.0 / 3.0) } else { 0.0 };
                let good = self.set.good_base
                    + self.set.feeling_effect * world.link_to(REGARD, a, b)
                    + self.set.reputation_effect * world.of(self.reputation, b)
                    - if self.quarrels.contains(&(a.min(b), a.max(b))) { 0.3 } else { 0.0 }
                    + self.set.agreeableness_effect * manner
                    + self.set.similarity_effect * (1.0 / 3.0 - apart)
                    + self.set.trust_effect * (trust - 0.5);
                out.meet(a, b, rng.draw(stream(OUTCOME), a, world.day) < good);
            }
        }
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("sex_acts".into(), self.acts as f64));
        out.push(("gossip".into(), self.gossips as f64));
        out.push(("quarrels".into(), self.quarrels.len() as f64));
        self.gossips = 0;
        self.acts = 0;
    }
}

/// Level 0: how many people each one seeks out in a day. Most meetings go well.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};
    const WHOM: u64 = 16;
    const HOW: u64 = 17;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        meetings_per_day: u64,
    }

    pub struct Level0 {
        set: Settings,
        activity: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, activity: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.activity = world.reads("activity");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let around: Vec<usize> = world.living().filter(|&i| world.age(i) >= 5.0).collect();
            for (n, &a) in around.iter().enumerate() {
                let more = if world.of(self.activity, a) == 3.0 { 2 } else { 0 };
                for m in 0..(self.set.meetings_per_day + more).min(10) {
                    if around.len() < 2 {
                        break;
                    }
                    let mut k = (rng.draw(WHOM + 100 * m, a, world.day) * (around.len() - 1) as f64) as usize;
                    if k >= n {
                        k += 1;
                    }
                    out.meet(a, around[k], rng.draw(HOW + 100 * m, a, world.day) < 0.7);
                }
            }
        }
    }
}
