//! A shared larder, divided by the town's eating rule. Publishes each person's hunger:
//! days' worth of food missed since their last full meal.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

/// Who eats when there is not enough.
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum Sharing {
    /// Youngest first, each getting a full meal while the food lasts.
    ChildrenFirst,
    /// Oldest first.
    AdultsFirst,
    /// Everyone gets the same fraction of a meal.
    Equal,
    /// Children get a larger fraction than adults, but adults are never left with
    /// nothing while there is food. Some priority for children has field support
    /// (research/behaviour-sources.md); the weight itself is a guess.
    ChildrenPriority,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    sharing: Sharing,
    #[serde(default = "twice")]
    child_weight: f64, // under children_priority, a child's fraction over an adult's
    adult_age: f64,
    adult_meal: f64,
    child_meal: f64,
}

fn twice() -> f64 {
    2.0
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

    fn meal(&self, world: &World, person: usize) -> f64 {
        if world.age(person) < self.set.adult_age { self.set.child_meal } else { self.set.adult_meal }
    }
}

impl Food {
    fn weighted(&self, world: &World, living: &[usize], need: f64) -> (f64, f64) {
        if self.larder >= need {
            return (1.0, 1.0);
        }
        let young: f64 = living.iter().filter(|&&i| world.age(i) < self.set.adult_age).map(|&i| self.meal(world, i)).sum();
        let grown = need - young;
        let w = self.set.child_weight.max(1.0);
        let adults = self.larder / (w * young + grown);
        if w * adults <= 1.0 {
            (adults, w * adults)
        } else {
            // Children are full; the adults divide the rest.
            (((self.larder - young) / grown).clamp(0.0, 1.0), 1.0)
        }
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
        match self.set.sharing {
            Sharing::ChildrenFirst => living.sort_by(|&a, &b| world.age(a).total_cmp(&world.age(b))),
            Sharing::AdultsFirst => living.sort_by(|&a, &b| world.age(b).total_cmp(&world.age(a))),
            Sharing::Equal | Sharing::ChildrenPriority => {}
        }
        let need: f64 = living.iter().map(|&i| self.meal(world, i)).sum();
        // Under equal sharing, the fraction of a meal that everyone gets today.
        let fraction = if need > 0.0 { (self.larder / need).min(1.0) } else { 1.0 };
        // Under children's priority: the adults' and children's fractions.
        let (adults, children) = self.weighted(world, &living, need);
        for i in living {
            let meal = self.meal(world, i);
            let got = match self.set.sharing {
                Sharing::Equal => fraction,
                Sharing::ChildrenPriority if world.age(i) < self.set.adult_age => children,
                Sharing::ChildrenPriority => adults,
                _ if self.larder >= meal => 1.0,
                _ => 0.0,
            };
            self.larder = (self.larder - got * meal).max(0.0);
            let fed = got >= 1.0;
            out.set_person(self.hunger, i, if fed { 0.0 } else { world.of(self.hunger, i) + (1.0 - got) });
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
