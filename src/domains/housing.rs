//! Houses wear out, need wood, and are added when people do not fit. The youngest are housed first.
//!
//! Not modelled yet: who owns or rents a house, houses of different size and quality,
//! materials other than wood, plots and where they are, furniture, clothing.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    room: f64,       // people per house
    build_wood: f64, // wood for a new house
    upkeep: f64,     // wood per house per day
    decay: f64,      // houses lost per house per day without upkeep
}

pub struct Housing {
    set: Settings,
    wood: Id,
    houses: Id,
    sheltered: Id,
    wood_wanted: Id,
    damage: Id, // share of houses a disaster destroyed yesterday
    store: f64,
}

impl Housing {
    pub fn new(set: Settings) -> Self {
        Housing { set, wood: 0, houses: 0, sheltered: 0, wood_wanted: 0, damage: 0, store: 0.0 }
    }
}

impl Domain for Housing {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.wood = world.id("wood")?;
        self.houses = world.city_value("houses");
        self.sheltered = world.person_value("sheltered");
        self.wood_wanted = world.city_value("wood_wanted");
        self.damage = world.city_value("house_damage");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        self.store += world.quantities[self.wood].received.iter().sum::<f64>();
        let mut houses = world.city(self.houses) * (1.0 - world.city(self.damage));
        let upkeep = houses * self.set.upkeep;
        if self.store >= upkeep {
            self.store -= upkeep;
        } else {
            houses -= houses * self.set.decay;
        }
        let mut living: Vec<usize> = world.living().collect();
        let crowded = living.len() as f64 > (houses * self.set.room).round();
        if crowded && self.store >= self.set.build_wood {
            self.store -= self.set.build_wood;
            houses += 1.0;
        }
        living.sort_by(|&a, &b| world.age(a).total_cmp(&world.age(b)));
        let places = (houses * self.set.room).round() as usize;
        for (n, i) in living.into_iter().enumerate() {
            out.set_person(self.sheltered, i, (n < places) as u8 as f64);
        }
        // A month of upkeep in reserve, plus a new house when crowded.
        let goal = houses * self.set.upkeep * 30.0 + if crowded { self.set.build_wood } else { 0.0 };
        out.set_city(self.wood_wanted, (goal - self.store).max(0.0));
        out.set_city(self.houses, houses);
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        out.push(("houses".into(), world.city(self.houses)));
    }
}
