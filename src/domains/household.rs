//! Households: who lives with whom, what they hold, and how they talk at home.
//!
//! A newborn joins the mother's household, partners move in together, newcomers start
//! their own, and children left without an adult are taken in. Each household has
//! savings and debts in money, which is moved and never created. Nothing borrows yet,
//! so debts stay at zero. Food is kept here too, filled by food level 2.
//!
//! Writes "household" for each person (0 is none), and per household "savings", "debts".

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const HOME: u64 = 18;
const TAKEN_IN: u64 = 19;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    adult_age: f64,
    founding_money: f64, // taken from the city's money for each adult at the start
    talk_per_day: f64,   // chance that two who live together have a real conversation
    talk_good: f64,      // chance that it goes well
}

pub struct Household {
    set: Settings,
    money: Id,
    household: Id,
    partner: Id,
    savings: Id,
    debts: Id,
    made: usize, // households ever formed; ids are not reused
    total: f64,  // money in households, for the indicator
    count: usize,
    people: usize,
}

impl Household {
    pub fn new(set: Settings) -> Self {
        Household { set, money: 0, household: 0, partner: 0, savings: 0, debts: 0, made: 0, total: 0.0, count: 0, people: 0 }
    }
}

impl Domain for Household {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.money = world.id("money")?;
        self.household = world.writes("household");
        self.partner = world.reads("partner");
        self.savings = world.writes("savings");
        self.debts = world.writes("debts");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let living: Vec<usize> = world.living().collect();
        let adult = |i: usize| world.age(i) >= self.set.adult_age;
        let mut home: Vec<usize> = (0..world.people.len()).map(|i| world.of(self.household, i) as usize).collect();
        let before = self.made;

        // Those without a household: newborns join a parent, others start their own.
        for &i in &living {
            if home[i] != 0 {
                continue;
            }
            let parent = world.people[i].parents.and_then(|(m, f)| [m, f].into_iter().find(|&p| world.people[p].alive && home[p] != 0));
            home[i] = match parent {
                Some(p) if !adult(i) => home[p],
                _ => {
                    self.made += 1;
                    self.made
                }
            };
        }
        // Partners who live apart set up together, with their own children.
        for &i in &living {
            let Some(p) = (world.of(self.partner, i) as usize).checked_sub(1) else { continue };
            // Only two who are each other's first partner set up together.
            if p < i || !world.people[p].alive || home[i] == home[p] || world.of(self.partner, p) as usize != i + 1 {
                continue;
            }
            self.made += 1;
            for &c in &living {
                let theirs = world.people[c].parents.is_some_and(|(m, f)| [m, f].contains(&i) || [m, f].contains(&p));
                if theirs && !adult(c) {
                    home[c] = self.made;
                }
            }
            (home[i], home[p]) = (self.made, self.made);
        }
        // Children with no adult at home are taken in.
        let adults: Vec<usize> = living.iter().copied().filter(|&i| adult(i)).collect();
        for &c in &living {
            if adult(c) || adults.is_empty() || adults.iter().any(|&a| home[a] == home[c]) {
                continue;
            }
            let parent = world.people[c].parents.and_then(|(m, f)| [m, f].into_iter().find(|p| adults.contains(p)));
            let carer = parent.unwrap_or(adults[(rng.draw(TAKEN_IN, c, world.day) * adults.len() as f64) as usize]);
            home[c] = home[carer];
        }

        // Money: adults who move take their part of the savings; empty households return theirs.
        let mut members: Vec<Vec<usize>> = vec![Vec::new(); self.made + 1];
        for &i in &living {
            members[home[i]].push(i);
        }
        let mut savings: Vec<f64> = (0..=self.made).map(|h| if h <= before { world.group(self.savings, h) } else { 0.0 }).collect();
        let mut old_adults = vec![0usize; self.made + 1];
        for &i in &adults {
            old_adults[world.of(self.household, i) as usize] += 1;
        }
        for &i in &adults {
            let was = world.of(self.household, i) as usize;
            if was != 0 && was != home[i] {
                let part = savings[was] / old_adults[was] as f64;
                old_adults[was] -= 1;
                savings[was] -= part;
                savings[home[i]] += part;
            }
        }
        let received = &world.quantities[self.money].received;
        for &i in &living {
            savings[home[i]] += received[i];
        }
        // Money granted to someone who has since died goes back.
        for i in (0..world.people.len()).filter(|&i| !world.people[i].alive) {
            if received[i] > 0.0 {
                out.add(self.money, received[i]);
            }
        }
        let mut held = 0.0;
        for h in 1..=self.made {
            if members[h].is_empty() && savings[h] > 0.0 {
                out.add(self.money, savings[h]);
                savings[h] = 0.0;
            }
            held += savings[h];
            out.set_group(self.savings, h, savings[h]);
            out.set_group(self.debts, h, 0.0);
        }
        if world.day == 0 {
            for &i in &adults {
                out.claim(self.money, i, self.set.founding_money);
            }
        }

        // Talk at home.
        for group in &members {
            for (n, &a) in group.iter().enumerate() {
                for &b in &group[n + 1..] {
                    let roll = rng.draw(HOME + 100 * b as u64, a, world.day);
                    if roll < self.set.talk_per_day {
                        out.meet(a, b, roll < self.set.talk_per_day * self.set.talk_good);
                    }
                }
            }
        }

        for &i in &living {
            out.set_person(self.household, i, home[i] as f64);
        }
        self.total = held;
        self.count = members.iter().filter(|m| !m.is_empty()).count();
        self.people = living.len();
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        out.push(("households".into(), self.count as f64));
        out.push(("household_size".into(), self.people as f64 / self.count.max(1) as f64));
        out.push(("money_in_households".into(), self.total));
        out.push(("money_in_city".into(), world.quantities[self.money].stock));
    }
}

/// Level 0: couples and their children live together. Nothing to set.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};
    use crate::engine::Sex;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {}

    pub struct Level0 {
        set: Settings,
        household: usize,
        partner: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, household: 0, partner: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.household = world.writes("household");
            self.partner = world.reads("partner");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let _ = rng;
            // Numbered by the woman of the house; others by themselves.
            for i in world.living() {
                let woman_of = |p: usize| {
                    let partner = (world.of(self.partner, p) as usize).checked_sub(1);
                    partner.filter(|&o| world.people[o].alive && world.people[o].sex == Sex::Female).unwrap_or(p)
                };
                let parent = world.people[i].parents.and_then(|(m, f)| [m, f].into_iter().find(|&p| world.people[p].alive));
                let home = match parent {
                    Some(p) if world.age(i) < 18.0 => woman_of(p),
                    _ => woman_of(i),
                };
                out.set_person(self.household, i, (home + 1) as f64);
            }
        }
    }
}
