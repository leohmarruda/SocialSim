//! An association of those who use the shared water, after Ostrom's self-governed commons
//! (cited from memory). People join when the stock runs low and drift away when it is
//! plentiful. Once enough belong, they set a daily catch limit from the stock they see,
//! and members watch each other, which adds to the chance a breach is noticed (needs the
//! law domain to punish it).
//!
//! Not modelled yet: who exactly belongs, meetings, their own penalties, dues, outsiders.
//! All figures are guesses.
//!
//! Level 0: the module is left out.
//!
//! Writes the city values "assoc_quota" (fish a day, 0 is none) and "peer_watch".
//!
//! Future ideas:
//! - named members with their own vote on the limit;
//! - graduated penalties of their own, and Ostrom's other design principles as switches;
//! - several associations competing for the same resource.

pub mod level2;

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    worried_below: f64,   // stock, as a share of the starting one, that brings people in
    members_when_calm: f64,
    days_to_organise: f64,
    needed_to_rule: f64,  // share of adults belonging before a limit holds
    share_of_stock_per_day: f64,
    watching: f64,        // chance of noticing when everyone belongs
}

pub struct Association {
    set: Settings,
    fish: Id,
    quota: Id,
    watch: Id,
    start: f64,
    members: f64,
    limit: f64,
}

impl Association {
    pub fn new(set: Settings) -> Self {
        Association { set, fish: 0, quota: 0, watch: 0, start: 0.0, members: 0.0, limit: 0.0 }
    }
}

impl Domain for Association {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        let s = &self.set;
        if s.days_to_organise < 1.0 || [s.members_when_calm, s.needed_to_rule, s.watching, s.share_of_stock_per_day].iter().any(|x| !(0.0..=1.0).contains(x)) {
            return Err("association: days_to_organise at least 1, shares 0 to 1".into());
        }
        self.fish = world.id("fish")?;
        self.start = world.quantities[self.fish].stock;
        self.members = self.set.members_when_calm;
        self.quota = world.writes("assoc_quota");
        self.watch = world.writes("peer_watch");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        let stock = world.quantities[self.fish].stock;
        let target = if stock < self.set.worried_below * self.start { 1.0 } else { self.set.members_when_calm };
        self.members += (target - self.members) / self.set.days_to_organise;
        self.limit = if self.members >= self.set.needed_to_rule { (self.set.share_of_stock_per_day * stock).max(1.0) } else { 0.0 };
        out.set_city(self.quota, self.limit);
        out.set_city(self.watch, self.set.watching * self.members);
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("association_share".into(), self.members));
        out.push(("association_quota".into(), self.limit));
    }
}
