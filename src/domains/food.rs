//! A shared larder, divided by the town's eating rule. Publishes each person's hunger:
//! days' worth of food missed since their last full meal.
//!
//! Future ideas:
//! - several foods with different nutrition;
//! - drying, salting and other ways to slow spoilage;
//! - sharing rules the town can vote to change.

pub mod level2;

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
    /// Share of the larder that spoils each day; 0 keeps food for ever.
    #[serde(default)]
    spoils_per_day: f64,
}

pub fn twice() -> f64 {
    2.0
}

pub struct Food {
    set: Settings,
    hunger: Id,
    food_days: Id,
    outside: Id,
    larder: f64,
    hungry: u64,
    person_days: u64,
    account: Account,
}

impl Food {
    pub fn new(set: Settings) -> Self {
        Food { set, hunger: 0, food_days: 0, outside: 0, larder: 0.0, hungry: 0, person_days: 0, account: Account::default() }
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
        self.outside = world.reads("food_from_outside");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        self.larder *= 1.0 - self.set.spoils_per_day;
        self.larder += (0..world.people.len()).map(|i| world.food_received(i)).sum::<f64>() + world.city(self.outside);
        let meals: Vec<(usize, f64)> = world.living().map(|i| (i, self.meal(world, i))).collect();
        let need: f64 = meals.iter().map(|m| m.1).sum();
        let (sharing, weight, young) = (self.set.sharing, self.set.child_weight, self.set.adult_age);
        for (i, got) in serve(world, sharing, weight, young, &meals, &mut self.larder) {
            let meal = self.meal(world, i);
            self.account.add(got, meal);
            let fed = full(got, 1.0);
            out.set_person(self.hunger, i, if fed { 0.0 } else { world.of(self.hunger, i) + (1.0 - got) });
            self.hungry += !fed as u64;
            self.person_days += 1;
        }
        out.set_city(self.food_days, if need > 0.0 { self.larder / need } else { 0.0 });
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("days_hungry".into(), self.hungry as f64 / self.person_days.max(1) as f64));
        self.account.report(self.person_days, out);
        (self.hungry, self.person_days) = (0, 0);
    }
}

/// What was eaten against what was needed, and the person-days with less than half a meal,
/// since the last record. The sustainability test reads these.
#[derive(Default)]
struct Account {
    eaten: f64,
    needed: f64,
    under_half: u64,
}

impl Account {
    /// One person's day: the share of a meal they got, and the size of their meal.
    fn add(&mut self, got: f64, meal: f64) {
        self.eaten += got * meal;
        self.needed += meal;
        self.under_half += (got < 0.5) as u64;
    }

    fn report(&mut self, person_days: u64, out: &mut Indicators) {
        out.push(("food_eaten".into(), self.eaten));
        out.push(("meals_needed".into(), self.needed));
        out.push(("days_under_half".into(), self.under_half as f64 / person_days.max(1) as f64));
        *self = Account::default();
    }
}

/// Whether there is enough for a meal. Shares are sums of fractions, so a hair short of a
/// full meal is a full meal.
pub fn full(food: f64, meal: f64) -> bool {
    food >= meal - 1e-9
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
                _ if full(*larder, meal) => 1.0,
                _ => 0.0,
            };
            *larder = (*larder - got * meal).max(0.0);
            (i, got)
        })
        .collect()
}

/// Level 0: each keeps what they bring in, a couple pools it, parents feed their children,
/// and whoever has more than three days' food gives part of the rest to those they have
/// ties with who are short. One input: that part.
pub mod level0 {
    use crate::domains::food::{full, Account};
    use crate::domains::vocabulary::{BONDS, TIES};
    use crate::engine::{Domain, Indicators, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        give_share: f64,
    }

