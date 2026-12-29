//! What adults do each day: fish while the larder is low, otherwise cut wood if the houses need it.

use crate::engine::{Domain, Id, Intents, Rng, World};
use serde::Deserialize;

const LUCK_STREAM: u64 = 1;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    adult_age: f64,
    food_days_wanted: f64,
    fish_per_day: f64,
    wood_per_day: f64,
    luck: f64,
}

pub struct Work {
    set: Settings,
    fish: Id,
    wood: Id,
    food_days: Id,
    wood_wanted: Id,
}

impl Work {
    pub fn new(set: Settings) -> Self {
        Work { set, fish: 0, wood: 0, food_days: 0, wood_wanted: 0 }
    }
}

impl Domain for Work {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.fish = world.id("fish")?;
        self.wood = world.id("wood")?;
        self.food_days = world.city_value("food_days");
        self.wood_wanted = world.city_value("wood_wanted");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let hungry = world.city(self.food_days) < self.set.food_days_wanted;
        for i in world.living().filter(|&i| world.age(i) >= self.set.adult_age) {
            if hungry {
                if rng.draw(LUCK_STREAM, i, world.day) < self.set.luck {
                    out.claim(self.fish, i, self.set.fish_per_day);
                }
            } else if world.city(self.wood_wanted) > 0.0 {
                out.claim(self.wood, i, self.set.wood_per_day);
            }
        }
    }
}
