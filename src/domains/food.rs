//! A shared larder, divided by the town's eating rule. Publishes each person's hunger:
//! days' worth of food missed since their last full meal.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

/// Who eats when there is not enough.
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Sharing {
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

pub fn twice() -> f64 {
    2.0
}

pub struct Food {
    set: Settings,
    hunger: Id,
    food_days: Id,
    larder: f64,
    hungry: u64,
    person_days: u64,
}

impl Food {
    pub fn new(set: Settings) -> Self {
        Food { set, hunger: 0, food_days: 0, larder: 0.0, hungry: 0, person_days: 0 }
    }

    /// What level 0 uses.
    pub fn equal_shares() -> Self {
        Food::new(Settings { sharing: Sharing::Equal, child_weight: 1.0, adult_age: 16.0, adult_meal: 1.0, child_meal: 0.6 })
    }

    fn meal(&self, world: &World, person: usize) -> f64 {
        if world.age(person) < self.set.adult_age { self.set.child_meal } else { self.set.adult_meal }
    }
}

impl Domain for Food {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if !world.has_food() {
            return Err("the city has no quantity marked as food".into());
        }
        self.hunger = world.writes("hunger");
        self.food_days = world.writes("food_days");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        self.larder += (0..world.people.len()).map(|i| world.food_received(i)).sum::<f64>();
        let meals: Vec<(usize, f64)> = world.living().map(|i| (i, self.meal(world, i))).collect();
        let need: f64 = meals.iter().map(|m| m.1).sum();
        let (sharing, weight, young) = (self.set.sharing, self.set.child_weight, self.set.adult_age);
        for (i, got) in serve(world, sharing, weight, young, &meals, &mut self.larder) {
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

/// Divides a larder among those at the table, given each one's meal. Returns the share of
/// a meal that each got, in the order served, and takes what was eaten from the larder.
pub fn serve(
    world: &World,
    sharing: Sharing,
    child_weight: f64,
    adult_age: f64,
    meals: &[(usize, f64)],
    larder: &mut f64,
) -> Vec<(usize, f64)> {
    let mut table = meals.to_vec();
    match sharing {
        Sharing::ChildrenFirst => table.sort_by(|a, b| world.age(a.0).total_cmp(&world.age(b.0))),
        Sharing::AdultsFirst => table.sort_by(|a, b| world.age(b.0).total_cmp(&world.age(a.0))),
        Sharing::Equal | Sharing::ChildrenPriority => {}
    }
    let child = |i: usize| world.age(i) < adult_age;
    let need: f64 = table.iter().map(|m| m.1).sum();
    let enough = *larder >= need;
    // Under equal sharing, the fraction of a meal that everyone gets today.
    let fraction = if need > 0.0 { (*larder / need).min(1.0) } else { 1.0 };
    // Under children's priority, the adults' and the children's fractions.
    let (adults, children) = if enough {
        (1.0, 1.0)
    } else {
        let young: f64 = table.iter().filter(|m| child(m.0)).map(|m| m.1).sum();
        let grown = need - young;
        let weight = child_weight.max(1.0);
        let adults = *larder / (weight * young + grown);
        if weight * adults <= 1.0 {
            (adults, weight * adults)
        } else {
            // Children are full; the adults divide the rest.
            (((*larder - young) / grown).clamp(0.0, 1.0), 1.0)
        }
    };
    table
        .into_iter()
        .map(|(i, meal)| {
            let got = match sharing {
                Sharing::Equal => fraction,
                Sharing::ChildrenPriority if child(i) => children,
                Sharing::ChildrenPriority => adults,
                _ if *larder >= meal => 1.0,
                _ => 0.0,
            };
            *larder = (*larder - got * meal).max(0.0);
            (i, got)
        })
        .collect()
}

/// Level 0: the larder is shared equally. Nothing to set.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {}

    pub struct Level0 {
        set: Settings,
        table: Option<crate::domains::food::Food>,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, table: None }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            let mut table = crate::domains::food::Food::equal_shares();
            table.init(world)?;
            self.table = Some(table);
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            self.table.as_mut().expect("set up").propose(world, rng, out);
        }

        fn report(&mut self, world: &World, out: &mut Indicators) {
            self.table.as_mut().expect("set up").report(world, out);
        }
    }
}
