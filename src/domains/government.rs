//! Government: its standing with the people, and a tax. Legitimacy falls while people go
//! hungry and recovers slowly; where it is low, breaking the catch limit tempts more
//! (needs the values domain). The tax takes a share of money above a free amount into the
//! treasury, which pays the wages (needs the economy domain). Who holds office and what
//! they decide is in politics.
//!
//! Not modelled yet: spending of its own, officials' pay, public works, corruption,
//! legitimacy from how officials were chosen. All figures are guesses.
//!
//! Level 0: the module is left out.
//!
//! Writes the city values "legitimacy_factor", "tax_rate" and "tax_free".
//!
//! Future ideas:
//! - its own treasury, officials with pay, and public works;
//! - corruption, and legitimacy from how officials are chosen;
//! - levels of government: ward, town, outside state.

pub mod level2;

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    days_to_turn: f64,   // how slowly legitimacy follows how people are doing
    defiance: f64,       // share added to temptation with no legitimacy at all
    tax_per_year: f64,   // share of money above the free amount
    tax_free: f64,
}

pub struct Government {
    set: Settings,
    hunger: Id,
    factor: Id,
    rate: Id,
    free: Id,
    legitimacy: f64,
}

impl Government {
    pub fn new(set: Settings) -> Self {
        Government { set, hunger: 0, factor: 0, rate: 0, free: 0, legitimacy: 1.0 }
    }
}

impl Domain for Government {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        let s = &self.set;
        if s.days_to_turn < 1.0 || s.defiance < 0.0 || !(0.0..=1.0).contains(&s.tax_per_year) || s.tax_free < 0.0 {
            return Err("government: days_to_turn at least 1, tax_per_year 0 to 1, the rest not below 0".into());
        }
        self.hunger = world.reads("hunger");
        self.factor = world.writes("legitimacy_factor");
        self.rate = world.writes("tax_rate");
        self.free = world.writes("tax_free");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        let alive = world.living().count().max(1) as f64;
        let hungry = world.living().filter(|&i| world.of(self.hunger, i) > 0.0).count() as f64 / alive;
        self.legitimacy += (1.0 - hungry - self.legitimacy) / self.set.days_to_turn;
        out.set_city(self.factor, 1.0 + self.set.defiance * (1.0 - self.legitimacy));
        out.set_city(self.rate, self.set.tax_per_year / 365.0);
        out.set_city(self.free, self.set.tax_free);
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("legitimacy".into(), self.legitimacy));
    }
}
