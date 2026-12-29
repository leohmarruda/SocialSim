//! Ecology, level 1: logistic regrowth of any renewable quantity. Fish are always as easy to catch.
//!
//! Water (drinking, supply, drought) belongs in ecology. Not modelled yet.
//!
//! Animals, stubs, not implemented. Fish are the only ones today.
//! - wild game (deer, boar, birds): a second shared stock, hunted and able to be
//!   overhunted; needs habitat, which geography would give;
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

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;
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
#[allow(unused_variables, dead_code)] // one shape for all level 0s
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

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let _ = rng;
            for &(id, yields, full) in &self.of {
                out.add(id, yields.min((full - world.quantities[id].stock).max(0.0)));
            }
            out.set_city(self.availability, 1.0);
        }
    }
}
