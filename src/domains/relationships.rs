//! Ties between people: how strong each is and how much each side trusts the other.
//! Good meetings strengthen a tie, neglect weakens it, and being seen to break the
//! fishing quota costs trust.
//!
//! Relatedness is not stored: it follows from who each person's parents are, and one
//! person can be several things to another.
//!
//! Future ideas:
//! - friendship and rivalry between households;
//! - ties that need time to keep, limiting how many;
//! - bridges between groups and who holds them.

use crate::domains::common::{children, relatives, RELATIONS};
use crate::domains::interaction::TEMPERAMENT;
use crate::domains::common::TieLink;
use crate::domains::vocabulary::TIES;
use crate::engine::{Act, Domain, Id, Indicators, Intents, Link, Rng, World};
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
    partner: Id,
    // Kept for the indicators.
    temperament: Vec<f64>,
}

impl Relationships {
    pub fn new(set: Settings) -> Self {
        Relationships { set, share: 0, fish: None, household: 0, partner: 0, temperament: Vec::new() }
    }

    fn broke(&self, world: &World, person: usize) -> bool {
        let share = world.city(self.share);
        share > 0.0 && self.fish.is_some_and(|f| world.quantities[f].received[person] > share + 1e-9)
    }
}

/// One side of a tie between two people, while it is being worked on.
struct Tie {
    other: usize,
    strength: f64, // 0 to 1
    trust: f64,    // 0 to 1, of this person in the other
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
        world.writes_relation(TIES);
        self.share = world.reads("fish_share");
        self.fish = world.id("fish").ok();
        self.household = world.reads("household");
        self.partner = world.reads("partner");
        Ok(())
    }

    fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
        for i in self.temperament.len()..world.people.len() {
            self.temperament.push(rng.draw(TEMPERAMENT, i, 0));
        }
        let mut ties: Vec<Vec<Tie>> = (0..world.people.len())
            .map(|i| world.links(TIES, i).iter().map(|l| Tie { other: l.other, strength: l.strength(), trust: l.trust() }).collect())
            .collect();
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
                // A victim's trust in whoever hurt them is all but gone.
                if matches!(c.act, Act::Assault | Act::SexualViolence) && me == c.b {
                    t.trust *= 0.1;
                }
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
            out.set_links(TIES, i, list.into_iter().map(|t| Link { other: t.other, values: [t.strength, t.trust] }).collect());
        }
    }

    fn report(&mut self, world: &World, out: &mut Indicators) {
        let living: Vec<usize> = world.living().collect();
        let n = living.len().max(1) as f64;
        let (mut all, mut close, mut isolated) = (0usize, 0usize, 0usize);
        let (mut trust, mut apart_close, mut apart_all) = (0.0, 0.0, 0.0);
        for &i in &living {
            let ties = world.links(TIES, i);
            isolated += ties.is_empty() as usize;
            for t in ties {
                all += 1;
                trust += t.trust();
                let apart = (self.temperament.get(i).copied().unwrap_or(0.5)
                    - self.temperament.get(t.other).copied().unwrap_or(0.5))
                .abs();
                apart_all += apart;
                if t.strength() > self.set.close_above {
                    close += 1;
                    apart_close += apart;
                }
            }
        }
        let (mut home, mut homes, mut away, mut aways) = (0.0, 0usize, 0.0, 0usize);
        for &i in &living {
            for t in world.links(TIES, i) {
                let h = world.of(self.household, i);
                if h > 0.0 && world.of(self.household, t.other) == h {
                    home += t.strength();
                    homes += 1;
                } else {
                    away += t.strength();
                    aways += 1;
                }
            }
        }
        // Living relatives per person, by relation, and how many ties are with relatives.
        let born_to = children(world);
        let partner = |p: usize| (world.of(self.partner, p) as usize).checked_sub(1);
        let mut held = [0usize; RELATIONS.len()];
        let (mut kin_ties, mut without) = (0usize, 0usize);
        for &i in &living {
            let family: Vec<(usize, u16)> = relatives(world, &born_to, i, &partner).into_iter().filter(|r| world.people[r.0].alive).collect();
            without += family.is_empty() as usize;
            for &(_, bits) in &family {
                for (k, count) in held.iter_mut().enumerate() {
                    *count += (bits >> k & 1) as usize;
                }
            }
            kin_ties += world.links(TIES, i).iter().filter(|t| family.iter().any(|r| r.0 == t.other)).count();
        }
        for (name, count) in RELATIONS.iter().zip(held) {
            out.push((format!("relatives_{name}"), count as f64 / n));
        }
        out.push(("without_relatives".into(), without as f64 / n));
        out.push(("ties_with_relatives".into(), kin_ties as f64 / all.max(1) as f64));
        // Friendship is never exclusive; this is how far close friends know one another:
        // the share of pairs among someone's close friends that are close friends too.
        let close_to = |a: usize, b: usize| world.links(TIES, a).iter().any(|t| t.other == b && t.strength() > self.set.close_above);
        let (mut pairs, mut joined) = (0usize, 0usize);
        for &i in &living {
            let friends: Vec<usize> = world.links(TIES, i).iter().filter(|t| t.strength() > self.set.close_above && world.people[t.other].alive).map(|t| t.other).collect();
            for (n, &a) in friends.iter().enumerate() {
                for &b in &friends[n + 1..] {
                    pairs += 1;
                    joined += (close_to(a, b) || close_to(b, a)) as usize;
                }
            }
        }
        out.push(("friend_clustering".into(), joined as f64 / pairs.max(1) as f64));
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

/// Level 0: a good meeting draws two closer, and ties fade.
#[allow(unused_variables, dead_code)] // one shape for all level 0s
pub mod level0 {
    use crate::engine::{Domain, Indicators, Intents, Rng, World};
    use crate::domains::vocabulary::TIES;
    use crate::engine::Link;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Settings {
        fade: f64,
    }

    pub struct Level0 {
        set: Settings,
    }

    impl Level0 {
        pub fn new(set: Settings) -> Self {
            Level0 { set }
        }
    }

    impl Domain for Level0 {
        fn init(&mut self, world: &mut World) -> Result<(), String> {
            world.writes_relation(TIES);
            Ok(())
        }

        fn propose(&mut self, world: &World, rng: &Rng, out: &mut Intents) {
            let _ = rng;
            let mut ties: Vec<Vec<Link>> = (0..world.people.len())
                .map(|i| {
                    let kept = world.links(TIES, i).iter().filter(|l| world.people[l.other].alive);
                    kept.map(|l| Link { other: l.other, values: [l.values[0] * (1.0 - self.set.fade), 0.5] }).collect()
                })
                .collect();
            for c in world.contacts.iter().filter(|c| c.good) {
                for (me, other) in [(c.a, c.b), (c.b, c.a)] {
                    match ties[me].iter_mut().find(|l| l.other == other) {
                        Some(l) => l.values[0] += 0.15 * (1.0 - l.values[0]),
                        None => ties[me].push(Link { other, values: [0.15, 0.5] }),
                    }
                }
            }
            for i in world.living() {
                let mut list = std::mem::take(&mut ties[i]);
                list.retain(|l| l.values[0] > 0.02);
                out.set_links(TIES, i, list);
            }
        }

        fn report(&mut self, world: &World, out: &mut Indicators) {
            let ties: usize = world.living().map(|i| world.links(TIES, i).len()).sum();
            out.push(("ties".into(), ties as f64 / world.living().count().max(1) as f64));
        }
    }
}
