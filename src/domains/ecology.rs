//! Ecology, level 1: logistic regrowth of any renewable quantity. Fish are always as easy to catch.
//!
//! Drinking water is its own module (water.rs).
//!
//! Animals, stubs, not implemented. Fish and game (level 2) are the only ones today.
//! - kinds of game (deer, boar, birds) and their habitat, which geography would give;
//! - farm animals (cattle, sheep, pigs, chickens): owned, need feed or pasture, give
//!   meat, milk, eggs, wool or work; need property and farming first;
//! - working and companion animals (dogs, cats, horses): help with hunting, guarding,
//!   pests and carrying, or keep company;
//! - predators and pests (wolves, rats, insects): take stock, stores or lives;
//! - disease passing from animals to people (health).
//! Taming a species is an innovation (see innovation.rs).
//!
//! Future ideas:
//! - several resources that depend on one another (forest, game, water);
//! - slow damage that does not recover, and tipping points;
//! - seasons of plenty and scarcity.

pub mod level2;

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growth {
    rate: f64,
    capacity: f64,
}

impl Growth {
    pub fn grown(&self, stock: f64) -> f64 {
        self.rate * stock * (1.0 - stock / self.capacity)
    }

    pub fn depleted(&self, stock: f64) -> bool {
        stock < 0.01 * self.capacity
    }
}

/// Whether ecology, chosen at this level with these settings, regrows the quantity `food`.
pub fn grows(level: u8, settings: &Value, food: &str) -> bool {
    match level {
        0 => settings["per_day"].get(food).is_some(),
        1 => settings.get(food).is_some(),
        _ => ["/wild/quantity", "/game/quantity"].iter().any(|at| settings.pointer(at).and_then(Value::as_str) == Some(food)),
    }
}

/// The stocks these settings regrow that can run low: the quantity, the series that records
/// it and what it holds when nothing is taken. Level 0 has no such figure.
pub fn regrowing(level: Option<u64>, settings: &Value) -> Vec<(String, String, f64)> {
    let times = |a: &Value, b: &Value| a.as_f64().zip(b.as_f64()).map_or(0.0, |(a, b)| a * b);
    match level {
        Some(1) => settings.as_object().into_iter().flatten().map(|(name, g)| (name.clone(), format!("{name}_left"), g["capacity"].as_f64().unwrap_or(0.0))).collect(),
        Some(2) => {
            let mut all = vec![("fish".to_string(), "fish_left".to_string(), times(&settings["hectares"], &settings["fish"]["per_hectare"]))];
            // With camps, each patch holds as much again, and the series adds them up.
            let patches = settings["camps"]["number"].as_f64().unwrap_or(1.0).max(1.0);
            for (land, series) in [("wild", "wild_left"), ("game", "game_left")] {
                let land = &settings[land];
                if let Some(name) = land["quantity"].as_str() {
                    all.push((name.to_string(), series.to_string(), patches * times(&land["hectares"], &land["per_hectare"])));
                }
            }
            all
        }
        _ => Vec::new(),
    }
}

pub struct Ecology {
    set: BTreeMap<String, Growth>,
    ids: Vec<Id>,
    availability: Id,
    ran_out: bool, // something fell below 1% of capacity at some point
}

impl Ecology {
    pub fn new(set: BTreeMap<String, Growth>) -> Self {
        Ecology { set, ids: Vec::new(), availability: 0, ran_out: false }
    }
}

impl Domain for Ecology {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.ids = self.set.keys().map(|name| world.id(name)).collect::<Result<_, _>>()?;
        self.availability = world.writes("fish_availability");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        for (g, &id) in self.set.values().zip(&self.ids) {
            let stock = world.quantities[id].stock;
            self.ran_out |= g.depleted(stock);
            out.add(id, g.grown(stock));
        }
        out.set_city(self.availability, 1.0);
    }

    fn explain(&self, _: &World) -> Option<&'static str> {
        self.ran_out.then_some("resource_ran_out")
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let mut collapsed = false;
        for ((name, g), &id) in self.set.iter().zip(&self.ids) {
            let stock = world.quantities[id].stock;
            out.push((format!("{name}_left"), stock));
            collapsed |= g.depleted(stock);
        }
        out.push(("collapsed".into(), collapsed as u8 as f64));
    }
}

/// Level 0: the land yields a fixed amount of each resource a day, up to the city's starting
/// stock.
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        per_day: std::collections::BTreeMap<String, f64>,
    }

    pub struct Level0 {
        set: Settings,
        of: Vec<(usize, f64, f64)>,
        availability: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, of: Vec::new(), availability: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            for (name, &yields) in &self.set.per_day {
                let id = world.id(name)?;
                self.of.push((id, yields, world.quantities[id].stock));
            }
            self.availability = world.writes("fish_availability");
            Ok(())
        }

        fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
            for &(id, yields, full) in &self.of {
                out.add(id, yields.min((full - world.quantities[id].stock).max(0.0)));
            }
            out.set_city(self.availability, 1.0);
        }
    }
}
