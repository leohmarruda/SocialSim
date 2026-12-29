//! Habits, choices and preferences: what each person does with a day.
//!
//! Level 0: a share of days off work. Level 1: each day each adult picks work, rest or
//! company, pulled by need (food running short), by lasting preferences, by character if
//! the personality domain is there, and by what they did yesterday. Rest and company cost
//! a day's work; company brings more meetings. Rest buys nothing else yet.
//!
//! Every weight is a guess. Left out: choices about what to eat, buy or join, other hours
//! of the day, and habits other than repeating yesterday.
//!
//! Writes each adult's "activity": 1 work, 2 rest, 3 company.
//!
//! Future ideas:
//! - habits that are slow to change and can be picked up from others;
//! - sleep, study, care for children and the old;
//! - overwork and its cost to health.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const PREFER: u64 = 200;
const MOOD: u64 = 201;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    habit_strength: f64,   // pull towards yesterday's choice
    need_pull: f64,        // pull towards work with nothing in store; less the more there is
    food_days_wanted: f64, // food is short below this
}

pub struct Habits {
    set: Settings,
    activity: Id,
    food_days: Id,
    conscientiousness: Id,
    extraversion: Id,
    days: [u64; 3],
}

impl Habits {
    pub fn new(set: Settings) -> Self {
        Habits { set, activity: 0, food_days: 0, conscientiousness: 0, extraversion: 0, days: [0; 3] }
    }
}

impl Domain for Habits {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.activity = world.writes("activity");
        self.food_days = world.reads("food_days");
        self.conscientiousness = world.reads("conscientiousness");
        self.extraversion = world.reads("extraversion");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        // How short of food the town is, from 0 (enough) to 1 (nothing).
        let short = world.known(self.food_days, 0).map_or(0.0, |d| (1.0 - d / self.set.food_days_wanted).clamp(0.0, 1.0));
        for i in world.living().filter(|&i| world.age(i) >= 16.0) {
            let trait_of = |id: Id| world.known(id, i).unwrap_or(0.5) - 0.5;
            let last = world.of(self.activity, i) as usize;
            let score = |k: usize| {
                let lasting = rng.draw(PREFER + 100 * k as u64, i, 0);
                let pull = match k {
                    0 => 0.5 + self.set.need_pull * short + 0.4 * trait_of(self.conscientiousness),
                    1 => 0.6 * lasting,
                    _ => 0.6 * lasting + 0.4 * trait_of(self.extraversion),
                };
                let habit = if last == k + 1 { self.set.habit_strength } else { 0.0 };
                pull + habit + rng.draw(MOOD + 100 * k as u64, i, world.day)
            };
            let chosen = (0..3).max_by(|&a, &b| score(a).total_cmp(&score(b))).expect("three");
            out.set_person(self.activity, i, (chosen + 1) as f64);
            self.days[chosen] += 1;
        }
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        let all = self.days.iter().sum::<u64>().max(1) as f64;
        out.push(("share_working".into(), self.days[0] as f64 / all));
        out.push(("share_resting".into(), self.days[1] as f64 / all));
        out.push(("share_company".into(), self.days[2] as f64 / all));
        self.days = [0; 3];
    }
}

/// Level 0: on a share of days an adult does not work.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};
    const OFF: u64 = 202;

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        days_off_share: f64,
    }

    pub struct Level0 {
        set: Settings,
        activity: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, activity: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.activity = world.writes("activity");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            for i in world.living().filter(|&i| world.age(i) >= 16.0) {
                let off = rng.draw(OFF, i, world.day) < self.set.days_off_share;
                out.set_person(self.activity, i, if off { 2.0 } else { 1.0 });
            }
        }
    }
}
