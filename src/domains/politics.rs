//! Politics, present in every city: which groups there are, who takes collective
//! decisions and how often, who keeps the records and who enforces.
//!
//! It always forms groups and chooses decision makers. Only when "govern" is set do the
//! decisions bite: the deciders then raise or lower the fishing quota according to what
//! they see, and the enforcer sets the chance of catching a breach.
//! The rules of behaviour here are a first guess.
//!
//! Writes "group" and "office" for each person, and the city values "rule_quota" and
//! "detection_now" (0 means leave the experiment's own setting).
//!
//! Future ideas:
//! - elections, campaigns and promises;
//! - revolts and changes of system;
//! - factions formed around the use of the resource.

use crate::domains::common::TieLink;
use crate::domains::vocabulary::TIES;
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;
use std::f64::consts::TAU;

const GROUP: u64 = 50;
const SEAT: u64 = 51;
const PERCEIVE: u64 = 52; // and 53

#[derive(Deserialize, Clone, Copy, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
enum System {
    /// Every adult decides.
    #[default]
    Assembly,
    /// A few, chosen for the trust others have in them.
    Council,
    /// A larger body with seats in proportion to each group.
    Congress,
    /// One person.
    President,
}

/// Who keeps the records, which sets how far back a decision can look.
#[derive(Deserialize, Clone, Copy, Default)]
#[serde(rename_all = "snake_case")]
enum Records {
    /// Memory: the last meeting.
    #[default]
    Memory,
    /// Elders: about a year.
    Elders,
    /// Writing: about five years.
    Written,
}

#[derive(Deserialize, Clone, Copy, Default)]
#[serde(rename_all = "snake_case")]
enum Enforcer {
    #[default]
    Neighbours,
    Council,
    /// The police institution, if there is one with members.
    Police,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Settings {
    groups: u32,
    system: System,
    council_size: usize,
    congress_size: usize,
    meet_every_days: u32,
    term_days: u32,
    records: Records,
    enforcer: Enforcer,
    govern: bool,
    start_quota: f64,
    step: f64, // share by which a decision moves the quota
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            groups: 1,
            system: System::Assembly,
            council_size: 5,
            congress_size: 15,
            meet_every_days: 30,
            term_days: 365,
            records: Records::Memory,
            enforcer: Enforcer::Neighbours,
            govern: false,
            start_quota: 20.0,
            step: 0.1,
        }
    }
}

pub struct Politics {
    set: Settings,
    group: Id,
    office: Id,
    quota_value: Id,
    detection: Id,
    hunger: Id,
    police: Id,
    leaning: Id, // from beliefs: -1 protect to +1 use
    stock: Option<Id>,
    quota: f64,
    history: Vec<f64>, // the food stock at each meeting
    seated: Vec<usize>,
    decisions: u32,
    changes: u32,
}

impl Politics {
    pub fn new(set: Settings) -> Self {
        let quota = set.start_quota;
        Politics { set, group: 0, office: 0, quota_value: 0, detection: 0, hunger: 0, police: 0, leaning: 0, stock: None, quota, history: Vec::new(), seated: Vec::new(), decisions: 0, changes: 0 }
    }

    /// The most trusted first; ties of trust are broken by lot.
    fn elect(&self, world: &World, rng: &Rng, candidates: &[usize], seats: usize) -> Vec<usize> {
        let mut standing = vec![0.0; world.people.len()];
        for &i in candidates {
            for t in world.links(TIES, i) {
                standing[t.other] += t.trust() * t.strength();
            }
        }
        let mut order = candidates.to_vec();
        order.sort_by(|&a, &b| {
            (standing[b] + rng.draw(SEAT, b, world.day)).total_cmp(&(standing[a] + rng.draw(SEAT, a, world.day)))
        });
        order.truncate(seats);
        order
    }
}

impl Domain for Politics {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        world.reads_relation(TIES);
        if self.set.groups == 0 || self.set.meet_every_days == 0 || self.set.term_days == 0 {
            return Err("politics: groups, meet_every_days and term_days must be at least 1".into());
        }
        self.group = world.writes("group");
        self.office = world.writes("office");
        self.quota_value = world.writes("rule_quota");
        self.detection = world.writes("detection_now");
        self.hunger = world.reads("hunger");
        self.police = world.reads("police_officers");
        self.leaning = world.reads("leaning");
        self.stock = world.id("fish").ok();
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let day = world.day;
        // Groups pass from mother to child; others are placed by lot. Stored as 1..=groups.
        for i in world.living().filter(|&i| world.of(self.group, i) == 0.0) {
            let from_mother = world.people[i].parents.map(|(m, _)| world.of(self.group, m)).filter(|&g| g > 0.0);
            let by_lot = 1.0 + (rng.draw(GROUP, i, 0) * self.set.groups as f64).floor();
            out.set_person(self.group, i, from_mother.unwrap_or(by_lot));
        }
        let adults: Vec<usize> = world.living().filter(|&i| world.age(i) >= 18.0).collect();

