//! Ties between people: how strong each is and how much each side trusts the other.
//! Good meetings strengthen a tie, neglect weakens it, and being seen to break the
//! fishing quota costs trust.

use crate::domains::interaction::TEMPERAMENT;
use crate::engine::{Domain, Id, Indicators, Intents, Rng, Tie, World};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    gain: f64,        // share of the remaining strength gained by a good meeting
    bad_loss: f64,    // share of the strength lost by a bad one
    fade: f64,        // share of the strength lost each day
    forget_below: f64, // weaker ties are dropped
    trust_step: f64,  // how far a meeting moves trust towards 1 or 0
    reputation_loss: f64, // trust lost on meeting someone who has just broken the quota
    close_above: f64, // strength that counts as a close tie
}

pub struct Relationships {
    set: Settings,
    share: Id,
    fish: Option<Id>,
    household: Id,
    // Kept for the indicators.
    temperament: Vec<f64>,
}

impl Relationships {
    pub fn new(set: Settings) -> Self {
        Relationships { set, share: 0, fish: None, household: 0, temperament: Vec::new() }
    }

    fn broke(&self, world: &World, person: usize) -> bool {
        let share = world.city(self.share);
        share > 0.0 && self.fish.is_some_and(|f| world.quantities[f].received[person] > share + 1e-9)
    }
}

/// The tie from `ties` to `other`, made if there is none.
fn tie(ties: &mut Vec<Tie>, other: usize) -> &mut Tie {
    let at = match ties.iter().position(|t| t.other == other) {
        Some(at) => at,
        None => {
            ties.push(Tie { other, strength: 0.0, trust: 0.5 });
            ties.len() - 1
        }
    };
    &mut ties[at]
}

impl Domain for Relationships {
    fn init(&mut self, world: &mut World) -> Result<(), String> {
        self.share = world.city_value("fish_share");
        self.fish = world.id("fish").ok();
        self.household = world.person_value("household");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        for i in self.temperament.len()..world.people.len() {
            self.temperament.push(rng.draw(TEMPERAMENT, i, 0));
        }
        let mut ties: Vec<Vec<Tie>> = world.ties.clone();
        for list in &mut ties {
            for t in list.iter_mut() {
                t.strength *= 1.0 - self.set.fade;
            }
        }
        for c in &world.contacts {
            for (me, other) in [(c.a, c.b), (c.b, c.a)] {
                let seen_breaking = self.broke(world, other);
                let t = tie(&mut ties[me], other);
                if c.good {
                    t.strength += self.set.gain * (1.0 - t.strength);
                } else {
                    t.strength *= 1.0 - self.set.bad_loss;
                }
                let toward = if c.good { 1.0 } else { 0.0 };
                t.trust += self.set.trust_step * (toward - t.trust);
                if seen_breaking {
                    t.trust *= 1.0 - self.set.reputation_loss;
                }
            }
        }
        for (i, list) in ties.into_iter().enumerate() {
            let mut list = list;
            list.retain(|t| {
                t.strength >= self.set.forget_below && world.people[i].alive && world.people[t.other].alive
            });
            out.set_ties(i, list);
        }
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let living: Vec<usize> = world.living().collect();
        let n = living.len().max(1) as f64;
        let (mut all, mut close, mut isolated) = (0usize, 0usize, 0usize);
        let (mut trust, mut apart_close, mut apart_all) = (0.0, 0.0, 0.0);
        for &i in &living {
            let ties = &world.ties[i];
            isolated += ties.is_empty() as usize;
            for t in ties {
                all += 1;
                trust += t.trust;
                let apart = (self.temperament.get(i).copied().unwrap_or(0.5)
                    - self.temperament.get(t.other).copied().unwrap_or(0.5))
                .abs();
                apart_all += apart;
                if t.strength > self.set.close_above {
                    close += 1;
                    apart_close += apart;
                }
            }
        }
        let (mut home, mut homes, mut away, mut aways) = (0.0, 0usize, 0.0, 0usize);
        for &i in &living {
            for t in &world.ties[i] {
                let h = world.of(self.household, i);
                if h > 0.0 && world.of(self.household, t.other) == h {
                    home += t.strength;
                    homes += 1;
                } else {
                    away += t.strength;
                    aways += 1;
                }
            }
        }
        out.push(("strength_home".into(), home / homes.max(1) as f64));
        out.push(("strength_away".into(), away / aways.max(1) as f64));
        out.push(("ties".into(), all as f64 / n));
        out.push(("close_ties".into(), close as f64 / n));
        out.push(("isolated".into(), isolated as f64 / n));
        out.push(("tie_trust".into(), trust / all.max(1) as f64));
        // How different the two ends of a tie are: lower for close ties means like befriends like.
        out.push(("difference_close".into(), apart_close / close.max(1) as f64));
        out.push(("difference_all".into(), apart_all / all.max(1) as f64));
    }
}
