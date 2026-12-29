//! Government, level 2: it is elected and it has a policy. Every term adults vote for
//! those who would protect the shared water or those who would use it, by their worry and
//! their leaning. The winners set the tax and how well the police are funded. Legitimacy
//! follows how many agree with those in office and how many go hungry.
//!
//! Not modelled yet: candidates and parties, turnout, a treasury of its own, other
//! spending, corruption, the catch limit (politics sets that). All figures are guesses.
//!
//! Writes the city values "legitimacy_factor", "tax_rate", "tax_free" and
//! "police_funding" (times the usual).
//!
//! Future ideas:
//! - candidates known by their ties and reputation;
//! - promises, and punishment at the polls for breaking them.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    term_days: u32,
    tax_protect: f64, // share a year of money above the free amount
    tax_use: f64,
    funding_protect: f64, // police funding, times the usual
    funding_use: f64,
    tax_free: f64,
    days_to_turn: f64,
    defiance: f64, // share added to temptation with no legitimacy at all
}

pub struct Elected {
    set: Settings,
    hunger: Id,
    worry: Id,   // set by values level 2
    leaning: Id, // set by beliefs
    factor: Id,
    rate: Id,
    free: Id,
    funding: Id,
    protect: bool,
    support: f64,
    legitimacy: f64,
}

impl Elected {
    pub fn new(set: Settings) -> Self {
        Elected { set, hunger: 0, worry: 0, leaning: 0, factor: 0, rate: 0, free: 0, funding: 0, protect: false, support: 0.0, legitimacy: 1.0 }
    }
}

impl Domain for Elected {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        let s = &self.set;
        if s.term_days == 0 || s.days_to_turn < 1.0 || [s.tax_protect, s.tax_use].iter().any(|x| !(0.0..=1.0).contains(x)) || s.funding_protect < 0.0 || s.funding_use < 0.0 {
            return Err("government level 2: term_days and days_to_turn at least 1, taxes 0 to 1, funding not below 0".into());
        }
        self.hunger = world.reads("hunger");
        self.worry = world.reads("worry");
        self.leaning = world.reads("leaning");
        self.factor = world.writes("legitimacy_factor");
        self.rate = world.writes("tax_rate");
        self.free = world.writes("tax_free");
        self.funding = world.writes("police_funding");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        let adults: Vec<usize> = world.living().filter(|&i| world.age(i) >= 18.0).collect();
        let n = adults.len().max(1) as f64;
        // Worry counts for protecting, a leaning towards using counts against.
        let wants = adults.iter().filter(|&&i| 2.0 * world.of(self.worry, i) - world.of(self.leaning, i) > 0.2).count() as f64 / n;
        if world.day % self.set.term_days == 0 {
            self.protect = wants > 0.5;
        }
        self.support = if self.protect { wants } else { 1.0 - wants };
        let hungry = adults.iter().filter(|&&i| world.of(self.hunger, i) > 0.0).count() as f64 / n;
        self.legitimacy += (self.support * (1.0 - hungry) - self.legitimacy) / self.set.days_to_turn;
        let (tax, funding) = if self.protect { (self.set.tax_protect, self.set.funding_protect) } else { (self.set.tax_use, self.set.funding_use) };
        out.set_city(self.factor, 1.0 + self.set.defiance * (1.0 - self.legitimacy));
        out.set_city(self.rate, tax / 365.0);
        out.set_city(self.free, self.set.tax_free);
        out.set_city(self.funding, funding);
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("legitimacy".into(), self.legitimacy));
        out.push(("government_protects".into(), self.protect as u8 as f64));
        out.push(("government_support".into(), self.support));
    }
}
