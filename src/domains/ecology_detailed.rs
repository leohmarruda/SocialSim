//! Ecology, level 2. Fish are born, take time to mature and die; breeding follows the
//! seasons, good and bad years differ, and scarce fish are harder to catch.
//! Wood still regrows as at level 1.
//!
//! The shared quantity "fish" is the adults, which can be caught. The young are private.

use crate::domains::ecology::Growth;
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;
use std::collections::VecDeque;
use std::f64::consts::TAU;

const YEAR_STREAM: u64 = 6;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fish {
    birth_rate: f64,       // young per adult per day, when adults are few
    death_rate: f64,       // share of adults dying each day
    capacity: f64,         // adults an unfished pond holds in an average year
    maturation_days: u32,  // time from birth to being catchable
    season_strength: f64,  // 0 breeds evenly; 1 stops breeding in the low season
    year_noise: f64,       // how much good and bad years differ
    mate_limit: f64,       // below about this many adults, breeding fails
    full_catch_above: f64, // with fewer adults than this, catches shrink in proportion
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    fish: Fish,
    wood: Growth,
}

pub struct DetailedEcology {
    set: Settings,
    fish: Id,
    wood: Id,
    availability: Id,
    young: VecDeque<f64>, // one entry per day of birth, oldest first
}

impl DetailedEcology {
    pub fn new(set: Settings) -> Self {
        DetailedEcology { set, fish: 0, wood: 0, availability: 0, young: VecDeque::new() }
    }
}

impl Domain for DetailedEcology {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.fish = world.id("fish")?;
        self.wood = world.id("wood")?;
        self.availability = world.city_value("fish_availability");
        // Start with a pipeline of young that replaces the adults who die.
        let f = &self.set.fish;
        let daily = world.quantities[self.fish].stock * f.death_rate;
        self.young = std::iter::repeat_n(daily, f.maturation_days as usize).collect();
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let f = &self.set.fish;
        let adults = world.quantities[self.fish].stock;

        let season = 1.0 + f.season_strength * (TAU * (world.day % 365) as f64 / 365.0).sin();
        // One draw per year, the same all year (Box-Muller).
        let year = world.day / 365;
        let (a, b) = (rng.draw(YEAR_STREAM, 0, year), rng.draw(YEAR_STREAM, 1, year));
        let normal = (-2.0 * (1.0 - a).ln()).sqrt() * (TAU * b).cos();
        let luck = (f.year_noise * normal - f.year_noise * f.year_noise / 2.0).exp();
        // Crowding lowers births (Beverton-Holt); very few adults rarely meet (Allee effect).
        let crowding = (f.birth_rate / f.death_rate - 1.0) / f.capacity;
        let meeting = if adults > 0.0 { adults / (adults + f.mate_limit) } else { 0.0 };
        let born = f.birth_rate * adults / (1.0 + crowding * adults) * season.max(0.0) * luck * meeting;

        self.young.push_back(born);
        let matured = self.young.pop_front().unwrap_or(0.0);
        out.add(self.fish, matured - f.death_rate * adults);
        out.set_city(self.availability, (adults / f.full_catch_above).min(1.0));

        let wood = world.quantities[self.wood].stock;
        out.add(self.wood, self.set.wood.grown(wood));
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let fish = world.quantities[self.fish].stock;
        let wood = world.quantities[self.wood].stock;
        out.push(("fish_left".into(), fish));
        out.push(("fish_young".into(), self.young.iter().sum()));
        out.push(("wood_left".into(), wood));
        let collapsed = fish < 0.01 * self.set.fish.capacity || self.set.wood.depleted(wood);
        out.push(("collapsed".into(), collapsed as u8 as f64));
    }
}
