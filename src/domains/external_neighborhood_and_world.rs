//! What lies outside the town: neighbouring communities and the wider world.
//!
//! Level 0: outside help arrives for those who went hungry. Level 1: the help comes from neighbouring communities, each having a good or a bad year, and
//! only those having a good one send it.
//!
//! All figures are guesses. Left out: trade, marriage partners, conflict, the town
//! helping others in return, distance, and world events such as prices, war or epidemics.
//! People moving in and out belong to migration.
//!
//! Writes "food_from_outside", meals arriving today. The food domain takes them in.
//!
//! Future ideas:
//! - trade, marriage and feuds with neighbouring towns;
//! - news, ideas and epidemics arriving from outside;
//! - outsiders competing for the same water.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const YEAR: u64 = 210;

/// How many went short of food yesterday.
fn hungry(world: &World, hunger: Id) -> f64 {
    world.living().filter(|&i| world.of(hunger, i) > 0.0).count() as f64
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    neighbours: u32,
    bad_year_chance: f64,
    meals_per_hungry_day: f64, // for each hungry person, when every neighbour has a good year
}

pub struct Outside {
    set: Settings,
    hunger: Id,
    from_outside: Id,
    meals: f64,
}

impl Outside {
    pub fn new(set: Settings) -> Self {
        Outside { set, hunger: 0, from_outside: 0, meals: 0.0 }
    }
}

impl Domain for Outside {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.hunger = world.reads("hunger");
        self.from_outside = world.writes("food_from_outside");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let year = world.day / 365;
        let good = (0..self.set.neighbours).filter(|&n| rng.draw(YEAR, n as usize, year) >= self.set.bad_year_chance).count();
        let share = good as f64 / self.set.neighbours.max(1) as f64;
        let meals = self.set.meals_per_hungry_day * share * hungry(world, self.hunger);
        self.meals += meals;
        out.set_city(self.from_outside, meals);
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("outside_meals".into(), self.meals));
        self.meals = 0.0;
    }
}

/// Level 0: help arrives for those who went hungry.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        meals_per_hungry_day: f64,
    }

    pub struct Level0 {
        set: Settings,
        hunger: usize,
        from_outside: usize,
        meals: f64,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, hunger: 0, from_outside: 0, meals: 0.0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.hunger = world.reads("hunger");
            self.from_outside = world.writes("food_from_outside");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let meals = self.set.meals_per_hungry_day * super::hungry(world, self.hunger);
            self.meals += meals;
            out.set_city(self.from_outside, meals);
        }

        fn report(&mut self, _: &World, out: &mut Indicators) {
            out.push(("outside_meals".into(), self.meals));
            self.meals = 0.0;
        }
    }
}
