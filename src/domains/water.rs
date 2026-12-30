//! Water, a basic need in every city, like food and shelter. The city's quantity "water" is
//! the source, measured in one person's water for one day. Each day everyone drinks from the
//! town's store, and those able to carry fetch more from the source.
//!
//! An experiment that does not mention water has a source that never runs out and costs no
//! time to fetch from. With "inflow" the source is limited: it fills by season and by good
//! and bad years, holds only so much, and can run dry.
//!
//! Publishes "thirst" (days of water missed since last drinking enough; demography takes it
//! from there) and "fetching" (the share of each carrier's day spent on it). Every figure is
//! a guess.
//!
//! Future ideas:
//! - rain and drought from the weather, and lakes and rivers shared with ecology;
//! - wells, cisterns and pipes to be built;
//! - dirty water and the illness it brings (health).

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;
use std::f64::consts::TAU;

const YEAR_STREAM: u64 = 300;

/// The source when nothing limits it.
const PLENTY: f64 = 1e12;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Settings {
    inflow: Option<f64>,  // water reaching the source a day, in an average season; null never runs out
    holds: f64,           // the most the source holds
    season_strength: f64, // 0 fills evenly; 1 stops filling in the dry season
    year_noise: f64,      // how much wet and dry years differ
    store_days: f64,      // days of water the town keeps at home
    fetch_time: f64,      // share of a day that fetching one person's water takes
    carrier_age: f64,     // from this age people fetch water
}

impl Default for Settings {
    fn default() -> Self {
        Settings { inflow: None, holds: 1000.0, season_strength: 0.0, year_noise: 0.0, store_days: 1.0, fetch_time: 0.0, carrier_age: 8.0 }
    }
}

pub struct Water {
    set: Settings,
    water: Id,
    thirst: Id,
    fetching: Id,
    sick: Id,
    store: Option<f64>, // empty until the first day
    drunk: f64,
    thirsty: u64,
    person_days: u64,
    days: u64,
    went_dry: bool, // someone went without
}

impl Water {
    pub fn new(set: Settings) -> Self {
        Water { set, water: 0, thirst: 0, fetching: 0, sick: 0, store: None, drunk: 0.0, thirsty: 0, person_days: 0, days: 0, went_dry: false }
    }
}

impl Domain for Water {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.water = world.id("water")?;
        self.thirst = world.writes("thirst");
        self.fetching = world.writes("fetching");
        self.sick = world.reads("sick");
        world.quantities[self.water].stock = if self.set.inflow.is_some() { self.set.holds } else { PLENTY };
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let need = world.living().count() as f64;
        let wanted = need * (1.0 + self.set.store_days);
        // The town starts with its store full.
        let store = self.store.unwrap_or(wanted) + world.quantities[self.water].received.iter().sum::<f64>();
        let share = if need > 0.0 { (store / need).min(1.0) } else { 1.0 };
        // Nobody goes without where the source never runs out, and rounding in the sums of a
        // limited one must not count as going without.
        let share = if self.set.inflow.is_none() || share > 1.0 - 1e-9 { 1.0 } else { share };
        for i in world.living() {
            out.set_person(self.thirst, i, if share >= 1.0 { 0.0 } else { world.of(self.thirst, i) + (1.0 - share) });
        }
        let drunk = need * share;
        let left = (store - drunk).max(0.0);
        self.store = Some(left);
        self.drunk += drunk;
        self.thirsty += if share < 1.0 { need as u64 } else { 0 };
        self.went_dry |= share < 1.0;
        self.person_days += need as u64;
        self.days += 1;

        let short = (wanted - left).max(0.0);
        let mut carriers: Vec<usize> = world.living().filter(|&i| world.age(i) >= self.set.carrier_age && world.of(self.sick, i) == 0.0).collect();
        // If nobody able is left, whoever is there fetches what they can.
        if carriers.is_empty() {
            carriers = world.living().collect();
        }
        let each = short / carriers.len().max(1) as f64;
        for i in carriers {
            out.claim(self.water, i, each);
            out.set_person(self.fetching, i, (each * self.set.fetch_time).min(1.0));
        }

        match self.set.inflow {
            None => out.add(self.water, short),
            Some(inflow) => {
                let season = 1.0 + self.set.season_strength * (TAU * (world.day % 365) as f64 / 365.0).sin();
                let year = world.day / 365;
                let (a, b) = (rng.draw(YEAR_STREAM, 0, year), rng.draw(YEAR_STREAM, 1, year));
                let normal = (-2.0 * (1.0 - a).ln()).sqrt() * (TAU * b).cos();
                let noise = self.set.year_noise;
                let luck = (noise * normal - noise * noise / 2.0).exp();
                let room = (self.set.holds - world.quantities[self.water].stock).max(0.0);
                out.add(self.water, (inflow * season.max(0.0) * luck).min(room));
            }
        }
    }

    fn explain(&self, _: &World) -> Option<&'static str> {
        self.went_dry.then_some("water_ran_short")
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        if self.set.inflow.is_some() {
            out.push(("water_left".into(), world.quantities[self.water].stock));
        }
        out.push(("water_drunk_per_day".into(), self.drunk / self.days.max(1) as f64));
        out.push(("days_thirsty".into(), self.thirsty as f64 / self.person_days.max(1) as f64));
        (self.drunk, self.thirsty, self.person_days, self.days) = (0.0, 0, 0, 0);
    }
}
