//! Anthropology, a stub: what is universal or common among humans.
//!
//! Expected to cover: traits found in all or most societies (kinship terms, incest
//! avoidance, pair bonding, reciprocity, status, play, ritual, mourning, language), how
//! widely each varies between societies, and the ranges within which other modules'
//! settings should stay. Each entry needs its source: what counts as universal is debated.
//!
//! It is meant to inform and check other modules more than to act on its own. Kinship
//! rules are now in `demography` and `shared`, temperament in `personality`.
//!
//! Level 1: anonymity. People can keep only so many others in mind, so in a town larger than
//! that, reputation reaches less far and breaking the catch limit tempts more (needs the
//! values domain). The limit of about 150 is Dunbar's, cited from memory and disputed; the
//! size of the effect is a guess.
//!
//! Writes the city value "anonymity_factor" (times the usual temptation).
//!
//! Level 0: the module is left out.
//!
//! Future ideas:
//! - kinship systems that decide who inherits and who helps;
//! - gift exchange and feasting as insurance against a bad year;
//! - checking other modules against the ranges seen across human societies.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    known_limit: f64, // people one can keep in mind
    effect: f64,      // share added to temptation in a town of strangers
}

pub struct Anthropology {
    set: Settings,
    factor: Id,
    strangers: f64, // share of the town one cannot know
}

impl Anthropology {
    pub fn new(set: Settings) -> Self {
        Anthropology { set, factor: 0, strangers: 0.0 }
    }
}

impl Domain for Anthropology {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if self.set.known_limit <= 0.0 || self.set.effect < 0.0 {
            return Err("anthropology: known_limit is above 0, effect not below 0".into());
        }
        self.factor = world.writes("anonymity_factor");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        let alive = world.living().count().max(1) as f64;
        self.strangers = 1.0 - (self.set.known_limit / alive).min(1.0);
        out.set_city(self.factor, 1.0 + self.set.effect * self.strangers);
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("strangers_share".into(), self.strangers));
    }
}
