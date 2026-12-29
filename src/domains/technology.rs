//! Technology: the tools and techniques the town has. New ones are innovation's business.
//!
//! Level 0: the tools multiply a day's work by a fixed factor. Level 1: the town starts
//! with its tools and keeps them only while enough skilled people can make and mend them
//! (the idea behind Henrich's account of lost technology in Tasmania, cited from memory).
//! Without knowledge_and_skills, any adult can keep them.
//!
//! All figures are guesses. Left out: separate tools, materials, repair work taking time,
//! and communication technology (see innovation.rs).
//!
//! Writes "tool_yield", what a day's work brings as a share of what it would with the
//! tools whole.
//!
//! Future ideas:
//! - separate tools that wear out and need materials;
//! - repair as work that takes time;
//! - tools that change what one person can take from nature.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    lost_yield: f64,     // share of a day's work lost with all tools gone
    keepers_needed: f64, // skilled people it takes to keep them
    years_to_lose: f64,  // time for tools nobody keeps to fall to about a third
}

pub struct Technology {
    set: Settings,
    tool_yield: Id,
    skill: Id,
    tools: f64,
}

impl Technology {
    pub fn new(set: Settings) -> Self {
        Technology { set, tool_yield: 0, skill: 0, tools: 1.0 }
    }
}

impl Domain for Technology {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if !(0.0..=1.0).contains(&self.set.lost_yield) || self.set.years_to_lose <= 0.0 || self.set.keepers_needed <= 0.0 {
            return Err("technology: lost_yield is 0 to 1, the other figures above 0".into());
        }
        self.tool_yield = world.writes("tool_yield");
        self.skill = world.reads("skill");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        let keepers = world.living().filter(|&i| world.age(i) >= 16.0 && world.known(self.skill, i).is_none_or(|s| s >= 0.8)).count();
        let kept = (keepers as f64 / self.set.keepers_needed).min(1.0);
        // Those there are keep their part of the tools; the rest wears away.
        let wear = (self.tools - kept).max(0.0) / (365.0 * self.set.years_to_lose);
        let remade = (kept - self.tools).max(0.0) / (365.0 * self.set.years_to_lose);
        self.tools = (self.tools - wear + remade).clamp(0.0, 1.0);
        out.set_city(self.tool_yield, 1.0 - self.set.lost_yield * (1.0 - self.tools));
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("tools".into(), self.tools));
    }
}

/// Level 0: the tools at hand multiply a day's work.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        yield_factor: f64,
    }

    pub struct Level0 {
        set: Settings,
        tool_yield: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, tool_yield: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.tool_yield = world.writes("tool_yield");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            out.set_city(self.tool_yield, self.set.yield_factor);
        }
    }
}
