//! Law and crime: whether people break the fishing quota, whether they are caught,
//! and what happens to them. Without this domain everyone obeys.
//!
//! Reads "fish_share" (what each may catch today) and "hunger".
//! Writes "cheats" and "banned_until" for each person, which industry obeys.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const HONESTY: u64 = 8;
const CHEAT: u64 = 9;
const CAUGHT: u64 = 10;

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Penalty {
    None,
    /// The same ban every time.
    Fixed,
    /// Longer with each offence still remembered.
    Graduated,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    penalty: Penalty,
    detection: f64, // chance that one offence is noticed
    ban_days: f64,  // days without fishing
    forget_days: u32, // after this long an offence no longer counts
    temptation: f64,  // daily chance of cheating for the least honest person
    hunger_push: f64, // added when the person went without food
    contagion: f64,   // added per share of fishers seen breaking the quota
    deterrence: f64,  // removed per unit of detection, when there is a penalty
}

pub struct Law {
    set: Settings,
    fish: Id,
    hunger: Id,
    share: Id,
    cheats: Id,
    banned_until: Id,
    offences_by: Vec<Vec<u32>>, // days on which each person was caught
    trips: u64,
    offences: u64,
    bans: u64,
}

impl Law {
    pub fn new(set: Settings) -> Self {
        let (offences_by, trips, offences, bans) = (Vec::new(), 0, 0, 0);
        Law { set, fish: 0, hunger: 0, share: 0, cheats: 0, banned_until: 0, offences_by, trips, offences, bans }
    }
}

impl Domain for Law {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.fish = world.id("fish")?;
        self.hunger = world.person_value("hunger");
        self.share = world.city_value("fish_share");
        self.cheats = world.person_value("cheats");
        self.banned_until = world.person_value("banned_until");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        self.offences_by.resize(world.people.len(), Vec::new());
        let share = world.city(self.share);
        let caught = &world.quantities[self.fish].received;
        // Yesterday's trips: who took more than their share, and who was noticed.
        let (mut trips, mut over) = (0u64, 0u64);
        for i in world.living().filter(|&i| caught[i] > 0.0) {
            trips += 1;
            if share > 0.0 && caught[i] > share + 1e-9 {
                over += 1;
                let punish = self.set.penalty != Penalty::None && rng.draw(CAUGHT, i, world.day) < self.set.detection;
                if punish {
                    let past = &mut self.offences_by[i];
                    past.retain(|&d| world.day - d < self.set.forget_days);
                    past.push(world.day);
                    let times = if self.set.penalty == Penalty::Graduated { past.len() } else { 1 };
                    out.set_person(self.banned_until, i, world.day as f64 + self.set.ban_days * times as f64);
                    self.bans += 1;
                }
            }
        }
        self.trips += trips;
        self.offences += over;

        // Who means to break the quota today.
        let seen = over as f64 / trips.max(1) as f64;
        let fear = if self.set.penalty == Penalty::None { 0.0 } else { self.set.deterrence * self.set.detection };
        for i in world.living() {
            let honesty = rng.draw(HONESTY, i, 0); // the same all their life
            let mut p = self.set.temptation * (1.0 - honesty) + self.set.contagion * seen - fear;
            if world.of(self.hunger, i) > 0.0 {
                p += self.set.hunger_push;
            }
            out.set_person(self.cheats, i, (rng.draw(CHEAT, i, world.day) < p) as u8 as f64);
        }
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("rule_breaking".into(), self.offences as f64 / self.trips.max(1) as f64));
        out.push(("bans".into(), self.bans as f64));
        (self.trips, self.offences, self.bans) = (0, 0, 0);
    }
}
