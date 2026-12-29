//! Institutions: associations, companies, government, police, courts, churches and
//! social movements. Each has members and meets; its members get to know one another.
//! The police also supply officers who watch for breaches of the rules.
//!
//! First version: no institution holds money, pays anyone or makes rules of its own.
//!
//! Writes, for each person, "member_of" (bit n set for the n-th institution listed) and
//! for the city "police_officers".

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const JOIN: u64 = 60;
const TALK: u64 = 61;

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Association,
    Company,
    Government,
    Police,
    Court,
    Church,
    SocialMovement,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Institution {
    kind: Kind,
    share_of_adults: f64, // the size it aims for
    meets_every_days: u32,
    #[serde(default)]
    from_population: usize, // does not exist in a smaller town
    /// A social movement exists only while at least this share of people went hungry.
    #[serde(default)]
    when_hungry_above: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    list: Vec<Institution>,
}

pub struct Institutions {
    set: Settings,
    member_of: Id,
    officers: Id,
    hunger: Id,
    devotion: Id, // from beliefs: the devout join the church first
    active: usize,
    members: usize,
}

impl Institutions {
    pub fn new(set: Settings) -> Self {
        Institutions { set, member_of: 0, officers: 0, hunger: 0, devotion: 0, active: 0, members: 0 }
    }
}

impl Domain for Institutions {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if self.set.list.len() > 32 || self.set.list.iter().any(|i| i.meets_every_days == 0) {
            return Err("institutions: at most 32, each meeting every 1 day or more".into());
        }
        self.member_of = world.writes("member_of");
        self.officers = world.writes("police_officers");
        self.hunger = world.reads("hunger");
        self.devotion = world.reads("devotion");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let living: Vec<usize> = world.living().collect();
        let adults: Vec<usize> = living.iter().copied().filter(|&i| world.age(i) >= 18.0).collect();
        let hungry = living.iter().filter(|&&i| world.of(self.hunger, i) > 0.0).count() as f64 / living.len().max(1) as f64;
        let mut member = vec![0u64; world.people.len()];
        for &i in &living {
            member[i] = world.of(self.member_of, i) as u64;
        }
        let (mut officers, mut active) = (0, 0);
        for (n, inst) in self.set.list.iter().enumerate() {
            let bit = 1u64 << n;
            let exists = living.len() >= inst.from_population && hungry >= inst.when_hungry_above;
            let want = if exists { (inst.share_of_adults * adults.len() as f64).ceil() as usize } else { 0 };
            let mut inside: Vec<usize> = adults.iter().copied().filter(|&i| member[i] & bit != 0).collect();
            while inside.len() > want {
                let gone = inside.pop().expect("not empty");
                member[gone] &= !bit;
            }
            if inside.len() < want {
                let mut outside: Vec<usize> = adults.iter().copied().filter(|&i| member[i] & bit == 0).collect();
                let keen = |i: usize| {
                    let pull = if inst.kind == Kind::Church { world.of(self.devotion, i) } else { 0.0 };
                    rng.draw(JOIN + 100 * n as u64, i, 0) - 2.0 * pull
                };
                outside.sort_by(|&a, &b| keen(a).total_cmp(&keen(b)));
                for i in outside.into_iter().take(want - inside.len()) {
                    member[i] |= bit;
                    inside.push(i);
                }
            }
            active += (!inside.is_empty()) as usize;
            if inst.kind == Kind::Police {
                officers += inside.len();
            }
            if world.day % inst.meets_every_days == 0 && inside.len() > 1 {
                // Each member speaks with one other.
                for (at, &a) in inside.iter().enumerate() {
                    let mut k = (rng.draw(TALK + 100 * n as u64, a, world.day) * (inside.len() - 1) as f64) as usize;
                    if k >= at {
                        k += 1;
                    }
                    out.meet(a, inside[k], true);
                }
            }
        }
        for &i in &living {
            out.set_person(self.member_of, i, member[i] as f64);
        }
        out.set_city(self.officers, officers as f64);
        self.active = active;
        self.members = living.iter().filter(|&&i| member[i] != 0).count();
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        out.push(("institutions".into(), self.active as f64));
        out.push(("members_share".into(), self.members as f64 / world.living().count().max(1) as f64));
        out.push(("police_officers".into(), world.city(self.officers)));
    }
}

/// Level 0: each adult's yearly chance of joining the town's one institution.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};
    const JOIN: u64 = 60;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        join_per_adult_year: f64,
    }

    pub struct Level0 {
        set: Settings,
        member: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, member: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.member = world.writes("member_of");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            for i in world.living().filter(|&i| world.age(i) >= 18.0 && world.of(self.member, i) == 0.0) {
                if rng.draw(JOIN, i, world.day) < self.set.join_per_adult_year / 365.0 {
                    out.set_person(self.member, i, 1.0);
                }
            }
        }

        fn report(&mut self, world: &World, out: &mut Indicators) {
            let members = world.living().filter(|&i| world.of(self.member, i) > 0.0).count();
            out.push(("members_share".into(), members as f64 / world.living().count().max(1) as f64));
        }
    }
}
