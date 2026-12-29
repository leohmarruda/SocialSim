//! The town's industries: adults fish while the larder is low, otherwise cut wood if
//! the houses need it. Fishing can be limited by a daily quota or a closure.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const LUCK_STREAM: u64 = 1;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    adult_age: f64,
    food_days_wanted: f64,
    fish_per_day: f64, // most one person can catch
    wood_per_day: f64,
    luck: f64,
    daily_quota: Option<f64>, // fish the whole town may take per day, shared equally; null is no limit
    closed_below: f64,        // no fishing while the stock is under this
}

pub struct Industry {
    set: Settings,
    fish: Id,
    wood: Id,
    food_days: Id,
    wood_wanted: Id,
    availability: Id, // share of a full catch that the ecology allows
    caught: f64,
    days: u64,
}

impl Industry {
    pub fn new(set: Settings) -> Self {
        Industry { set, fish: 0, wood: 0, food_days: 0, wood_wanted: 0, availability: 0, caught: 0.0, days: 0 }
    }
}

impl Domain for Industry {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.fish = world.id("fish")?;
        self.wood = world.id("wood")?;
        self.food_days = world.city_value("food_days");
        self.wood_wanted = world.city_value("wood_wanted");
        self.availability = world.city_value("fish_availability");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let adults: Vec<usize> = world.living().filter(|&i| world.age(i) >= self.set.adult_age).collect();
        let open = world.quantities[self.fish].stock >= self.set.closed_below;
        let fishing = open && world.city(self.food_days) < self.set.food_days_wanted;
        let share = self.set.daily_quota.map_or(f64::INFINITY, |q| q / adults.len().max(1) as f64);
        for i in adults {
            if fishing {
                if rng.draw(LUCK_STREAM, i, world.day) < self.set.luck {
                    let reach = self.set.fish_per_day * world.city(self.availability);
                    out.claim(self.fish, i, reach.min(share));
                }
            } else if world.city(self.wood_wanted) > 0.0 {
                out.claim(self.wood, i, self.set.wood_per_day);
            }
        }
    }

    fn apply(&mut self, world: &World) {
        self.caught += world.quantities[self.fish].received.iter().sum::<f64>();
        self.days += 1;
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("fish_caught_per_day".into(), self.caught / self.days.max(1) as f64));
        (self.caught, self.days) = (0.0, 0);
    }
}
