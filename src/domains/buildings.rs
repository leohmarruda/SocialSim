//! Public buildings, level 1. When there is wood to spare and enough people, the town
//! builds the next one it lacks: a granary, a clinic, a hall, a school. Without wood for
//! upkeep they fall down. Homes belong to the housing domain.
//!
//! Writes the city values "granary", "clinic", "hall", "school" (1 standing, 0 not).
//! The clinic helps the sick, the hall festivals, the school gives children a place; the
//! granary does nothing yet.
//!
//! Not modelled yet: workshops, shops, places of worship, meeting places for institutions,
//! roads and paths, wells, demolition, land and plots, who does the building, a fire
//! brigade.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const NAMES: [&str; 4] = ["granary", "clinic", "hall", "school"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    wood_to_build: f64,
    upkeep_per_day: f64, // wood for each
    from_population: usize,
}

pub struct Buildings {
    set: Settings,
    wood: Id,
    standing: [Id; 4],
}

impl Buildings {
    pub fn new(set: Settings) -> Self {
        Buildings { set, wood: 0, standing: [0; 4] }
    }
}

impl Domain for Buildings {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.wood = world.id("wood")?;
        self.standing = NAMES.map(|n| world.writes(n));
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        let stock = world.quantities[self.wood].stock;
        let mut used = 0.0;
        for id in self.standing {
            if world.city(id) > 0.0 {
                if stock - used >= self.set.upkeep_per_day {
                    used += self.set.upkeep_per_day;
                } else {
                    out.set_city(id, 0.0);
                }
            }
        }
        // Looked at once a month, keeping as much again in reserve.
        if world.day % 30 == 0 && world.living().count() >= self.set.from_population && stock - used >= 2.0 * self.set.wood_to_build {
            if let Some(&id) = self.standing.iter().find(|&&id| world.city(id) == 0.0) {
                used += self.set.wood_to_build;
                out.set_city(id, 1.0);
            }
        }
        out.add(self.wood, -used);
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        out.push(("public_buildings".into(), self.standing.iter().filter(|&&id| world.city(id) > 0.0).count() as f64));
    }
}

/// Level 0: the public buildings that stand, fixed.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        standing: Vec<String>,
    }

    pub struct Level0 {
        set: Settings,
        ids: Vec<usize>,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, ids: Vec::new() }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            for name in &self.set.standing {
                if !["granary", "clinic", "hall", "school"].contains(&name.as_str()) {
                    return Err(format!("buildings: there is no '{name}'"));
                }
                self.ids.push(world.writes(name));
            }
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let _ = (world, rng);
            for &id in &self.ids {
                out.set_city(id, 1.0);
            }
        }
    }
}
