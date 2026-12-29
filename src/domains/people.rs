//! People who fish to eat. Two states (fed, hungry) and two actions (take little, take much).
//!
//! Level 0: the module is left out.
//!
//! Future ideas:
//! - one way of dying and being born shared with demography, so the simple module can be retired.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const LUCK_STREAM: u64 = 1;

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum Behaviour {
    /// Takes much only when hungry.
    Restraint,
    /// Also takes much if someone else took much yesterday.
    Reciprocal,
    /// Always takes much.
    Greedy,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    behaviour: Behaviour,
    little: f64,
    much: f64,
    meal: f64,  // fish eaten per day
    store: f64, // most fish a person can keep
    luck: f64,  // chance that a day's fishing succeeds
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Fed,
    Hungry,
}

pub struct People {
    set: Settings,
    fish: Id,
    store: Vec<f64>, // private state
    state: Vec<State>,
    hungry_days: u64,
    days: u64,
}

impl People {
    pub fn new(set: Settings) -> Self {
        People { set, fish: 0, store: Vec::new(), state: Vec::new(), hungry_days: 0, days: 0 }
    }
}

impl Domain for People {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.fish = world.id("fish")?;
        self.store = vec![self.set.meal * 2.0; world.people.len()];
        self.state = vec![State::Fed; world.people.len()];
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let caught = &world.quantities[self.fish].received;
        let took_much = caught.iter().filter(|&&c| c > self.set.little).count();
        for i in 0..world.people.len() {
            let hungry = self.state[i] == State::Hungry || self.store[i] < self.set.meal;
            let others_took_much = took_much > (caught[i] > self.set.little) as usize;
            let much = match self.set.behaviour {
                Behaviour::Restraint => hungry,
                Behaviour::Reciprocal => hungry || others_took_much,
                Behaviour::Greedy => true,
            };
            if rng.draw(LUCK_STREAM, i, world.day) < self.set.luck {
                out.claim(self.fish, i, if much { self.set.much } else { self.set.little });
            }
        }
    }

    fn apply(&mut self, world: &World) {
        for i in 0..world.people.len() {
            let have = self.store[i] + world.quantities[self.fish].received[i];
            self.state[i] = if have >= self.set.meal { State::Fed } else { State::Hungry };
            self.store[i] = (have - self.set.meal).clamp(0.0, self.set.store);
            self.hungry_days += (self.state[i] == State::Hungry) as u64;
            self.days += 1;
        }
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("days_hungry".into(), self.hungry_days as f64 / self.days.max(1) as f64));
        (self.hungry_days, self.days) = (0, 0);
    }
}
