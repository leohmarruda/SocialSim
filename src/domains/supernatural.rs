//! Supernatural, fantasy and fiction, a stub: dynamics that actually operate in the
//! simulated world although they do not in ours, such as magic, gods that act, spirits,
//! creatures and invented laws of nature.
//!
//! What people believe or tell each other about such things is not here: faith and
//! ideology are in `beliefs`, stories and art in `culture_and_arts`.
//!
//! It is refused unless the experiment sets "allow_fiction": true, for special simulations.
//! A run that uses this says so in its results, and nothing from it counts as evidence
//! about real communities.
//!
//! Level 1: a spirit of the water that really acts. Its favour falls while people break
//! the catch limit and returns while they keep it, and the less favour, the smaller each
//! catch. Needs a domain that says who cheats (law or values). Pure invention.
//!
//! Writes the city value "spirit_yield" (share of a usual catch).
//!
//! Level 0: the module is left out.
//!
//! Future ideas:
//! - spirits that answer offerings;
//! - invented laws of nature as controlled experiments;
//! - creatures that compete for the resource.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    lost_catch: f64,   // share of the catch lost with no favour at all
    days_to_turn: f64, // how slowly the spirit's mood follows the town's conduct
}

pub struct Supernatural {
    set: Settings,
    cheats: Id,
    spirit_yield: Id,
    favour: f64,
}

impl Supernatural {
    pub fn new(set: Settings) -> Self {
        Supernatural { set, cheats: 0, spirit_yield: 0, favour: 1.0 }
    }
}

impl Domain for Supernatural {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        if !(0.0..=1.0).contains(&self.set.lost_catch) || self.set.days_to_turn < 1.0 {
            return Err("supernatural: lost_catch is 0 to 1, days_to_turn at least 1".into());
        }
        self.cheats = world.reads("cheats");
        self.spirit_yield = world.writes("spirit_yield");
        Ok(())
    }

    fn propose(&mut self, world: &World, _: &Rng, out: &mut Intents) {
        // Of those old enough to fish.
        let fishers = || world.living().filter(|&i| world.age(i) >= crate::domains::shared::quota::WORKING_AGE);
        let cheating = fishers().filter(|&i| world.of(self.cheats, i) > 0.0).count() as f64 / fishers().count().max(1) as f64;
        self.favour += (1.0 - cheating - self.favour) / self.set.days_to_turn;
        out.set_city(self.spirit_yield, 1.0 - self.set.lost_catch * (1.0 - self.favour));
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("spirit_favour".into(), self.favour));
    }
}
