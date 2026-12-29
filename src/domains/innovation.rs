//! Innovation: a stub, to be designed as a module of its own.
//!
//! Expected to cover: inventions by citizens and their trial, adoption and spread of new
//! practices and tools, research and skills, and how each changes the other domains (what
//! a day's work yields, what can be built, how people travel and keep in touch).
//!
//! Only level 0 exists. It acts on level 0 industry.
//!
//! Communication technology belongs here. Not modelled yet.

/// Level 0: what a day's work yields grows by a fixed share each year.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        gain_per_year: f64,
    }

    pub struct Level0 {
        set: Settings,
        productivity: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, productivity: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.productivity = world.writes("productivity");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let _ = rng;
            out.set_city(self.productivity, (1.0 + self.set.gain_per_year).powf(world.day as f64 / 365.0));
        }
    }
}
