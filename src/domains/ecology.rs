//! Logistic regrowth of any renewable quantity.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growth {
    rate: f64,
    capacity: f64,
}

pub struct Ecology {
    set: BTreeMap<String, Growth>,
    ids: Vec<Id>,
}

impl Ecology {
    pub fn new(set: BTreeMap<String, Growth>) -> Self {
        Ecology { set, ids: Vec::new() }
    }
}

impl Domain for Ecology {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.ids = self.set.keys().map(|name| world.id(name)).collect::<Result<_, _>>()?;
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        for (g, &id) in self.set.values().zip(&self.ids) {
            let stock = world.quantities[id].stock;
            out.add(id, g.rate * stock * (1.0 - stock / g.capacity));
        }
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let mut collapsed = false;
        for ((name, g), &id) in self.set.iter().zip(&self.ids) {
            let stock = world.quantities[id].stock;
            out.push((format!("{name}_left"), stock));
            collapsed |= stock < 0.01 * g.capacity;
        }
        out.push(("collapsed".into(), collapsed as u8 as f64));
    }
}
