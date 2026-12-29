//! Energy, level 1: what it takes to cook and keep warm. Sun and wind cover part of the
//! need, by the day's weather, and wood is burnt for the rest. Cold days need more.
//!
//! Writes the city value "energy_short" (share of today's need that went unmet).
//!
//! Not modelled yet: a grid, bills, batteries, other fuels, energy for work and transport.
//!
//! Future ideas:
//! - fuels that run out and new ones that replace them;
//! - shared energy works that need upkeep;
//! - energy for tools and transport, not only for warmth.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    wood_per_person_day: f64,
    solar_per_sun_hour: f64, // wood saved per day
    wind_per_speed: f64,     // wood saved per day and unit of wind
}

pub struct Energy {
    set: Settings,
    wood: Id,
    short: Id,
    temperature: Id,
    sunlight: Id,
    wind: Id,
    burnt: f64,
    short_sum: f64,
    days: u64,
}

impl Energy {
    pub fn new(set: Settings) -> Self {
        Energy { set, wood: 0, short: 0, temperature: 0, sunlight: 0, wind: 0, burnt: 0.0, short_sum: 0.0, days: 0 }
    }
}

impl Domain for Energy {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.wood = world.id("wood")?;
        self.short = world.writes("energy_short");
        self.temperature = world.reads("temperature");
        self.sunlight = world.reads("sunlight_hours");
        self.wind = world.reads("wind");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        let cold = 1.0 + ((18.0 - world.city(self.temperature)) / 10.0).max(0.0);
        let need = self.set.wood_per_person_day * cold * world.living().count() as f64;
        let free = self.set.solar_per_sun_hour * world.city(self.sunlight) + self.set.wind_per_speed * world.city(self.wind);
        let wanted = (need - free).max(0.0);
        let burn = wanted.min(world.quantities[self.wood].stock);
        out.add(self.wood, -burn);
        let short = if need > 0.0 { (wanted - burn) / need } else { 0.0 };
        out.set_city(self.short, short);
        self.burnt += burn;
        self.short_sum += short;
        self.days += 1;
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("fuel_burnt".into(), self.burnt));
        out.push(("energy_short".into(), self.short_sum / self.days.max(1) as f64));
        (self.burnt, self.short_sum, self.days) = (0.0, 0.0, 0);
    }
}

/// Level 0: what one person burns in a day, in wood.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        wood_per_person_day: f64,
    }

    pub struct Level0 {
        set: Settings,
        wood: usize,
        short: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, wood: 0, short: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.wood = world.id("wood")?;
            self.short = world.writes("energy_short");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let _ = rng;
            let need = self.set.wood_per_person_day * world.living().count() as f64;
            let burn = need.min(world.quantities[self.wood].stock);
            out.add(self.wood, -burn);
            out.set_city(self.short, if need > 0.0 { 1.0 - burn / need } else { 0.0 });
        }
    }
}
