//! Health, level 1: one unnamed infectious illness. People catch it from outside or from
//! someone sick they meet, cannot work while ill, and may die of it. The young, the old,
//! the hungry and the cold do worse; a clinic helps. Survivors are immune for a year.
//! All figures are guesses.
//!
//! Writes "sick" (days of illness left, 0 is well) for each person.
//!
//! Not modelled yet: chronic illness, injury, childbirth, doctors and medicine, sanitation,
//! water, nutrition, more than one disease, vaccination.
//!
//! Sanitation and nutrition belong here. Not modelled yet.
//!
//! Future ideas:
//! - several illnesses, chronic conditions and injuries;
//! - healers, remedies, sanitation and vaccination;
//! - care by family that costs working days.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const CATCH: u64 = 130;
const DIE: u64 = 131;
const PASS: u64 = 132;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    illness_per_person_year: f64, // caught from outside the town
    contagion: f64,               // chance of catching it in one meeting with the sick
    days_ill: u32,
    fatality: f64, // chance of dying of one illness, for a healthy adult
}

pub struct Health {
    set: Settings,
    sick: Id,
    hunger: Id,
    short: Id,      // share of the fuel that is missing
    cold: Id,       // temperature
    clinic: Id,     // from buildings
    quarantine: Id, // from customs
    immune_until: Vec<u32>,
    illnesses: u32,
    deaths: u32,
    sick_days: u64,
    person_days: u64,
}

impl Health {
    pub fn new(set: Settings) -> Self {
        Health { set, sick: 0, hunger: 0, short: 0, cold: 0, clinic: 0, quarantine: 0, immune_until: Vec::new(), illnesses: 0, deaths: 0, sick_days: 0, person_days: 0 }
    }
}

impl Domain for Health {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if self.set.days_ill == 0 {
            return Err("health: an illness lasts at least a day".into());
        }
        self.sick = world.writes("sick");
        self.hunger = world.reads("hunger");
        self.short = world.reads("energy_short");
        self.cold = world.reads("temperature");
        self.clinic = world.reads("clinic");
        self.quarantine = world.reads("law_quarantine");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let day = world.day;
        self.immune_until.resize(world.people.len(), 0);
        let sick = |i: usize| world.of(self.sick, i) > 0.0;
        // Meetings with the sick yesterday; quarantine keeps most of them from happening.
        let spread = if world.city(self.quarantine) > 0.0 { 0.3 } else { 1.0 };
        let mut exposed = vec![0u32; world.people.len()];
        for c in &world.contacts {
            for (me, other) in [(c.a, c.b), (c.b, c.a)] {
                exposed[me] += sick(other) as u32;
            }
        }
        let freezing = if world.city(self.cold) < 10.0 { world.city(self.short) } else { 0.0 };
        for i in world.living() {
            let age = world.age(i);
            let frail = if !(5.0..60.0).contains(&age) { 3.0 } else { 1.0 };
            let hungry = if world.of(self.hunger, i) > 0.0 { 2.0 } else { 1.0 };
            self.person_days += 1;
            if sick(i) {
                self.sick_days += 1;
                let cared = if world.city(self.clinic) > 0.0 { 0.5 } else { 1.0 };
                // The chance of dying, spread over the days of the illness.
                let today = self.set.fatality * frail * hungry * cared / self.set.days_ill as f64;
                if rng.draw(DIE, i, day) < today {
                    out.die(i, "illness");
                    self.deaths += 1;
                }
                let left = world.of(self.sick, i) - 1.0;
                out.set_person(self.sick, i, left.max(0.0));
                if left <= 0.0 {
                    self.immune_until[i] = day + 365;
                }
            } else if day >= self.immune_until[i] {
                let outside = self.set.illness_per_person_year / 365.0 * (1.0 + 2.0 * freezing);
                let caught = rng.draw(CATCH, i, day) < outside * hungry
                    || rng.draw(PASS, i, day) < 1.0 - (1.0 - self.set.contagion * spread).powi(exposed[i] as i32);
                if caught {
                    out.set_person(self.sick, i, self.set.days_ill as f64);
                    self.illnesses += 1;
                }
            }
        }
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("illnesses".into(), self.illnesses as f64));
        out.push(("illness_deaths".into(), self.deaths as f64));
        out.push(("sick_share".into(), self.sick_days as f64 / self.person_days.max(1) as f64));
        (self.illnesses, self.deaths, self.sick_days, self.person_days) = (0, 0, 0, 0);
    }
}

/// Level 0: each person's yearly chance of dying of illness. Leave this cause out of the
/// demography risk when using published figures.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};
    const ILL: u64 = 182;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        death_per_person_year: f64,
    }

    pub struct Level0 {
        set: Settings,
        deaths: u32,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, deaths: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {

            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            for i in world.living() {
                if rng.draw(ILL, i, world.day) < self.set.death_per_person_year / 365.0 {
                    out.die(i, "illness");
                    self.deaths += 1;
                }
            }
        }

        fn report(&mut self, world: &World, out: &mut Indicators) {
            out.push(("illness_deaths".into(), self.deaths as f64));
            self.deaths = 0;
        }
    }
}
