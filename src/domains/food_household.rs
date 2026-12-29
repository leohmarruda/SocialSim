//! Food, level 2: each household keeps its own larder, filled by what its members catch
//! and divided at home by the eating rule. A household may give away what it does not
//! need to those who have none.
//!
//! Reads "household". Writes per household "food", for each person "hunger" and
//! "pantry_days", and for the city "food_days".
//!
//! Future ideas:
//! - giving that depends on ties and past favours;
//! - gardens and private stores;
//! - households that hoard in bad times.

use crate::domains::food::{serve, Sharing};
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    sharing: Sharing,
    #[serde(default = "crate::domains::food::twice")]
    child_weight: f64,
    adult_age: f64,
    adult_meal: f64,
    child_meal: f64,
    /// Food beyond this many days is given to households that have run out. Null: never.
    give_above_days: Option<f64>,
}

pub struct HouseholdFood {
    set: Settings,
    hunger: Id,
    household: Id,
    store: Id,
    pantry_days: Id,
    food_days: Id,
    outside: Id,
    loose: f64, // food of nobody's household: new catches before one exists, and leftovers
    hungry: u64,
    person_days: u64,
    given: f64,
}

impl HouseholdFood {
    pub fn new(set: Settings) -> Self {
        HouseholdFood { set, hunger: 0, household: 0, store: 0, pantry_days: 0, food_days: 0, outside: 0, loose: 0.0, hungry: 0, person_days: 0, given: 0.0 }
    }

    fn meal(&self, world: &World, person: usize) -> f64 {
        if world.age(person) < self.set.adult_age { self.set.child_meal } else { self.set.adult_meal }
    }
}

impl Domain for HouseholdFood {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if !world.has_food() {
            return Err("the city has no quantity marked as food".into());
        }
        self.hunger = world.writes("hunger");
        self.household = world.reads("household");
        self.pantry_days = world.writes("pantry_days");
        self.store = world.writes("food");
        self.food_days = world.writes("food_days");
        self.outside = world.reads("food_from_outside");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        let home = |i: usize| world.of(self.household, i) as usize;
        // Over everyone, since someone who has just died may still have brought food in.
        let top = (0..world.people.len()).map(home).max().unwrap_or(0).max(world.groups(self.store).saturating_sub(1));
        let mut members: Vec<Vec<usize>> = vec![Vec::new(); top + 1];
        for i in world.living() {
            members[home(i)].push(i);
        }
        let mut larder: Vec<f64> = (0..=top).map(|h| world.group(self.store, h)).collect();
        for i in 0..world.people.len() {
            let got = world.food_received(i);
            if got > 0.0 {
                larder[home(i)] += got;
            }
        }
        // An empty household's food, and anything outside a household, is pooled.
        for h in 0..=top {
            if h == 0 || members[h].is_empty() {
                self.loose += larder[h];
                larder[h] = 0.0;
            }
        }
        let need: Vec<f64> = members.iter().map(|m| m.iter().map(|&i| self.meal(world, i)).sum()).collect();
        self.loose += world.city(self.outside);
        // The pool goes first to households that have run out, then gifts follow.
        if let Some(keep) = self.set.give_above_days {
            for h in 1..=top {
                let spare = larder[h] - keep * need[h];
                if need[h] > 0.0 && spare > 0.0 {
                    larder[h] -= spare;
                    self.loose += spare;
                    self.given += spare;
                }
            }
        }
        for h in 1..=top {
            let short = need[h] - larder[h];
            if !members[h].is_empty() && short > 0.0 {
                let gift = short.min(self.loose);
                larder[h] += gift;
                self.loose -= gift;
            }
        }

        let (mut total, mut all_need) = (self.loose, 0.0);
        for h in 0..=top {
            if h > 0 && !members[h].is_empty() {
                let (sharing, weight, young) = (self.set.sharing, self.set.child_weight, self.set.adult_age);
                let meals: Vec<(usize, f64)> = members[h].iter().map(|&i| (i, self.meal(world, i))).collect();
                for (i, got) in serve(world, sharing, weight, young, &meals, &mut larder[h]) {
                    let fed = got >= 1.0;
                    out.set_person(self.hunger, i, if fed { 0.0 } else { world.of(self.hunger, i) + (1.0 - got) });
                    out.set_person(self.pantry_days, i, larder[h] / need[h]);
                    self.hungry += !fed as u64;
                    self.person_days += 1;
                }
            }
            out.set_group(self.store, h, larder[h]);
            total += larder[h];
            all_need += need[h];
        }
        out.set_city(self.food_days, if all_need > 0.0 { total / all_need } else { 0.0 });
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("days_hungry".into(), self.hungry as f64 / self.person_days.max(1) as f64));
        out.push(("food_given".into(), self.given));
        (self.hungry, self.person_days, self.given) = (0, 0, 0.0);
    }
}
