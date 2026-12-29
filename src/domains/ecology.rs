//! Ecology, level 1: logistic regrowth of any renewable quantity. Fish are always as easy to catch.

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
        self.availability = world.city_value("fish_availability");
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
