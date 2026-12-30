//! Courts: cases wait, are heard a few at a time, and end in a finding that may be right
//! or wrong. A person found to have been violent is confined and does no violence
//! meanwhile. The chance of a finding also applies to those caught breaking the catch
//! limit. A violent act reaches the court if the police learn of it.
//!
//! Not modelled yet: judges, false accusations, penalties other than confinement,
//! unfairness between people. All figures are guesses.
//!
//! Level 0: the module is left out.
//!
//! Writes "confined_until" for each person and the city value "conviction".
//!
//! Future ideas:
//! - judges who can be partial to friends or bribed;
//! - false accusations and wrongful findings;
//! - fines, restitution and banishment, and mediation before a trial.

use crate::engine::{Act, Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;
use std::collections::VecDeque;

const REPORTED: u64 = 245;
const FOUND: u64 = 243;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    reported_without_police: f64,
    delay_days: u32,
    cases_per_day_per_1000: f64,
    conviction: f64, // chance the guilty are found so
    confinement_days: f64,
}

pub struct Courts {
    set: Settings,
    coverage: Id,
    confined: Id,
    conviction: Id,
    waiting: VecDeque<(u32, usize)>, // day it was brought, and against whom
    room: f64,                       // hearings saved up
    heard: u32,
    convicted: u32,
}

impl Courts {
    pub fn new(set: Settings) -> Self {
        Courts { set, coverage: 0, confined: 0, conviction: 0, waiting: VecDeque::new(), room: 0.0, heard: 0, convicted: 0 }
    }
}

impl Domain for Courts {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        let s = &self.set;
        if !(0.0..=1.0).contains(&s.conviction) || !(0.0..=1.0).contains(&s.reported_without_police) || s.cases_per_day_per_1000 < 0.0 {
            return Err("courts: chances are 0 to 1, cases not below 0".into());
        }
        self.coverage = world.reads("police_coverage");
        self.confined = world.writes("confined_until");
        self.conviction = world.writes("conviction");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let day = world.day;
        let learns = world.known(self.coverage, 0).unwrap_or(self.set.reported_without_police);
        for c in &world.contacts {
            if matches!(c.act, Act::Assault | Act::SexualViolence) && rng.draw(REPORTED, c.a * 31 + c.b, day) < learns {
                self.waiting.push_back((day, c.a));
            }
        }
        let daily = self.set.cases_per_day_per_1000 * world.living().count() as f64 / 1000.0;
        self.room = (self.room + daily).min(daily.max(1.0));
        while self.room >= 1.0 && self.waiting.front().is_some_and(|c| day >= c.0 + self.set.delay_days) {
            let (_, who) = self.waiting.pop_front().expect("a case");
            if !world.people[who].alive() {
                continue;
            }
            self.room -= 1.0;
            self.heard += 1;
            if rng.draw(FOUND, who, day) < self.set.conviction {
                out.set_person(self.confined, who, day as f64 + self.set.confinement_days);
                self.convicted += 1;
            }
        }
        out.set_city(self.conviction, self.set.conviction);
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("cases_heard".into(), self.heard as f64));
        out.push(("convictions".into(), self.convicted as f64));
        out.push(("cases_waiting".into(), self.waiting.len() as f64));
        (self.heard, self.convicted) = (0, 0);
    }
}
