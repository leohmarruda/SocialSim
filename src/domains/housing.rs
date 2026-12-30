//! Houses wear out, need wood, and are added when people do not fit. The youngest are housed first.
//!
//! Optionally ("clear_days") what is left of a lost house, by decay, disaster or fire, has
//! to be cleared away: while a house's worth of debris lies there, no new one can go up.
//! Industry does the clearing.
//!
//! Not modelled yet: who owns or rents a house, houses of different size and quality,
//! materials other than wood, plots and where they are, furniture, clothing.
//!
//! Future ideas:
//! - houses of different size and quality;
//! - owning, renting and building by the residents themselves;
//! - overcrowding effects on health and quarrels.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    room: f64,       // people per house
    build_wood: f64, // wood for a new house
    upkeep: f64,     // wood per house per day
    decay: f64,      // houses lost per house per day without upkeep
    /// Person-days to clear away one lost house; 0 leaves no debris.
    #[serde(default)]
    clear_days: f64,
}

pub struct Housing {
    set: Settings,
    wood: Id,
    houses: Id,
    sheltered: Id,
    wood_wanted: Id,
    damage: Id, // share of houses a disaster destroyed yesterday
    burnt: Id,  // houses a fire took, set by geography level 2
    rubble_value: Id,
    clearing: Id, // person-days of clearing done yesterday, set by industry
    rubble: f64,  // houses' worth of debris
    store: f64,
}

impl Housing {
    pub fn new(set: Settings) -> Self {
        Housing { set, wood: 0, houses: 0, sheltered: 0, wood_wanted: 0, damage: 0, burnt: 0, rubble_value: 0, clearing: 0, rubble: 0.0, store: 0.0 }
    }
}

impl Domain for Housing {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.wood = world.id("wood")?;
        self.houses = world.writes("houses");
        self.sheltered = world.writes("sheltered");
        self.wood_wanted = world.writes("wood_wanted");
        self.damage = world.reads("house_damage");
        self.burnt = world.reads("houses_burnt");
        self.rubble_value = world.writes("rubble");
        self.clearing = world.reads("clearing");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        self.store += world.quantities[self.wood].received.iter().sum::<f64>();
        let mut houses = (world.city(self.houses) * (1.0 - world.city(self.damage)) - world.city(self.burnt)).max(0.0);
        let before = world.city(self.houses);
        let upkeep = houses * self.set.upkeep;
        if self.store >= upkeep {
            self.store -= upkeep;
        } else {
            houses -= houses * self.set.decay;
        }
        if self.set.clear_days > 0.0 {
            let cleared = world.city(self.clearing) / self.set.clear_days;
            self.rubble = (self.rubble + (before - houses).max(0.0) - cleared).max(0.0);
        }
        out.set_city(self.rubble_value, self.rubble);
        let mut living: Vec<usize> = world.living().collect();
        let crowded = living.len() as f64 > (houses * self.set.room).round();
        if crowded && self.rubble < 1.0 && self.store >= self.set.build_wood {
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
        out.push(("rubble".into(), self.rubble));
    }
}

/// Level 0: how many fit in a house, and the wood it takes to build one. Houses do not wear.
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        room: f64,
        build_wood: f64,
    }

    pub struct Level0 {
        set: Settings,
        wood: usize,
        houses: usize,
        sheltered: usize,
        wanted: usize,
        store: f64,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, wood: 0, houses: 0, sheltered: 0, wanted: 0, store: 0.0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.wood = world.id("wood")?;
            self.houses = world.writes("houses");
            self.sheltered = world.writes("sheltered");
            self.wanted = world.writes("wood_wanted");
            Ok(())
        }

        fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
            self.store += world.quantities[self.wood].received.iter().sum::<f64>();
            let mut houses = world.city(self.houses);
            let living: Vec<usize> = world.living().collect();
            let crowded = living.len() as f64 > houses * self.set.room;
            if crowded && self.store >= self.set.build_wood {
                self.store -= self.set.build_wood;
                houses += 1.0;
            }
            for (n, i) in living.into_iter().enumerate() {
                out.set_person(self.sheltered, i, ((n as f64) < houses * self.set.room) as u8 as f64);
            }
            out.set_city(self.wanted, if crowded { (self.set.build_wood - self.store).max(0.0) } else { 0.0 });
            out.set_city(self.houses, houses);
        }

        fn report(&mut self, world: &World, out: &mut Indicators) {
            out.push(("houses".into(), world.city(self.houses)));
        }
    }
}
