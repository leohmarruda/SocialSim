//! Culture and arts, level 1: festivals. Every so often, if there is food in the larder, those who
//! are well gather, and each meets others they might not otherwise. A hall helps them
//! get along.
//!
//! Not modelled yet: art, music, craft, stories, language, traditions passed down and
//! changing, holidays with their own rules, the food a feast uses.
//!
//! Level 0: the module is left out.
//!
//! Future ideas:
//! - stories and songs that carry norms and memory between generations;
//! - art forms that spread, change and die out;
//! - feasts that use food and so compete with saving it.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const WHOM: u64 = 150;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    every_days: u32,
    food_days_needed: f64, // no festival while the larder holds less
}

pub struct CultureAndArts {
    set: Settings,
    food_days: Id,
    hall: Id,
    sick: Id,
    held: u32,
}

impl CultureAndArts {
    pub fn new(set: Settings) -> Self {
        CultureAndArts { set, food_days: 0, hall: 0, sick: 0, held: 0 }
    }
}

impl Domain for CultureAndArts {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if self.set.every_days == 0 {
            return Err("culture_and_arts: festivals are at least a day apart".into());
        }
        self.food_days = world.reads("food_days");
        self.hall = world.reads("hall");
        self.sick = world.reads("sick");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        if world.day % self.set.every_days != 0 || world.city(self.food_days) < self.set.food_days_needed {
            return;
        }
        let there: Vec<usize> = world.living().filter(|&i| world.age(i) >= 3.0 && world.of(self.sick, i) == 0.0).collect();
        if there.len() < 2 {
            return;
        }
        let well = if world.city(self.hall) > 0.0 { 0.9 } else { 0.8 };
        for (n, &a) in there.iter().enumerate() {
            for m in 0..2u64 {
                let mut k = (rng.draw(WHOM + 1000 * m, a, world.day) * (there.len() - 1) as f64) as usize;
                if k >= n {
                    k += 1;
                }
                out.meet(a, there[k], rng.draw(WHOM + 1000 * m + 500, a, world.day) < well);
            }
        }
        self.held += 1;
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("festivals".into(), self.held as f64));
        self.held = 0;
    }
}
