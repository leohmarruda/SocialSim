//! Law and crime: whether people who break the fishing quota are caught, and what
//! happens to them. Without this domain or values, everyone obeys.
//!
//! Level 1 also decides who cheats, by a simple rule. Level 2 only enforces, and leaves
//! that choice to the values domain, telling it how likely and how harsh punishment is.
//!
//! Reads "fish_share" (what each may catch today) and "hunger".
//! Writes "banned_until", which industry obeys, and at level 1 "cheats".
//!
//! Property rights belong here and in economy. Not modelled yet.
//!
//! Stub, not implemented (from LiveTown's rules):
//! - A breach matters only if someone sees it, reports it and a guard acts. Witnesses may
//!   protect friends; guards can be bribed or can refuse.
//! - Penalties: a fine (see economy), public shaming, a day confined at home, or banishment.
//! - Before breaking a law a person weighs it, the honest most and the sly least. An expected
//!   fine weighs more the larger it is and the less the household owns, and half as much where
//!   nobody keeps order, so the same fine holds back the poor more than the rich.
//!
//! Future ideas:
//! - property rights over catch shares or parts of the water;
//! - enforcement that differs by who the offender is;
//! - amnesty and the repeal of unpopular rules.

use crate::domains::common::chooses;
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const HONESTY: u64 = 8;
const CHEAT: u64 = 9;
const CAUGHT: u64 = 10;
const CONVICTED: u64 = 244;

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

/// Level 2: enforcement only.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Enforcement {
    penalty: Penalty,
    detection: f64,
    ban_days: f64,
    forget_days: u32,
}

pub struct Law {
    set: Settings,
    enforce_only: bool,
    certainty: Id,
    detection_now: Id, // set by politics when it governs; 0 leaves the setting
    severity: Id,
    police: Id,     // set by police
    peers: Id,      // set by an association
    conviction: Id, // set by courts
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
        Law { set, enforce_only: false, certainty: 0, detection_now: 0, severity: 0, police: 0, peers: 0, conviction: 0, fish: 0, hunger: 0, share: 0, cheats: 0, banned_until: 0, offences_by, trips, offences, bans }
    }
}

impl Law {
    pub fn enforcement(e: Enforcement) -> Self {
        let set = Settings {
            penalty: e.penalty,
            detection: e.detection,
            ban_days: e.ban_days,
            forget_days: e.forget_days,
            temptation: 0.0,
            hunger_push: 0.0,
            contagion: 0.0,
            deterrence: 0.0,
        };
        Law { enforce_only: true, ..Law::new(set) }
    }
}

impl Domain for Law {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.fish = world.id("fish")?;
        self.hunger = world.reads("hunger");
        self.share = world.reads("fish_share");
        // Who means to cheat is decided here, or left to the values domain.
        self.cheats = if self.enforce_only { world.reads("cheats") } else { world.writes("cheats") };
        self.banned_until = world.writes("banned_until");
        self.detection_now = world.reads("detection_now");
        self.police = world.reads("police_coverage");
        self.peers = world.reads("peer_watch");
        self.conviction = world.reads("conviction");
        if self.enforce_only {
            self.certainty = world.writes("sanction_certainty");
            self.severity = world.writes("sanction_severity_days");
        }
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        self.offences_by.resize(world.people.len(), Vec::new());
        let share = world.city(self.share);
        let detection = Some(world.city(self.detection_now)).filter(|&d| d > 0.0).unwrap_or(self.set.detection);
        // Police and neighbours who watch add their own chance of noticing.
        let detection = [self.police, self.peers].iter().fold(detection, |d, &more| 1.0 - (1.0 - d) * (1.0 - world.city(more)));
        let convicts = world.known(self.conviction, 0);
        let caught = &world.quantities[self.fish].received;
        // Yesterday's trips: who took more than their share, and who was noticed.
        let (mut trips, mut over) = (0u64, 0u64);
        for i in world.living().filter(|&i| caught[i] > 0.0) {
            trips += 1;
            if share > 0.0 && caught[i] > share + 1e-9 {
                over += 1;
                let punish = self.set.penalty != Penalty::None && rng.draw(CAUGHT, i, world.day) < detection
                    && convicts.is_none_or(|c| rng.draw(CONVICTED, i, world.day) < c);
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

        if self.enforce_only {
            let punishes = self.set.penalty != Penalty::None;
            out.set_city(self.certainty, if punishes { detection } else { 0.0 });
            out.set_city(self.severity, if punishes { self.set.ban_days } else { 0.0 });
            return;
        }
        // Who means to break the quota today.
        let seen = over as f64 / trips.max(1) as f64;
        let fear = if self.set.penalty == Penalty::None { 0.0 } else { self.set.deterrence * detection };
        for i in world.living() {
            let honesty = rng.draw(HONESTY, i, 0); // the same all their life
            let mut p = self.set.temptation * (1.0 - honesty) + self.set.contagion * seen - fear;
            if world.of(self.hunger, i) > 0.0 {
                p += self.set.hunger_push;
            }
            out.set_person(self.cheats, i, (chooses(world, i) && rng.draw(CHEAT, i, world.day) < p) as u8 as f64);
        }
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("rule_breaking".into(), self.offences as f64 / self.trips.max(1) as f64));
        out.push(("bans".into(), self.bans as f64));
        (self.trips, self.offences, self.bans) = (0, 0, 0);
    }
}

/// Level 0: the chance that breaking the catch limit is noticed. A week's ban follows. Who
/// means to break it is decided elsewhere.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};
    const NOTICED: u64 = 10;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        detection: f64,
    }

    pub struct Level0 {
        set: Settings,
        fish: usize,
        share: usize,
        banned: usize,
        certainty: usize,
        severity: usize,
        bans: u32,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, fish: 0, share: 0, banned: 0, certainty: 0, severity: 0, bans: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.fish = world.id("fish")?;
            self.share = world.reads("fish_share");
            self.banned = world.writes("banned_until");
            self.certainty = world.writes("sanction_certainty");
            self.severity = world.writes("sanction_severity_days");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let share = world.city(self.share);
            let caught = &world.quantities[self.fish].received;
            for i in world.living().filter(|&i| share > 0.0 && caught[i] > share + 1e-9) {
                if rng.draw(NOTICED, i, world.day) < self.set.detection {
                    out.set_person(self.banned, i, world.day as f64 + 7.0);
                    self.bans += 1;
                }
            }
            out.set_city(self.certainty, self.set.detection);
            out.set_city(self.severity, 7.0);
        }

        fn report(&mut self, world: &World, out: &mut Indicators) {
            out.push(("bans".into(), self.bans as f64));
            self.bans = 0;
        }
    }
}
