//! Police: how likely a breach is to be seen and acted on. Coverage grows with officers
//! for the size of the town, and bribes eat into it when people go hungry. It adds to the
//! detection of the law domain, and courts take their cases from it. Officers come from
//! the institutions domain, or else from "officers_per_100" here.
//!
//! Not modelled yet: pay, patrols and places, favouring friends, officers' own conduct.
//! All figures are guesses.
//!
//! Level 0: the module is left out.
//!
//! Writes the city value "police_coverage".
//!
//! Future ideas:
//! - patrols that have places, so remote water is watched less;
//! - pay that affects bribes;
//! - favouring friends, abuse of power and public trust in them.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    officers_per_100: f64, // used where no institution provides officers
    people_per_officer: f64, // one officer can watch this many well
    best_coverage: f64,
    bribes_when_hungry: f64, // share of coverage lost when everyone is hungry
}

pub struct Police {
    set: Settings,
    officers: Id,
    hunger: Id,
    funding: Id, // set by government level 2
    coverage: Id,
    now: f64,
}

impl Police {
    pub fn new(set: Settings) -> Self {
        Police { set, officers: 0, hunger: 0, funding: 0, coverage: 0, now: 0.0 }
    }
}

impl Domain for Police {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        let s = &self.set;
        if s.people_per_officer <= 0.0 || !(0.0..=1.0).contains(&s.best_coverage) || !(0.0..=1.0).contains(&s.bribes_when_hungry) {
            return Err("police: people_per_officer is above 0, the shares 0 to 1".into());
        }
        self.officers = world.reads("police_officers");
        self.hunger = world.reads("hunger");
        self.funding = world.reads("police_funding");
        self.coverage = world.writes("police_coverage");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        let alive = world.living().count().max(1) as f64;
        let officers = world.known(self.officers, 0).unwrap_or(self.set.officers_per_100 * alive / 100.0) * world.known(self.funding, 0).unwrap_or(1.0);
        let hungry = world.living().filter(|&i| world.of(self.hunger, i) > 0.0).count() as f64 / alive;
        self.now = self.set.best_coverage * (officers * self.set.people_per_officer / alive).min(1.0) * (1.0 - self.set.bribes_when_hungry * hungry);
        out.set_city(self.coverage, self.now);
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("police_coverage".into(), self.now));
    }
}
