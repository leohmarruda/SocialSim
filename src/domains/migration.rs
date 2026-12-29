//! Migration, level 0: people arrive and leave at constant yearly rates, whatever
//! the state of the town.

use crate::engine::{Domain, Indicators, Intents, Rng, Sex, World};
use serde::Deserialize;

const ARRIVAL: u64 = 5;
const DEPARTURE: u64 = 11;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    arrivals_per_year: f64,
    departures_per_year: f64, // adults leaving the town, chosen at random
    adult_age: f64,
    youngest_arrival: f64,
    oldest_arrival: f64,
}

pub struct Migration {
    set: Settings,
    arrivals: u32,
    departures: u32,
    ever_left: bool,
}

impl Migration {
    pub fn new(set: Settings) -> Self {
        Migration { set, arrivals: 0, departures: 0, ever_left: false }
    }
}

impl Domain for Migration {
    fn init(&mut self, _: &mut World) -> Result<(), String> {
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let day = world.day;
        if rng.draw(ARRIVAL, 0, day) < self.set.arrivals_per_year / 365.0 {
            let sex = if rng.draw(ARRIVAL, 1, day) < 0.5 { Sex::Female } else { Sex::Male };
            let span = self.set.oldest_arrival - self.set.youngest_arrival;
            out.join(sex, self.set.youngest_arrival + span * rng.draw(ARRIVAL, 2, day), None);
            self.arrivals += 1;
        }
        if rng.draw(DEPARTURE, 0, day) < self.set.departures_per_year / 365.0 {
            let adults: Vec<usize> = world.living().filter(|&i| world.age(i) >= self.set.adult_age).collect();
            if !adults.is_empty() {
                let who = adults[(rng.draw(DEPARTURE, 1, day) * adults.len() as f64) as usize];
                out.leave(who);
                self.departures += 1;
                self.ever_left = true;
            }
        }
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("arrivals".into(), self.arrivals as f64));
        out.push(("departures".into(), self.departures as f64));
        (self.arrivals, self.departures) = (0, 0);
    }

    fn explain(&self, world: &World) -> Option<&'static str> {
        (self.ever_left && world.living().next().is_none()).then_some("some_left")
    }
}
