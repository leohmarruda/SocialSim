//! Values: who means to break the fishing quota. Used with law level 2, which only enforces.
//!
//! People are of three kinds (Fischbacher, Gächter and Fehr 2001, from a summary only):
//! free riders, conditional cooperators who do as others do, and the principled, the rest.
//! Talking helps (Janssen and others 2010, from a summary only): at meetings the town
//! rebuilds trust, which holds conditional cooperators to the rule.
//! Being likely to be caught deters more than a harsh penalty (Nagin, criminal justice).
//! See research/behaviour-sources.md. All strengths below are still guesses.
//!
//! Future ideas:
//! - values passed from parents and changed by experience;
//! - fairness: restraint falls when others are seen to gain unfairly;
//! - concern for the future as its own trait.

use crate::domains::common::chooses;
use crate::domains::common::TieLink;
use crate::domains::vocabulary::TIES;
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const KIND: u64 = 12;
const CHEAT: u64 = 13;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    free_rider_share: f64,
    conditional_share: f64,
    temptation: f64,      // daily chance that a free rider cheats
    contagion: f64,       // chance a conditional cooperator cheats when everyone else does
    hunger_push: f64,     // added for anyone who went without food
    certainty_effect: f64, // removed per unit of chance of being caught
    severity_effect: f64, // removed for a ban of 30 days or more
    meeting_every_days: u32, // 0 means the town never meets
    meeting_effect: f64,  // share of conditional cheating that full trust prevents
    #[serde(default)]
    follow: Follow,
    /// Removed for someone with many ties, whose opinion is at stake. Needs relationships.
    #[serde(default)]
    censure_effect: f64,
    /// Removed for the wholly devout. Needs beliefs.
    #[serde(default)]
    devotion_effect: f64,
    /// Added per unit of greed and dark traits over conscience and agreeableness.
    /// Needs personality.
    #[serde(default)]
    character_effect: f64,
}

/// Whose behaviour conditional cooperators copy.
#[derive(Deserialize, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Follow {
    /// Everyone who fished yesterday.
    #[default]
    Town,
    /// Those they have ties with, weighted by strength.
    Ties,
}

pub struct Values {
    set: Settings,
    fish: Id,
    hunger: Id,
    share: Id,
    cheats: Id,
    certainty: Id,
    severity: Id,
    devotion: Id,
    restraint: Id,  // set by history
    anonymity: Id,  // set by anthropology
    standing: Id,   // set by government
    character: [Id; 5], // greed, psychopathy, machiavellianism, conscientiousness, agreeableness
    trust: f64, // 0 to 1; only meetings build it, broken rules wear it down
    seen: f64,  // share of yesterday's trips that broke the quota
}

impl Values {
    pub fn new(set: Settings) -> Self {
        Values { set, fish: 0, hunger: 0, share: 0, cheats: 0, certainty: 0, severity: 0, devotion: 0, restraint: 0, anonymity: 0, standing: 0, character: [0; 5], trust: 0.0, seen: 0.0 }
    }
}

impl Domain for Values {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        world.reads_relation(TIES);
        if self.set.free_rider_share + self.set.conditional_share > 1.0 {
            return Err("values: the shares of free riders and conditional cooperators exceed 1".into());
        }
        self.fish = world.id("fish")?;
        self.hunger = world.reads("hunger");
        self.share = world.reads("fish_share");
        self.cheats = world.writes("cheats");
        self.certainty = world.reads("sanction_certainty");
        self.severity = world.reads("sanction_severity_days");
        self.devotion = world.reads("devotion");
        self.restraint = world.reads("restraint");
        self.anonymity = world.reads("anonymity_factor");
        self.standing = world.reads("legitimacy_factor");
        self.character = ["greed", "psychopathy", "machiavellianism", "conscientiousness", "agreeableness"].map(|n| world.reads(n));
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let share = world.city(self.share);
        let caught = &world.quantities[self.fish].received;
        let trips = world.living().filter(|&i| caught[i] > 0.0).count();
        let over = world.living().filter(|&i| share > 0.0 && caught[i] > share + 1e-9).count();
        self.seen = over as f64 / trips.max(1) as f64;

        // Trust moves a little each day towards how well the rule is kept.
        if trips > 0 {
            self.trust += 0.01 * ((1.0 - self.seen) * self.trust - self.trust);
        }
        let every = self.set.meeting_every_days;
        if every > 0 && world.day % every == 0 {
            self.trust += 0.5 * (1.0 - self.seen - self.trust);
        }

        let fear = self.set.certainty_effect * world.city(self.certainty)
            + self.set.severity_effect * (world.city(self.severity) / 30.0).min(1.0);
        for i in world.living() {
            let kind = rng.draw(KIND, i, 0); // the same all their life
            let ties = world.links(TIES, i);
            let known: f64 = ties.iter().map(|t| t.strength()).sum();
            let seen = match self.set.follow {
                Follow::Town => self.seen,
                Follow::Ties => {
                    let broke: f64 = ties
                        .iter()
                        .filter(|t| share > 0.0 && caught[t.other] > share + 1e-9)
                        .map(|t| t.strength())
                        .sum();
                    if known > 0.0 { broke / known } else { 0.0 }
                }
            };
            let mut p = if kind < self.set.free_rider_share {
                self.set.temptation
            } else if kind < self.set.free_rider_share + self.set.conditional_share {
                self.set.contagion * seen * (1.0 - self.set.meeting_effect * self.trust)
            } else {
                0.0
            };
            p *= (1.0 - world.city(self.restraint)) * world.known(self.anonymity, 0).unwrap_or(1.0)
                * world.known(self.standing, 0).unwrap_or(1.0);
            p -= fear + self.set.censure_effect * (known / 3.0).min(1.0) + self.set.devotion_effect * world.of(self.devotion, i);
            let [greed, cold, scheming, conscience, kind_to] = self.character.map(|id| world.of(id, i));
            // Measured from the average person (dark traits average a third), so that
            // turning this on spreads cheating between people without shifting it for all.
            if conscience > 0.0 {
                let dark = (greed - 0.5 + cold - 1.0 / 3.0 + scheming - 1.0 / 3.0) / 3.0;
                p += self.set.character_effect * (dark - (conscience - 0.5 + kind_to - 0.5) / 2.0);
            }
            if world.of(self.hunger, i) > 0.0 {
                p += self.set.hunger_push;
            }
            out.set_person(self.cheats, i, (chooses(world, i) && rng.draw(CHEAT, i, world.day) < p) as u8 as f64);
        }
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("trust".into(), self.trust));
    }
}

/// Level 0: some are born disposed to break the catch limit, and do. The rest never do.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};
    const KIND: u64 = 12;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        cheater_share: f64,
    }

    pub struct Level0 {
        set: Settings,
        cheats: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, cheats: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.cheats = world.writes("cheats");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            for i in world.living() {
                out.set_person(self.cheats, i, (crate::domains::common::chooses(world, i) && rng.draw(KIND, i, 0) < self.set.cheater_share) as u8 as f64);
            }
        }
    }
}
