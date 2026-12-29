//! Association, level 2: those who use the water join one by one, meet, and vote on their
//! own catch limit. People join when worried or when those they are tied to have joined,
//! and leave when at ease. At each meeting members vote to tighten or to loosen; the
//! limit holds once enough adults belong, and members watch each other.
//!
//! Not modelled yet: several associations, their own penalties and officers, dues,
//! excluding outsiders, debate before the vote. All figures are guesses.
//!
//! Writes "assoc_member" for each person, and "assoc_quota" and "peer_watch" for the city.
//!
//! Future ideas:
//! - graduated penalties of their own;
//! - rules proposed by members and argued before the vote.

use crate::domains::common::TieLink;
use crate::domains::vocabulary::TIES;
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const JOIN: u64 = 254;
const LEAVE: u64 = 255;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    join_per_year: f64,   // for the wholly worried, or one whose ties all belong
    leave_per_year: f64,  // for the wholly at ease
    meet_every_days: u32,
    needed_to_rule: f64,  // share of adults belonging before a limit holds
    share_of_stock_per_day: f64, // the limit first proposed
    step: f64,            // share by which a vote tightens or loosens it
    tighten_above: f64,   // worry above which a member votes to tighten
    watching: f64,        // chance of noticing when everyone belongs
}

pub struct Commons {
    set: Settings,
    fish: Id,
    worry: Id, // set by values level 2
    member: Id,
    quota: Id,
    watch: Id,
    belongs: Vec<bool>,
    rate: f64,
    share: f64,
    limit: f64,
    votes: u32,
}

impl Commons {
    pub fn new(set: Settings) -> Self {
        let rate = set.share_of_stock_per_day;
        Commons { set, fish: 0, worry: 0, member: 0, quota: 0, watch: 0, belongs: Vec::new(), rate, share: 0.0, limit: 0.0, votes: 0 }
    }
}

impl Domain for Commons {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        let s = &self.set;
        if s.meet_every_days == 0 || [s.needed_to_rule, s.share_of_stock_per_day, s.step, s.watching].iter().any(|x| !(0.0..=1.0).contains(x)) {
            return Err("association level 2: meet_every_days at least 1, shares 0 to 1".into());
        }
        world.reads_relation(TIES);
        self.fish = world.id("fish")?;
        self.worry = world.reads("worry");
        self.member = world.writes("assoc_member");
        self.quota = world.writes("assoc_quota");
        self.watch = world.writes("peer_watch");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let day = world.day;
        self.belongs.resize(world.people.len(), false);
        let adults: Vec<usize> = world.living().filter(|&i| world.age(i) >= 18.0).collect();
        let before = self.belongs.clone();
        for &i in &adults {
            let worry = world.of(self.worry, i);
            if before[i] {
                if rng.draw(LEAVE, i, day) < self.set.leave_per_year / 365.0 * (1.0 - worry) {
                    self.belongs[i] = false;
                }
            } else {
                let ties = world.links(TIES, i);
                let known: f64 = ties.iter().map(|t| t.strength()).sum();
                let inside: f64 = ties.iter().filter(|t| before[t.other]).map(|t| t.strength()).sum();
                let pull = worry + if known > 0.0 { inside / known } else { 0.0 };
                if rng.draw(JOIN, i, day) < self.set.join_per_year / 365.0 * pull {
                    self.belongs[i] = true;
                }
            }
        }
        let members: Vec<usize> = adults.iter().copied().filter(|&i| self.belongs[i]).collect();
        self.share = members.len() as f64 / adults.len().max(1) as f64;
        if day % self.set.meet_every_days == 0 && members.len() > 1 {
            let tighten = members.iter().filter(|&&i| world.of(self.worry, i) > self.set.tighten_above).count();
            let way = if 2 * tighten > members.len() { -1.0 } else { 1.0 };
            self.rate = (self.rate * (1.0 + way * self.set.step)).clamp(0.1 * self.set.share_of_stock_per_day, self.set.share_of_stock_per_day);
            self.votes += 1;
        }
        let holds = self.share >= self.set.needed_to_rule;
        self.limit = if holds { (self.rate * world.quantities[self.fish].stock).max(1.0) } else { 0.0 };
        for i in world.living() {
            out.set_person(self.member, i, self.belongs[i] as u8 as f64);
        }
        out.set_city(self.quota, self.limit);
        out.set_city(self.watch, self.set.watching * self.share);
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("association_share".into(), self.share));
        out.push(("association_quota".into(), self.limit));
        out.push(("association_votes".into(), self.votes as f64));
        self.votes = 0;
    }
}
