//! Violence, recorded as events between two people and nothing more: who did it, to whom,
//! whether it was reported, and whether the victim died. Nothing is described.
//!
//! Sexual violence happens only between adults. Physical violence is from age 15, among
//! adults or among adolescents, never between the two (abuse of children is not modelled).
//! Most is done to someone the person knows. Dark traits, anger and addiction make it
//! likelier. Courts and police do not respond yet. Every rate is a guess.

use crate::domains::vocabulary::{BONDS, TIES};
use crate::engine::{Act, Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const PHYSICAL: u64 = 110;
const SEXUAL: u64 = 111;
const WHOM: u64 = 112; // plus 100 per kind
const REPORT: u64 = 113; // plus 100 per kind
const FATAL: u64 = 114;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    physical_per_person_year: f64,
    sexual_per_adult_year: f64,
    reported_share: f64,
    fatal_share: f64, // of physical violence
}

pub struct Violence {
    set: Settings,
    psychopathy: Id,
    sadism: Id,
    anger: Id,
    addiction: Id,
    law: Id, // from customs
    count: [u32; 2], // physical, sexual
    reported: u32,
    deaths: u32,
    victims: Vec<bool>,
}

impl Violence {
    pub fn new(set: Settings) -> Self {
        Violence { set, psychopathy: 0, sadism: 0, anger: 0, addiction: 0, law: 0, count: [0; 2], reported: 0, deaths: 0, victims: Vec::new() }
    }
}

impl Domain for Violence {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        world.reads_relation(TIES);
        world.reads_relation(BONDS);
        self.psychopathy = world.reads("psychopathy");
        self.sadism = world.reads("sadism");
        self.anger = world.reads("feel_anger");
        self.addiction = world.reads("addiction");
        self.law = world.reads("law_violence");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let day = world.day;
        self.victims.resize(world.people.len(), false);
        let adult = |i: usize| world.age(i) >= 18.0;
        let old_enough: Vec<usize> = world.living().filter(|&i| world.age(i) >= 15.0).collect();
        for &i in &old_enough {
            // 1 for an average person, and for everyone if the city has no personalities.
            let dark = (world.of(self.psychopathy, i) + world.of(self.sadism, i)) * 1.5;
            let likely = if dark > 0.0 { dark } else { 1.0 }
                * (1.0 + 2.0 * world.of(self.anger, i))
                * (1.0 + world.of(self.addiction, i));
            let kinds = [
                (Act::Assault, PHYSICAL, self.set.physical_per_person_year),
                (Act::SexualViolence, SEXUAL, self.set.sexual_per_adult_year),
            ];
            for (k, &(act, stream, rate)) in kinds.iter().enumerate() {
                let sexual = act == Act::SexualViolence;
                if (sexual && !adult(i)) || rng.draw(stream, i, day) >= rate / 365.0 * likely * if world.city(self.law) > 0.0 { 0.7 } else { 1.0 } {
                    continue;
                }
                // Adults only, for anything sexual; otherwise the same side of 18.
                let may = |v: usize| {
                    v != i && world.people[v].alive && world.age(v) >= 15.0 && adult(v) == adult(i)
                };
                let mut near: Vec<usize> = world.links(BONDS, i).iter().map(|l| l.other).chain(world.links(TIES, i).iter().map(|t| t.other)).filter(|&v| may(v)).collect();
                if near.is_empty() {
                    near = old_enough.iter().copied().filter(|&v| may(v)).collect();
                }
                if near.is_empty() {
                    continue;
                }
                let victim = near[(rng.draw(WHOM + 100 * k as u64, i, day) * near.len() as f64) as usize];
                out.violence(i, victim, act);
                self.count[k] += 1;
                self.victims[victim] = true;
                self.reported += (rng.draw(REPORT + 100 * k as u64, i, day) < self.set.reported_share) as u32;
                if !sexual && rng.draw(FATAL, i, day) < self.set.fatal_share {
                    out.die(victim);
                    self.deaths += 1;
                }
            }
        }
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let living: Vec<usize> = world.living().collect();
        let ever = living.iter().filter(|&&i| self.victims.get(i) == Some(&true)).count();
        let all = self.count[0] + self.count[1];
        out.push(("assaults".into(), self.count[0] as f64));
        out.push(("sexual_assaults".into(), self.count[1] as f64));
        out.push(("violence_reported_share".into(), self.reported as f64 / all.max(1) as f64));
        out.push(("violence_deaths".into(), self.deaths as f64));
        out.push(("ever_victim_share".into(), ever as f64 / living.len().max(1) as f64));
        (self.count, self.reported, self.deaths) = ([0; 2], 0, 0);
    }
}

/// Level 0: each adult's yearly chance of doing physical violence to another adult.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};
    use crate::engine::Act;
    const ACT: u64 = 183;
    const AGAINST: u64 = 184;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        acts_per_adult_year: f64,
    }

    pub struct Level0 {
        set: Settings,
        acts: u32,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, acts: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {

            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let adults: Vec<usize> = world.living().filter(|&i| world.age(i) >= 18.0).collect();
            for (n, &i) in adults.iter().enumerate() {
                if adults.len() < 2 || rng.draw(ACT, i, world.day) >= self.set.acts_per_adult_year / 365.0 {
                    continue;
                }
                let mut k = (rng.draw(AGAINST, i, world.day) * (adults.len() - 1) as f64) as usize;
                if k >= n {
                    k += 1;
                }
                out.violence(i, adults[k], Act::Assault);
                self.acts += 1;
            }
        }

        fn report(&mut self, world: &World, out: &mut Indicators) {
            out.push(("assaults".into(), self.acts as f64));
            self.acts = 0;
        }
    }
}
