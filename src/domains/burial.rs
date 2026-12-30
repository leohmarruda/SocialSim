//! The dead, in every town: each body has to be buried (or otherwise laid to rest), and close
//! family mourn. Close family are parents, children, siblings, grandparents, grandchildren,
//! aunts, uncles, nieces, nephews and anyone bonded to the dead.
//!
//! By default a burial takes no work, mourning takes none either, and nothing is lost by
//! waiting, so only the burials and the mourners are recorded. An experiment sets what they
//! cost. Burying takes "dig_days" of work, shared by those able, and until a body is buried
//! it raises everyone's risk of dying. Mourners get less done while they mourn.
//!
//! Publishes "death_duty" (the share of each person's day taken by burying or mourning) and
//! "unburied" (bodies waiting; demography takes the risk from there). Every figure is a guess.
//! What people feel about a death is in motivation.
//!
//! Future ideas:
//! - rites that differ by religion and custom, and gatherings that hold the town together;
//! - burial grounds as places, and other ways than burial;
//! - mourning that depends on how close the two were, and on the age of the dead.

use crate::domains::shared::kinship::kin;
use crate::domains::vocabulary::BONDS;
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;
use std::collections::VecDeque;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Settings {
    dig_days: f64,      // person-days of work to bury one body
    mourning_days: u32, // how long close family mourn
    work_lost: f64,     // share of a mourner's work that is not done
    digger_age: f64,    // from this age people help to bury
}

impl Default for Settings {
    fn default() -> Self {
        Settings { dig_days: 0.0, mourning_days: 30, work_lost: 0.0, digger_age: 16.0 }
    }
}

pub struct Burial {
    set: Settings,
    duty: Id,
    unburied: Id,
    sick: Id,
    bodies: VecDeque<f64>,    // work still needed for each, oldest first
    mourns_until: Vec<u32>,   // the first day each person no longer mourns
    burials: u32,
    mourner_days: u64,
    person_days: u64,
}

impl Burial {
    pub fn new(set: Settings) -> Self {
        Burial { set, duty: 0, unburied: 0, sick: 0, bodies: VecDeque::new(), mourns_until: Vec::new(), burials: 0, mourner_days: 0, person_days: 0 }
    }
}

impl Domain for Burial {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.duty = world.writes("death_duty");
        self.unburied = world.writes("unburied");
        self.sick = world.reads("sick");
        world.reads_relation(BONDS);
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        let day = world.day;
        self.mourns_until.resize(world.people.len(), 0);
        // Those who moved away leave no body and are not mourned here.
        for d in world.gone_yesterday().filter(|&d| world.people[d].gone.is_some_and(|(_, moved)| !moved)) {
            self.bodies.push_back(self.set.dig_days);
            let bonded: Vec<usize> = world.links(BONDS, d).iter().map(|l| l.other).collect();
            for i in world.living().filter(|&i| bonded.contains(&i) || kin(world, i, d)) {
                self.mourns_until[i] = day + self.set.mourning_days;
            }
        }

        let diggers: Vec<usize> = world.living().filter(|&i| world.age(i) >= self.set.digger_age && world.of(self.sick, i) == 0.0).collect();
        let needed: f64 = self.bodies.iter().sum();
        // Each gives at most the day.
        let share = if diggers.is_empty() { 0.0 } else { (needed / diggers.len() as f64).min(1.0) };
        let mut work = share * diggers.len() as f64;
        while let Some(body) = self.bodies.front_mut() {
            // A hair's breadth left over from the sums is a finished grave.
            if *body > work + 1e-9 {
                *body -= work;
                break;
            }
            work -= *body;
            self.bodies.pop_front();
            self.burials += 1;
        }
        out.set_city(self.unburied, self.bodies.len() as f64);

        let mut digging = vec![false; world.people.len()];
        diggers.iter().for_each(|&i| digging[i] = true);
        for i in world.living() {
            let mourning = day < self.mourns_until[i];
            self.mourner_days += mourning as u64;
            self.person_days += 1;
            let buried: f64 = if digging[i] { share } else { 0.0 };
            let lost = if mourning { self.set.work_lost } else { 0.0 };
            out.set_person(self.duty, i, buried.max(lost).clamp(0.0, 1.0));
        }
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("burials".into(), self.burials as f64));
        out.push(("unburied".into(), self.bodies.len() as f64));
        out.push(("mourning_share".into(), self.mourner_days as f64 / self.person_days.max(1) as f64));
        (self.burials, self.mourner_days, self.person_days) = (0, 0, 0);
    }
}
