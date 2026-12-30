//! Values, level 2: decisions with communication. Instead of following fixed kinds, each
//! person forms a belief about the fish from what they catch and what others tell them,
//! worries when it looks worse than what they take to be normal, and decides from that
//! whether to break the catch limit and whether to hold back of their own accord.
//!
//! Communication: when two people meet, one may tell the other what they believe, and the
//! listener moves towards it as far as they trust the speaker.
//!
//! Biases, each a strength from 0 (none): present bias (worry about later weighs less),
//! shifting baseline ("normal" drifts towards what is seen now) and conformity (doing what
//! those one is tied to did).
//!
//! Not modelled yet: memories of particular events, lies and distortion, deliberation,
//! other decisions than fishing, the other biases in the development plan. All figures are
//! guesses; the biases are named from general knowledge and not yet sourced.
//!
//! Writes "cheats", and for each person "worry" and "holdback" (share of a catch forgone).
//!
//! Future ideas:
//! - the same choosing for work, voting and joining;
//! - warnings that travel as records of who saw what;
//! - thoughts from a prepared library when a situation is new.

use crate::domains::common::chooses;
use crate::domains::common::TieLink;
use crate::domains::vocabulary::TIES;
use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const TEMPTATION: u64 = 250;
const SIGHT: u64 = 251;
const TALK: u64 = 252;
const CHOICE: u64 = 253;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    temptation: f64,        // daily chance of cheating for the most tempted
    hunger_push: f64,       // added for anyone who went without food
    certainty_effect: f64,  // removed per unit of chance of being caught
    concern_effect: f64,    // removed for the wholly worried
    restraint: f64,         // share of a catch the wholly worried forgo
    learning: f64,          // how far one sighting moves a belief
    noise: f64,             // how wrong one sighting can be, as a share
    talk: f64,              // chance that a meeting passes a belief on
    present_bias: f64,      // 0 to 1
    shifting_baseline: f64, // share of the gap "normal" closes in a year
    conformity: f64,        // added when everyone one knows cheats
}

#[derive(Clone, Copy)]
struct Mind {
    believed: f64, // the stock, as a share of what it was at the start
    normal: f64,
}

pub struct Decisions {
    set: Settings,
    fish: Id,
    hunger: Id,
    share: Id,
    certainty: Id,
    member: Id, // set by an association at level 2
    restraint: Id,
    anonymity: Id,
    standing: Id,
    cheats: Id,
    worry: Id,
    holdback: Id,
    start: f64,
    minds: Vec<Mind>,
    mean_worry: f64,
    error: f64,
}

impl Decisions {
    pub fn new(set: Settings) -> Self {
        Decisions { set, fish: 0, hunger: 0, share: 0, certainty: 0, member: 0, restraint: 0, anonymity: 0, standing: 0, cheats: 0, worry: 0, holdback: 0, start: 1.0, minds: Vec::new(), mean_worry: 0.0, error: 0.0 }
    }
}

impl Domain for Decisions {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        let s = &self.set;
        if [s.restraint, s.learning, s.talk, s.present_bias, s.shifting_baseline].iter().any(|x| !(0.0..=1.0).contains(x)) || s.noise < 0.0 {
            return Err("values level 2: restraint, learning, talk and the first two biases are 0 to 1, noise not below 0".into());
        }
        world.reads_relation(TIES);
        self.fish = world.id("fish")?;
        self.start = world.quantities[self.fish].stock.max(1.0);
        self.hunger = world.reads("hunger");
        self.share = world.reads("fish_share");
        self.certainty = world.reads("sanction_certainty");
        self.member = world.reads("assoc_member");
        self.restraint = world.reads("restraint");
        self.anonymity = world.reads("anonymity_factor");
        self.standing = world.reads("legitimacy_factor");
        self.cheats = world.writes("cheats");
        self.worry = world.writes("worry");
        self.holdback = world.writes("holdback");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let day = world.day;
        let stock = world.quantities[self.fish].stock / self.start;
        self.minds.resize(world.people.len(), Mind { believed: 1.0, normal: 1.0 });

        // Seeing: those who fished yesterday judge the water for themselves.
        let caught = &world.quantities[self.fish].received;
        for i in world.living().filter(|&i| caught[i] > 0.0) {
            let seen = stock * (1.0 + self.set.noise * (2.0 * rng.draw(SIGHT, i, day) - 1.0));
            self.minds[i].believed += self.set.learning * (seen - self.minds[i].believed);
        }
        // Telling: a listener moves towards the speaker as far as they trust them.
        for c in &world.contacts {
            for (speaker, listener) in [(c.a, c.b), (c.b, c.a)] {
                if rng.draw(TALK, speaker * 100_003 + listener, day) < self.set.talk {
                    let trust = world.links(TIES, listener).iter().find(|t| t.other == speaker).map_or(0.2, |t| t.trust());
                    let told = self.minds[speaker].believed;
                    self.minds[listener].believed += 0.5 * trust * (told - self.minds[listener].believed);
                }
            }
        }

        let share = world.city(self.share);
        let fear = self.set.certainty_effect * world.city(self.certainty);
        let (mut worries, mut errors, mut n) = (0.0, 0.0, 0usize);
        for i in world.living() {
            let mind = &mut self.minds[i];
            mind.normal += self.set.shifting_baseline / 365.0 * (mind.believed - mind.normal);
            let worry = ((mind.normal - mind.believed) / mind.normal.max(0.01)).clamp(0.0, 1.0);
            (worries, errors, n) = (worries + worry, errors + (mind.believed - stock).abs(), n + 1);
            let concern = worry * (1.0 - self.set.present_bias);

            let ties = world.links(TIES, i);
            let known: f64 = ties.iter().map(|t| t.strength()).sum();
            let broke: f64 = ties.iter().filter(|t| share > 0.0 && caught[t.other] > share + 1e-9).map(|t| t.strength()).sum();
            let around = if known > 0.0 { broke / known } else { 0.0 };
            let mut p = self.set.temptation * rng.draw(TEMPTATION, i, 0) + self.set.conformity * around;
            p *= (1.0 - world.city(self.restraint))
                * world.known(self.anonymity, 0).unwrap_or(1.0)
                * world.known(self.standing, 0).unwrap_or(1.0);
            p -= fear + self.set.concern_effect * concern + if world.of(self.member, i) > 0.0 { 0.1 } else { 0.0 };
            if world.of(self.hunger, i) > 0.0 {
                p += self.set.hunger_push;
            }
            out.set_person(self.cheats, i, (chooses(world, i) && rng.draw(CHOICE, i, day) < p) as u8 as f64);
            out.set_person(self.worry, i, worry);
            out.set_person(self.holdback, i, self.set.restraint * concern);
        }
        self.mean_worry = worries / n.max(1) as f64;
        self.error = errors / n.max(1) as f64;
    }

    fn report(&mut self, _: &World, out: &mut Indicators) {
        out.push(("worry".into(), self.mean_worry));
        out.push(("belief_error".into(), self.error));
    }
}
