//! A shared larder. The youngest eat first. Publishes each person's days without food.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    adult_age: f64,
    adult_meal: f64,
    child_meal: f64,
}

pub struct Food {
    set: Settings,
    fish: Id,
    hunger: Id,
    food_days: Id,
    larder: f64,
    hungry: u64,
    person_days: u64,
}

impl Food {
    pub fn new(set: Settings) -> Self {
        Food { set, fish: 0, hunger: 0, food_days: 0, larder: 0.0, hungry: 0, person_days: 0 }
    }
}

impl Domain for Food {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.fish = world.id("fish")?;
        self.hunger = world.person_value("hunger");
        self.food_days = world.city_value("food_days");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        self.larder += world.quantities[self.fish].received.iter().sum::<f64>();
        let mut living: Vec<usize> = world.living().collect();
        living.sort_by(|&a, &b| world.age(a).total_cmp(&world.age(b)));
        let mut need = 0.0;
        for i in living {
            let meal = if world.age(i) < self.set.adult_age { self.set.child_meal } else { self.set.adult_meal };
            need += meal;
            let fed = self.larder >= meal;
            if fed {
                self.larder -= meal;
            }
            out.set_person(self.hunger, i, if fed { 0.0 } else { world.of(self.hunger, i) + 1.0 });
            self.hungry += !fed as u64;
            self.person_days += 1;
        }
        out.set_city(self.food_days, if need > 0.0 { self.larder / need } else { 0.0 });
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("days_hungry".into(), self.hungry as f64 / self.person_days.max(1) as f64));
        (self.hungry, self.person_days) = (0, 0);
    }
}