        if day % self.set.term_days == 0 || self.seated.iter().all(|&i| !world.people[i].alive) {
            self.seated = match self.set.system {
                System::Assembly => Vec::new(),
                System::Council => self.elect(world, rng, &adults, self.set.council_size),
                System::President => self.elect(world, rng, &adults, 1),
                System::Congress => {
                    let mut all = Vec::new();
                    for g in 1..=self.set.groups {
                        let theirs: Vec<usize> = adults.iter().copied().filter(|&i| world.of(self.group, i) == g as f64).collect();
                        let seats = (self.set.congress_size * theirs.len() + adults.len() / 2) / adults.len().max(1);
                        all.extend(self.elect(world, rng, &theirs, seats));
                    }
                    all
                }
            };
            for i in world.living() {
                out.set_person(self.office, i, self.seated.contains(&i) as u8 as f64);
            }
        }

        if day % self.set.meet_every_days == 0 {
            if let Some(stock) = self.stock.map(|s| world.quantities[s].stock) {
                let back = match self.set.records {
                    Records::Memory => 1,
                    Records::Elders => (365 / self.set.meet_every_days).max(1) as usize,
                    Records::Written => (5 * 365 / self.set.meet_every_days).max(1) as usize,
                };
                let past = self.history.len().checked_sub(back).map_or(self.history.first(), |i| self.history.get(i)).copied();
                self.history.push(stock);
                if let Some(past) = past.filter(|&p| p > 0.0) {
                    let change = stock / past - 1.0;
                    let deciders: &[usize] = if self.set.system == System::Assembly { &adults } else { &self.seated };
                    // The lake rises and falls with the seasons, so judge a whole year: cut only
                    // if even its best in the past year is below where records began.
                    let year = (365 / self.set.meet_every_days).max(1) as usize + 1;
                    let best = self.history.iter().rev().take(year).copied().fold(0.0, f64::max);
                    let low = best < 0.95 * self.history[0];
                    // Each sees the change with their own error; the hungry want more.
                    let vote: i64 = deciders
                        .iter()
                        .filter(|&&i| world.people[i].alive)
                        .map(|&i| {
                            let (a, b) = (rng.draw(PERCEIVE, i, day), rng.draw(PERCEIVE + 1, i, day));
                            let error = 0.1 * (-2.0 * (1.0 - a).ln()).sqrt() * (TAU * b).cos();
                            // Those who lean to use need a clearer fall before they cut.
                            if low && change + error < -0.05 - 0.04 * world.of(self.leaning, i) {
                                -1
                            } else if world.of(self.hunger, i) > 0.0 {
                                1
                            } else {
                                0
                            }
                        })
                        .sum();
                    self.decisions += 1;
                    if vote != 0 {
                        self.changes += 1;
                        self.quota = (self.quota * (1.0 + self.set.step * vote.signum() as f64)).clamp(1.0, (4.0 * adults.len() as f64).max(1.0));
                    }
                }
            }
        }

        if self.set.govern {
            out.set_city(self.quota_value, self.quota);
            // Chance of noticing a breach, by who does the watching.
            let detection = match self.set.enforcer {
                Enforcer::Neighbours => 0.1,
                Enforcer::Council => 0.2,
                Enforcer::Police if world.city(self.police) > 0.0 => 0.5,
                Enforcer::Police => 0.1,
            };
            out.set_city(self.detection, detection);
        }
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let seats = world.living().filter(|&i| world.of(self.office, i) > 0.0).count();
        out.push(("office_holders".into(), seats as f64));
        out.push(("decisions".into(), self.decisions as f64));
        out.push(("quota_changes".into(), self.changes as f64));
        out.push(("quota_now".into(), if self.set.govern { self.quota } else { 0.0 }));
        (self.decisions, self.changes) = (0, 0);
    }
}

/// Level 0: the catch limit is a fixed rule.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        catch_limit_per_day: f64,
    }

    pub struct Level0 {
        set: Settings,
        quota: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, quota: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.quota = world.writes("rule_quota");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let _ = (world, rng);
            out.set_city(self.quota, self.set.catch_limit_per_day);
        }
    }
}
