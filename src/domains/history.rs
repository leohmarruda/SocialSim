//! History, a stub: what a community remembers together.
//!
//! Expected to cover: events recorded or retold (founding, disasters, famines, wars, great
//! people), who keeps them and how (elders, writing), how they are forgotten or changed,
//! and what they do to the living: trust in institutions, enmity between groups, customs
//! justified by the past.
//!
//! Borders: what one person remembers is in `memory`; art, ritual and tradition are in
//! `culture`; record keeping for decisions is in `politics`.
//!
//! Level 1: living memory of hard times. A hard day is one on which many go hungry; those
//! old enough remember it for life, and the memory fades only as they die or move away.
//! The more who remember, the less people are tempted to break the catch limit (needs the
//! values domain). Nothing is sourced; all figures are guesses.
//!
//! Writes the city value "restraint".
//!
//! Level 0: the module is left out.
//!
//! Future ideas:
//! - records and storytellers that keep memory beyond the witnesses;
//! - contested versions of the past between groups;
//! - anniversaries that renew old lessons or old grudges.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    hard_share: f64,     // share of the town going hungry that makes a day worth remembering
    remember_from: f64,  // age in years from which it is remembered
    effect: f64,         // share of temptation removed when everyone remembers
}

pub struct History {
    set: Settings,
    hunger: Id,
    restraint: Id,
    saw: Vec<bool>,
    memory: f64,
}

impl History {
    pub fn new(set: Settings) -> Self {
        History { set, hunger: 0, restraint: 0, saw: Vec::new(), memory: 0.0 }
    }
}

impl Domain for History {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if !(0.0..=1.0).contains(&self.set.effect) {
            return Err("history: effect is 0 to 1".into());
        }
        self.hunger = world.reads("hunger");
        self.restraint = world.writes("restraint");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        self.saw.resize(world.people.len(), false);
        let alive = world.living().count().max(1) as f64;
        let hungry = world.living().filter(|&i| world.of(self.hunger, i) > 0.0).count();
        if hungry > 0 && hungry as f64 >= self.set.hard_share * alive {
            for i in world.living().filter(|&i| world.age(i) >= self.set.remember_from) {
                self.saw[i] = true;
            }
        }
        self.memory = world.living().filter(|&i| self.saw[i]).count() as f64 / alive;
        out.set_city(self.restraint, self.set.effect * self.memory);
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("crisis_memory".into(), self.memory));
    }
}
