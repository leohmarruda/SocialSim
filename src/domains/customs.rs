//! Laws and customs, level 1: the town votes rules in when it is troubled and drops them
//! after two quiet years. Those in office decide, or all adults if there is no office.
//! Two rules so far: against violence, which makes it rarer, and quarantine of the sick,
//! which slows contagion. The catch limit belongs to politics and its enforcement to law.
//!
//! Writes the city values "law_violence" and "law_quarantine" (1 in force).
//!
//! Not modelled yet: rules in the citizens' own words, penalties for these two, courts,
//! property, marriage and inheritance rules, unwritten customs and manners, taboos.

use crate::engine::{Act, Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const VOTE: u64 = 160; // plus 1000 per rule
const RULES: usize = 2;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    vote_every_days: u32,
}

pub struct Customs {
    set: Settings,
    rules: [Id; RULES],
    office: Id,
    sick: Id,
    trouble: [f64; RULES], // since the last vote: assaults, and person-days of illness
    person_days: f64,
    quiet: [u32; RULES],   // votes in a row without trouble
    votes: u32,
}

impl Customs {
    pub fn new(set: Settings) -> Self {
        Customs { set, rules: [0; RULES], office: 0, sick: 0, trouble: [0.0; RULES], person_days: 0.0, quiet: [0; RULES], votes: 0 }
    }
}

impl Domain for Customs {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if self.set.vote_every_days == 0 {
            return Err("customs: votes are at least a day apart".into());
        }
        self.rules = [world.writes("law_violence"), world.writes("law_quarantine")];
        self.office = world.reads("office");
        self.sick = world.reads("sick");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        self.trouble[0] += world.contacts.iter().filter(|c| matches!(c.act, Act::Assault | Act::SexualViolence)).count() as f64;
        self.trouble[1] += world.living().filter(|&i| world.of(self.sick, i) > 0.0).count() as f64;
        self.person_days += world.living().count() as f64;
        if world.day == 0 || world.day % self.set.vote_every_days != 0 {
            return;
        }
        let officials: Vec<usize> = world.living().filter(|&i| world.of(self.office, i) > 0.0).collect();
        let voters = if officials.is_empty() { world.living().filter(|&i| world.age(i) >= 18.0).collect() } else { officials };
        // How pressing each trouble looks, 0 to 1: a tenth of people assaulted in a year,
        // or one person in twenty ill, is pressing to everyone.
        let years = self.set.vote_every_days as f64 / 365.0;
        let people = self.person_days / self.set.vote_every_days as f64;
        let pressing = [self.trouble[0] / (0.1 * people.max(1.0) * years), self.trouble[1] / (0.05 * self.person_days.max(1.0))];
        for k in 0..RULES {
            let support = voters.iter().filter(|&&v| rng.draw(VOTE + 1000 * k as u64, v, world.day) < pressing[k]).count();
            self.quiet[k] = if self.trouble[k] == 0.0 || pressing[k] < 0.1 { self.quiet[k] + 1 } else { 0 };
            if 2 * support > voters.len() {
                out.set_city(self.rules[k], 1.0);
            } else if self.quiet[k] as f64 * years >= 2.0 {
                out.set_city(self.rules[k], 0.0);
            }
        }
        (self.trouble, self.person_days) = ([0.0; RULES], 0.0);
        self.votes += 1;
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        for (name, id) in ["law_violence", "law_quarantine"].iter().zip(self.rules) {
            out.push((name.to_string(), world.city(id)));
        }
        out.push(("votes_on_rules".into(), self.votes as f64));
        self.votes = 0;
    }
}

/// Level 0: rules that are on or off for the whole run.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        law_violence: bool,
        law_quarantine: bool,
    }

    pub struct Level0 {
        set: Settings,
        ids: [usize; 2],
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, ids: [0; 2] }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.ids = [world.writes("law_violence"), world.writes("law_quarantine")];
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let _ = (world, rng);
            out.set_city(self.ids[0], self.set.law_violence as u8 as f64);
            out.set_city(self.ids[1], self.set.law_quarantine as u8 as f64);
        }
    }
}
