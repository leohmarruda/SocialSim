//! Beliefs: ideology and religion. Each person has a religion (or none), a devotion to it,
//! and a leaning between protecting what the town shares (-1) and using it (+1). Children
//! take after their parents, and leanings and faith drift through good meetings.
//!
//! Others read these: values (devotion restrains cheating), politics (leaning shifts how
//! readily a decider cuts the quota) and institutions (the devout join the church first).
//! All strengths are guesses with no source behind them.
//!
//! Writes "religion" (0 none), "devotion" (0 to 1) and "leaning" for each person.

use crate::engine::{Domain, Id, Indicators, Intents, Rng, World};
use serde::Deserialize;

const FAITH: u64 = 70;
const DEVOTION: u64 = 71;
const LEANING: u64 = 72;
const CONVERT: u64 = 73;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    religions: u32,
    without_religion: f64, // share of founders and newcomers with none
    influence: f64,        // how far a good meeting moves a leaning towards the other's
    conversion: f64,       // chance that a good meeting passes on the other's religion
}

pub struct Beliefs {
    set: Settings,
    religion: Id,
    devotion: Id,
    leaning: Id,
    known: usize, // people who already have beliefs
    conversions: u32,
}

impl Beliefs {
    pub fn new(set: Settings) -> Self {
        Beliefs { set, religion: 0, devotion: 0, leaning: 0, known: 0, conversions: 0 }
    }
}

impl Domain for Beliefs {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.religion = world.writes("religion");
        self.devotion = world.writes("devotion");
        self.leaning = world.writes("leaning");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        let n = world.people.len();
        let mut religion: Vec<f64> = (0..n).map(|i| world.of(self.religion, i)).collect();
        let mut leaning: Vec<f64> = (0..n).map(|i| world.of(self.leaning, i)).collect();
        for i in self.known..n {
            let own = 2.0 * rng.draw(LEANING, i, 0) - 1.0;
            let (faith, devotion, lean) = match world.people[i].parents {
                Some((m, f)) => (
                    religion[m],
                    (world.of(self.devotion, m) + world.of(self.devotion, f)) / 2.0,
                    (0.35 * leaning[m] + 0.35 * leaning[f] + 0.3 * own).clamp(-1.0, 1.0),
                ),
                None => {
                    let none = rng.draw(FAITH, i, 0) < self.set.without_religion || self.set.religions == 0;
                    let which = 1.0 + (rng.draw(FAITH + 100, i, 0) * self.set.religions as f64).floor();
                    (if none { 0.0 } else { which }, rng.draw(DEVOTION, i, 0), own)
                }
            };
            religion[i] = faith;
            leaning[i] = lean;
            out.set_person(self.devotion, i, if faith > 0.0 { devotion } else { 0.0 });
        }
        for (at, c) in world.contacts.iter().enumerate().filter(|(_, c)| c.good) {
            for (me, other) in [(c.a, c.b), (c.b, c.a)] {
                leaning[me] += self.set.influence * (world.of(self.leaning, other) - leaning[me]);
                let theirs = world.of(self.religion, other);
                if theirs > 0.0 && theirs != religion[me] && rng.draw(CONVERT + 100 * at as u64, me, world.day) < self.set.conversion {
                    religion[me] = theirs;
                    out.set_person(self.devotion, me, rng.draw(DEVOTION, me, world.day));
                    self.conversions += 1;
                }
            }
        }
        for i in world.living() {
            out.set_person(self.religion, i, religion[i]);
            out.set_person(self.leaning, i, leaning[i]);
        }
        self.known = n;
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let living: Vec<usize> = world.living().collect();
        let n = living.len().max(1) as f64;
        let mean = living.iter().map(|&i| world.of(self.leaning, i)).sum::<f64>() / n;
        let spread = (living.iter().map(|&i| (world.of(self.leaning, i) - mean).powi(2)).sum::<f64>() / n).sqrt();
        let mut held = vec![0usize; self.set.religions as usize + 1];
        for &i in &living {
            held[world.of(self.religion, i) as usize] += 1;
        }
        out.push(("leaning_mean".into(), mean));
        out.push(("leaning_spread".into(), spread));
        out.push(("religious_share".into(), 1.0 - held[0] as f64 / n));
        out.push(("largest_religion_share".into(), held[1..].iter().max().map_or(0.0, |&m| m as f64 / n)));
        out.push(("conversions".into(), self.conversions as f64));
        self.conversions = 0;
    }
}

/// Level 0: whether each person has a faith, settled at birth.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Intents, Rng, World};
    const FAITH: u64 = 190;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        share_religious: f64,
    }

    pub struct Level0 {
        set: Settings,
        religion: usize,
        devotion: usize,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set, religion: 0, devotion: 0 }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            self.religion = world.writes("religion");
            self.devotion = world.writes("devotion");
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            for i in world.living().filter(|&i| world.known(self.religion, i).is_none()) {
                let faith = rng.draw(FAITH, i, 0) < self.set.share_religious;
                out.set_person(self.religion, i, faith as u8 as f64);
                out.set_person(self.devotion, i, if faith { rng.draw(FAITH, i, 1) } else { 0.0 });
            }
        }
    }
}
