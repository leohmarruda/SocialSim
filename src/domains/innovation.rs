//! Innovation: a stub, to be designed as a module of its own.
//!
//! Expected to cover: inventions by citizens and their trial, adoption and spread of new
//! practices and tools, research and skills, and how each changes the other domains (what
//! a day's work yields, what can be built, how people travel and keep in touch).
//!
//! Level 0: yields grow by a fixed share each year.
//! Level 1: the town's know-how. Any adult may have a useful idea, more often when hungry;
//! each closes part of the gap to the most that can be gained, so more people find more
//! but with diminishing returns. It raises what a day's work brings. Nothing is lost here
//! (technology handles lost tools), and the design below is not built yet. Guesses only.
//!
//! Writes the city value "productivity".
//!
//! Communication technology belongs here. Not modelled yet.
//!
//! Design, not implemented (2026-12-29; see "Less is more" in docs/spec.md).
//!
//! A discovery is a record: name, kind, purpose, effects, strength, who holds it (a
//! person, a group or the town), how it spreads, cost to make and keep, skill needed and
//! prerequisites. It is a design the town knows, not single items.
//!
//! Kinds (provisional), in families that share how they are taken up, with the module
//! that would hold each:
//! - know-how, learned from others (technology, knowledge_and_skills): technologies,
//!   sciences, languages, writing, numbers and measurement, calendars, professions,
//!   farming methods, medicine;
//! - things, made at a cost and worn out (industry, economy, buildings, energy):
//!   products, buildings, energy systems, infrastructure (wells, roads, irrigation),
//!   crops and tamed animals, media (letters, print), weapons;
//! - ideas, taken up person by person (beliefs, values, culture_and_arts): beliefs,
//!   religions, ideologies, philosophies, values, art forms, music, stories and myths,
//!   identities (clan, nation), fashions, games;
//! - rules, taken up by the town, a new one replacing the old (customs, law, politics,
//!   economy): laws, customs (taboos among them: a closed season, a sacred place),
//!   political systems, economic systems, property rights, family and marriage forms,
//!   inheritance, money, contracts, treaties, school systems;
//! - organisations, founded, joined and dissolved (institutions): institutions,
//!   companies, markets, schools, guilds, cooperatives, parties, banks, insurance,
//!   social movements, festivals.
//! The list is open. A module holds and runs what it is given; innovation only brings
//! new ones into being.
//!
//! First candidates for the question of a sustainable community: measurement, property
//! rights, taboos, records and writing, markets and money.
//!
//! Life: an idea (more often where the need presses), a trial that may fail, spread as
//! its family does, and loss when too few keep it up (as technology does for tools).
//!
//! Sources: first a pre-made list; later, generated innovations in the same format, which
//! must pass three checks before joining the list:
//! - form: only known effects, values in range;
//! - sanity: it costs something, and the gain is plausible for that cost and for what the
//!   town already knows;
//! - test: short runs with and without it on the same seeds, rejecting only what breaks
//!   the model (something from nothing, runaway values), never what merely harms the town.
//! Accepted records are saved with the run, so a replay calls no language model. An idea
//! needing an effect that does not exist is logged as wanted but not expressible.
//!
//! Purposes of technologies, by the module that would act on the effect:
//! - hunting and gathering: fish or wood per day of work (industry);
//! - shelter: wood for heat and cooking (energy), wear of houses (housing);
//! - health: contagion, length of illness, deaths (health);
//! - protection: losses in disasters (disasters);
//! - learning: how fast skill is gained and passed on (knowledge_and_skills);
//! - storage: how long food keeps (waiting, see below).
//! Institutions first: catch records, watch duty, sharing rules (law, politics, food).
//! Ideologies and religions change what their holders value and do, person by person, and
//! spread by persuasion; their effects are still to be listed.
//! Sciences act through other discoveries: each is a prerequisite that opens some and
//! makes ideas come more often. It spreads by teaching and is lost like a skill.
//! Philosophies shift how people weigh things (values), by persuasion, without the
//! membership and gatherings of a religion.
//! Waiting for a mechanism to act on: storage (nothing spoils), transport (no
//! distances), communication (no information to carry), farming (none).
//!
//! Future ideas:
//! - the categories of discoveries described above, from a pre-made list;
//! - spread along ties, resistance from those who lose by it, and forgetting;
//! - generated discoveries that pass the three checks.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const IDEA: u64 = 220;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    ideas_per_adult_year: f64,
    hunger_push: f64, // times more likely, added, for someone who went without food
    step: f64,        // share of the remaining gap that one idea closes
    most_gain: f64,   // added share of a day's work with everything found
}

pub struct Innovation {
    set: Settings,
    hunger: Id,
    productivity: Id,
    found: u32,
    level: f64,
}

impl Innovation {
    pub fn new(set: Settings) -> Self {
        Innovation { set, hunger: 0, productivity: 0, found: 0, level: 0.0 }
    }
}

impl Domain for Innovation {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if !(0.0..=1.0).contains(&self.set.step) || self.set.ideas_per_adult_year < 0.0 || self.set.most_gain < 0.0 {
            return Err("innovation: step is 0 to 1, the other figures not below 0".into());
        }
        self.hunger = world.reads("hunger");
        self.productivity = world.writes("productivity");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        for i in world.living().filter(|&i| world.age(i) >= 16.0) {
            let pressed = if world.of(self.hunger, i) > 0.0 { 1.0 + self.set.hunger_push } else { 1.0 };
            if rng.draw(IDEA, i, world.day) < self.set.ideas_per_adult_year * pressed / 365.0 {
                self.found += 1;
                self.level += self.set.step * (1.0 - self.level);
            }
        }
        out.set_city(self.productivity, 1.0 + self.set.most_gain * self.level);
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("discoveries".into(), self.found as f64));
        out.push(("know_how".into(), self.level));
    }
}

/// Level 0: what a day's work yields grows by a fixed share each year.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        gain_per_year: f64,
    }

    pub struct Level0 {
        set: Settings,
        productivity: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, productivity: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.productivity = world.writes("productivity");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let _ = rng;
            out.set_city(self.productivity, (1.0 + self.set.gain_per_year).powf(world.day as f64 / 365.0));
        }
    }
}