    pub struct Level0 {
        set: Settings,
        hunger: usize,
        pantry_days: usize,
        food_days: usize,
        outside: usize,
        store: Vec<f64>,
        given: f64,
        hungry: u64,
        person_days: u64,
        account: Account,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, hunger: 0, pantry_days: 0, food_days: 0, outside: 0, store: Vec::new(), given: 0.0, hungry: 0, person_days: 0, account: Account::default() }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            if !world.has_food() {
                return Err("the city has no quantity marked as food".into());
            }
            self.hunger = world.writes("hunger");
            self.pantry_days = world.writes("pantry_days");
            self.food_days = world.writes("food_days");
            self.outside = world.reads("food_from_outside");
            world.reads_relation(BONDS);
            world.reads_relation(TIES);
            Ok(())
        }

        fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
            let n = world.people.len();
            self.store.resize(n, 0.0);
            for i in 0..n {
                self.store[i] += world.food_received(i);
            }
            // Whose store each one eats from: a child eats from a parent's, the fuller one.
            let alive = |p: usize| world.people[p].alive();
            let feeder: Vec<usize> = (0..n)
                .map(|i| {
                    let parents = world.people[i].parent_ids().filter(|&p| alive(p));
                    let fuller = parents.max_by(|&a, &b| self.store[a].total_cmp(&self.store[b]));
                    fuller.filter(|_| world.age(i) < 16.0).unwrap_or(i)
                })
                .collect();
            let meal = |i: usize| if world.age(i) < 16.0 { 0.6 } else { 1.0 };
            let mut need = vec![0.0; n];
            for i in world.living() {
                need[feeder[i]] += meal(i);
            }
            // Help from outside is shared out by need.
            let all: f64 = need.iter().sum();
            if all > 0.0 {
                for i in 0..n {
                    self.store[i] += world.city(self.outside) * need[i] / all;
                }
            }
            // A couple pools what it has, in proportion to what each must feed.
            for a in world.living() {
                if let Some(b) = world.links(BONDS, a).first().map(|l| l.other).filter(|&b| b > a && alive(b)) {
                    let (both, wanted) = (self.store[a] + self.store[b], need[a] + need[b]);
                    if wanted > 0.0 {
                        self.store[a] = both * need[a] / wanted;
                        self.store[b] = both - self.store[a];
                    }
                }
            }
            // Those with plenty help those they know who are short.
            for giver in world.living() {
                let mut spare = self.set.give_share * (self.store[giver] - 3.0 * need[giver]).max(0.0);
                for tie in world.links(TIES, giver) {
                    let short = (need[tie.other] - self.store[tie.other]).max(0.0);
                    let gift = short.min(spare);
                    if gift > 0.0 && alive(tie.other) {
                        self.store[giver] -= gift;
                        self.store[tie.other] += gift;
                        spare -= gift;
                        self.given += gift;
                    }
                }
            }
            let fraction: Vec<f64> = (0..n).map(|i| if need[i] > 0.0 { (self.store[i] / need[i]).min(1.0) } else { 1.0 }).collect();
            let (mut stored, mut wanted) = (0.0, 0.0);
            for i in world.living() {
                let got = fraction[feeder[i]];
                self.account.add(got, meal(i));
                let fed = full(got, 1.0);
                out.set_person(self.hunger, i, if fed { 0.0 } else { world.of(self.hunger, i) + (1.0 - got) });
                self.hungry += !fed as u64;
                self.person_days += 1;
            }
            for i in world.living() {
                if need[i] > 0.0 {
                    self.store[i] = (self.store[i] - need[i]).max(0.0);
                }
                stored += self.store[i];
                wanted += need[i];
            }
            for i in world.living() {
                let at = feeder[i];
                out.set_person(self.pantry_days, i, if need[at] > 0.0 { self.store[at] / need[at] } else { 0.0 });
            }
            out.set_city(self.food_days, if wanted > 0.0 { stored / wanted } else { 0.0 });
        }

        fn report(&mut self, _: &World, out: &mut Indicators) {
            out.push(("days_hungry".into(), self.hungry as f64 / self.person_days.max(1) as f64));
            out.push(("food_given".into(), self.given));
            self.account.report(self.person_days, out);
            (self.hungry, self.person_days, self.given) = (0, 0, 0.0);
        }
    }
}

#[cfg(test)]
#[test]
fn rounding_does_not_count_as_a_missed_meal() {
    // Three meals of a tenth add up to a hair more than 0.3.
    assert!(full(0.3 / (0.1 + 0.1 + 0.1), 1.0));
    assert!(!full(0.999, 1.0));
}
